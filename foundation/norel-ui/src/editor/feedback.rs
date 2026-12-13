//! Local feedback only: never change the host's global caret or selection policy.
use super::{CodeEditorState, NorelCodeEditor};
use crate::{active_design_preset, rgba_to_hsla as hs};
use gpui_kit::base::input::InputHitArea;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::input::{RangeDecoration, RangeDecorationCollection, RopeExt};
use gpui_kit::{
    App, Bounds, Context, Entity, Focusable as _, Hsla, IntoElement, Pixels, Styled as _, canvas,
    fill, point, px, size,
};
use std::{cell::Cell, ops::Range, rc::Rc, time::Instant};

type View = (Range<usize>, Range<usize>, usize, Hsla);

pub(super) struct Feedback {
    marks: RangeDecorationCollection,
    view: Option<View>,
    pulse: Rc<Cell<Option<Pulse>>>,
}

#[derive(Clone, Copy)]
struct Pulse {
    start: Instant,
    center: Option<gpui_kit::Point<gpui_kit::Pixels>>,
}

// Reuse overscan until a visible row escapes it. Include the partially visible
// bottom row even when the viewport height is an exact number of lines.
fn peer_window(
    top: usize,
    lines: usize,
    total: usize,
    cached: Option<&Range<usize>>,
) -> Range<usize> {
    let bottom = top.saturating_add(lines).saturating_add(1).min(total);
    if let Some(rows) = cached
        && rows.start <= top
        && rows.end >= bottom
        && rows.end <= total
    {
        return rows.clone();
    }
    top.saturating_sub(8)..bottom.saturating_add(8).min(total)
}

fn identifier(c: char) -> bool {
    c == '_' || c == '$' || c.is_alphanumeric()
}

fn occurrences(line: &str, term: &str) -> impl Iterator<Item = usize> {
    line.match_indices(term).filter_map(move |(i, word)| {
        let before = line[..i].chars().next_back();
        let after = line[i + word.len()..].chars().next();
        (!before.is_some_and(identifier) && !after.is_some_and(identifier)).then_some(i)
    })
}

fn resolve_accent(cx: &App) -> Hsla {
    cx.theme()
        .highlight_theme
        .style
        .editor_active_line_number
        .unwrap_or_else(|| hs(active_design_preset(cx).style.colors.primary))
}

fn whole_identifier_selection(
    text: &gpui_kit::component::input::Rope,
    selected: &Range<usize>,
) -> bool {
    if selected.start > 0 {
        let mut prev = selected.start - 1;
        while prev > 0 && !text.is_char_boundary(prev) {
            prev -= 1;
        }
        if text
            .slice(prev..selected.start)
            .chars()
            .last()
            .is_some_and(identifier)
        {
            return false;
        }
    }
    if selected.end < text.len() {
        let mut next = selected.end + 1;
        while next < text.len() && !text.is_char_boundary(next) {
            next += 1;
        }
        if text
            .slice(selected.end..next)
            .chars()
            .next()
            .is_some_and(identifier)
        {
            return false;
        }
    }
    true
}

// Show the exact same identifier, never a substring of a longer name. Only inspect
// visible rows plus a little overscan, skipping arbitrarily large collapsed blocks.
fn peers(
    s: &CodeEditorState,
    selected: Range<usize>,
    rows: Range<usize>,
    color: Hsla,
) -> Vec<RangeDecoration> {
    let mut marks = Vec::new();
    let text = s.text();
    let term = text.slice(selected.clone()).to_string();
    if term.is_empty()
        || !term.chars().all(identifier)
        || !whole_identifier_selection(text, &selected)
    {
        return marks;
    }
    let map = s.display_map();
    let mut previous = None;
    let mut budget: usize = 96 * 1024;
    for display in rows {
        if marks.len() >= 256 || budget == 0 {
            break;
        }
        let row = map.display_row_to_buffer_line(display);
        if previous == Some(row) || row >= text.lines_len() {
            continue;
        }
        previous = Some(row);
        let slice = text.slice_line(row);
        if slice.len() <= 10_000 {
            budget = budget.saturating_sub(slice.len() + 1);
            let owned;
            let line = if let Some(s) = slice.as_str() {
                s
            } else {
                owned = slice.to_string();
                &owned
            };
            let base = text.line_start_offset(row);
            for pos in occurrences(line, &term).take(256 - marks.len()) {
                let range = base + pos..base + pos + term.len();
                if range != selected {
                    marks.push(RangeDecoration::new(range).with_color(color));
                }
            }
        }
    }
    marks
}

impl Feedback {
    pub(super) fn new(input: &Entity<CodeEditorState>, cx: &mut App) -> Self {
        let marks = input.update(cx, |s, cx| {
            s.create_range_decorations_collection(Vec::new(), cx)
        });
        Self {
            marks,
            view: None,
            pulse: Rc::default(),
        }
    }

    pub(super) fn clear(&mut self, cx: &mut App) {
        self.pulse.set(None);
        if self.view.take().is_some() {
            self.marks.clear(cx);
        }
    }

    pub(super) fn sync_theme(&mut self, input: &Entity<CodeEditorState>, cx: &mut App) {
        let color = resolve_accent(cx).opacity(0.82);
        if self
            .view
            .as_ref()
            .is_some_and(|(_, _, _, old)| *old != color)
        {
            self.update(input, false, cx);
        }
    }

    pub(super) fn update(&mut self, input: &Entity<CodeEditorState>, moved: bool, cx: &mut App) {
        let s = input.read(cx);
        let selection = s.selected_range();
        if s.is_composing() || s.search_session().is_active() {
            self.clear(cx);
            return;
        }
        if selection.is_empty() || selection.len() > 128 {
            if self.view.is_some() {
                self.clear(cx);
            }
            if moved && selection.is_empty() && !cx.reduce_motion() {
                self.pulse.set(Some(Pulse {
                    start: cx.background_executor().now(),
                    center: None,
                }));
            }
            return;
        }
        self.pulse.set(None);
        let Some(line) = s.line_height().map(f32::from).filter(|h| *h > 0.) else {
            return;
        };
        let top = (-s.scroll_y_f64() / f64::from(line)) as usize;
        let height = f32::from(s.input_bounds().size.height);
        let version = s.display_map().version();
        let color = resolve_accent(cx).opacity(0.82);
        let cached = self
            .view
            .as_ref()
            .filter(|(old, _, v, c)| *v == version && *c == color && old == &selection)
            .map(|(_, rows, _, _)| rows);
        let rows = peer_window(
            top,
            (height / line).ceil() as usize,
            s.display_map().display_row_count(),
            cached,
        );
        let key = (selection, rows, version, color);
        if self.view.as_ref() != Some(&key) {
            let decorations = peers(s, key.0.clone(), key.1.clone(), color);
            self.view = Some(key);
            self.marks.set(decorations, cx);
        }
    }
}

fn pulse_strength(t: f32) -> f32 {
    let remaining = 1. - t.clamp(0., 1.);
    remaining * remaining
}

fn snap_caret(bounds: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let x = (bounds.origin.x * scale).round() / scale;
    let width = (bounds.size.width * scale).round().max(px(1.)) / scale;
    Bounds::new(point(x, bounds.origin.y), size(width, bounds.size.height))
}

fn in_gutter(s: &CodeEditorState, p: gpui_kit::Point<Pixels>) -> bool {
    matches!(s.hit_test(p), Some(hit) if matches!(hit.area, InputHitArea::Gutter { .. }))
}

impl NorelCodeEditor {
    /// Center of the last painted movement accent, in window logical pixels.
    /// Absent when the caret is clipped, idle or motion is disabled.
    pub fn caret_accent_center(&self) -> Option<gpui_kit::Point<gpui_kit::Pixels>> {
        self.feedback.pulse.get()?.center
    }

    /// Accent the current native caret. No interpolated text position or second input target.
    pub(super) fn caret_layer(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let input = self.input.clone();
        let pulse = self.feedback.pulse.clone();
        let preset = active_design_preset(cx);
        let accent = resolve_accent(cx);
        let duration = preset.motion.duration_fast_ms.min(160) as f32;
        canvas(
            |_, _, _| (),
            move |bounds, _, w, cx| {
                let Some(Pulse { start, .. }) = pulse.get() else {
                    return;
                };
                if duration == 0. {
                    pulse.set(None);
                    return;
                }
                let elapsed = cx
                    .background_executor()
                    .now()
                    .saturating_duration_since(start);
                let strength = pulse_strength(elapsed.as_secs_f32() * 1000. / duration);
                let s = input.read(cx);
                if strength == 0.
                    || !w.is_window_active()
                    || cx.reduce_motion()
                    || !s.focus_handle(cx).is_focused(w)
                    || s.is_composing()
                    || !s.selected_range().is_empty()
                {
                    pulse.set(None);
                    return;
                }
                let Some(geo) = s.prepaint_caret_geometry() else {
                    pulse.set(None);
                    return;
                };
                let caret = snap_caret(geo.cursor_bounds(), w.scale_factor());
                let clip = geo.input_bounds().intersect(&bounds);
                if !clip.intersects(&caret) || in_gutter(s, caret.center()) {
                    pulse.set(None);
                    return;
                }
                // Grow symmetrically at either viewport edge. One-sided clipping
                // makes the accent drift relative to the native insertion point.
                let mut edge = px(1.5 * strength)
                    .min(caret.left() - clip.left())
                    .min(clip.right() - caret.right())
                    .max(px(0.));
                let cy = caret.center().y;
                if edge > px(0.)
                    && (in_gutter(s, point(caret.left() - edge, cy))
                        || in_gutter(s, point(caret.right() + edge, cy)))
                {
                    edge = px(0.);
                }
                let bar = Bounds::new(
                    caret.origin - point(edge, px(0.)),
                    size(caret.size.width + 2. * edge, caret.size.height),
                );
                let visible = bar.intersect(&clip);
                pulse.set(Some(Pulse {
                    start,
                    center: Some(visible.center()),
                }));
                w.paint_quad(fill(visible, accent.opacity(0.46 * strength)));
                w.request_animation_frame();
            },
        )
        // Anchor to the viewport; the static position after the editor is below its text.
        .absolute()
        .inset_0()
        .size_full()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peer_window_reuses_overscan_until_a_new_row_is_visible() {
        let mut rows = 0..0;
        let mut scans = 0;
        for top in 100..190 {
            let next = peer_window(top, 40, 10_000, Some(&rows));
            scans += usize::from(next != rows);
            rows = next;
            assert!(rows.contains(&top) && rows.contains(&(top + 40)));
        }
        assert_eq!(scans, 10);
        assert_eq!(peer_window(2, 40, 14, Some(&rows)), 0..14);
        assert_eq!(peer_window(300, 40, 500, Some(&rows)), 292..349);
    }

    #[test]
    fn peer_ranges_are_unicode_safe_and_ignore_longer_names() {
        let line = "心 心率 心_ 心1 $心 (心) 心";
        let matches = occurrences(line, "心").collect::<Vec<_>>();
        assert_eq!(
            matches,
            [0, line.find("(心").unwrap_or_default() + 1, line.len() - 3]
        );
        assert_eq!(
            occurrences("row rows row_ row", "row").collect::<Vec<_>>(),
            [0, 14]
        );
    }

    #[test]
    fn movement_accent_finishes_and_never_overshoots() {
        assert_eq!(pulse_strength(-0.1), 1.);
        assert_eq!(pulse_strength(1.5), 0.);
        for i in 1..=100 {
            assert!(pulse_strength(i as f32 / 100.) < pulse_strength((i - 1) as f32 / 100.));
        }
    }

    #[test]
    fn subword_selection_does_not_qualify_as_whole_identifier() {
        let rope = gpui_kit::component::input::Rope::from("let foobar = foo + 心率;");
        let sub = rope.to_string().find("foo").unwrap_or_default();
        assert!(!whole_identifier_selection(&rope, &(sub..sub + 3)));
        let whole = rope.to_string().rfind("foo").unwrap_or_default();
        assert!(whole_identifier_selection(&rope, &(whole..whole + 3)));
        let cjk = rope.to_string().find("心").unwrap_or_default();
        assert!(!whole_identifier_selection(&rope, &(cjk..cjk + "心".len())));
        assert!(whole_identifier_selection(
            &rope,
            &(cjk..cjk + "心率".len())
        ));
    }
}
