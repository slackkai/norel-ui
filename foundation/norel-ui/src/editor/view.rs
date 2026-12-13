use super::{CodeEditorState, LineCommand, NorelCodeEditor};
use crate::{active_design_preset, norel_mono_font, rgba_to_hsla as hs};
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, h_flex,
    input::{Editor, Escape, GutterStyle, Replace, RopeExt, Search},
    v_flex,
};
use gpui_kit::{
    Context, Entity, Focusable, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Render, Styled as _, Window, div, prelude::FluentBuilder as _, px,
    relative,
};
use norel_design::spec::BorderStyle;

pub(super) struct CaretLabel(pub(super) Entity<CodeEditorState>);

impl Render for CaretLabel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.0.read(cx);
        let pos = state.cursor_position();
        let mut label = format!("Ln {}, Col {}", pos.line + 1, pos.character + 1);
        if !state.selected_range().is_empty() {
            let range = state.selected_range();
            let text = state.text();
            let end = text.offset_to_point(range.end);
            let lines =
                end.row - text.offset_to_point(range.start).row + usize::from(end.column > 0);
            let count = text.slice(range).len_chars();
            if lines > 1 {
                label.push_str(&format!("  ({count} selected, {lines} lines)"));
            } else {
                label.push_str(&format!("  ({count} selected)"));
            }
        }
        div()
            .flex_none()
            .whitespace_nowrap()
            .font_family(norel_mono_font(cx))
            .child(label)
    }
}

pub(super) fn text_metrics(base: f32, zoom: u16) -> (f32, f32) {
    let size = (base.max(13.) * f32::from(zoom) / 100.).max(10.);
    (size, (size * 1.58).round())
}

impl NorelCodeEditor {
    fn key_down(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if !self.focus_handle(cx).is_focused(w) || self.input.read(cx).is_composing() {
            return;
        }
        let stroke = &event.keystroke;
        let m = stroke.modifiers;
        if (m.control || m.platform) && !m.alt {
            match stroke.key.as_str() {
                "=" | "+" => self.adjust_zoom(1, cx),
                "-" if !m.shift => self.adjust_zoom(-1, cx),
                "0" if !m.shift => self.set_zoom_percent(100, cx),
                _ => return self.edit_key(event, w, cx),
            }
            cx.stop_propagation();
            return;
        }
        self.edit_key(event, w, cx);
    }

    fn edit_key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let m = stroke.modifiers;
        let command = match (m.control || m.platform, m.alt, m.shift, stroke.key.as_str()) {
            (true, false, false, "/") => LineCommand::ToggleComment,
            (true, false, false, "d") => LineCommand::Duplicate,
            (true, false, true, "k") => LineCommand::Delete,
            (false, true, false, "z") => {
                self.set_soft_wrap(!self.wrap, w, cx);
                cx.stop_propagation();
                return;
            }
            (false, true, false, "up") => LineCommand::MoveUp,
            (false, true, false, "down") => LineCommand::MoveDown,
            (true, false, true, key @ ("[" | "{" | "]" | "}")) => {
                self.fold_at_cursor(matches!(key, "[" | "{"), cx);
                cx.stop_propagation();
                return;
            }
            (true, false, true, "z") => {
                self.redo(w, cx);
                cx.stop_propagation();
                return;
            }
            (true, false, false, "s") => {
                self.request_save(cx);
                cx.stop_propagation();
                return;
            }
            _ => return,
        };
        self.edit_lines(command, w, cx);
        cx.stop_propagation();
    }

    fn footer(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let st = active_design_preset(cx).style;
        let c = &st.colors;
        let size = st.typography.caption_px.max(11.);
        let icon = |name: IconName| Icon::new(name).size(px(size + 1.));
        let accent = cx
            .theme()
            .highlight_theme
            .style
            .editor_active_line_number
            .unwrap_or_else(|| hs(c.primary));
        let indent = if self.tab.hard_tabs { "Tab" } else { "Spaces" };
        let details = format!("{indent} {}    UTF-8    {}%", self.tab.tab_size, self.zoom);
        let language = h_flex()
            .flex_none()
            .gap(px(st.spacing.xs))
            .text_color(hs(c.on_surface))
            .child(icon(IconName::SquareTerminal).text_color(accent))
            .child(self.language.label());
        let bold = st.border_style == BorderStyle::BoldInk;
        let border_w = match st.border_style {
            BorderStyle::None => 0.,
            BorderStyle::BoldInk => 2.,
            _ => 1.,
        };
        let bottom_radius = (st.radius.sm - border_w).max(0.);
        // Keep rounded bottom corners on the outer non-overflowing bar and place
        // `.overflow_hidden()` on an unrounded inner row so ZERO `FastRoundedClip` is emitted.
        let inner = h_flex()
            .size_full()
            .min_w(px(0.))
            .overflow_hidden()
            .whitespace_nowrap()
            .gap(px(st.spacing.md))
            .px(px(st.spacing.md))
            .text_size(px(size))
            .text_color(hs(c.on_surface_muted))
            .child(self.caret.clone())
            .when(self.modified, |bar| {
                bar.child(
                    div()
                        .flex_none()
                        .size(px(6.))
                        .rounded(px(st.radius.pill.min(3.)))
                        .bg(accent),
                )
            })
            .when_some(self.label.clone(), |bar, label| {
                bar.child(div().truncate().min_w(px(0.)).child(label))
            })
            .child(div().flex_1().min_w(px(0.)))
            .when(self.read_only(cx), |bar| {
                bar.child(
                    h_flex()
                        .flex_none()
                        .gap(px(4.))
                        .child(icon(IconName::EyeOff))
                        .child("Read only"),
                )
            })
            .when(self.wrap, |bar| {
                bar.child(
                    h_flex()
                        .flex_none()
                        .gap(px(4.))
                        .text_color(accent)
                        .child(icon(IconName::Redo))
                        .child("Wrap"),
                )
            })
            .child(div().min_w(px(0.)).truncate().child(details))
            .child(language);
        div()
            .w_full()
            .flex_none()
            .h(px((size * 2.4).ceil()))
            .bg(hs(c.surfaces.surface_container_low))
            .when(bottom_radius > 0., |bar| bar.rounded_b(px(bottom_radius)))
            .when(bold, |bar| bar.border_t_2().border_color(hs(c.outline)))
            .when(!bold && st.border_style != BorderStyle::None, |bar| {
                bar.border_t_1().border_color(hs(
                    if st.border_style == BorderStyle::BeveledChassis {
                        c.outline
                    } else {
                        c.outline_variant
                    },
                ))
            })
            .child(inner)
    }
}

impl Render for NorelCodeEditor {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.feedback.sync_theme(&self.input, cx);
        if self.search.read(cx).framed != self.framed {
            self.search.update(cx, |p, _| p.framed = self.framed);
        }
        let st = active_design_preset(cx).style;
        let c = &st.colors;
        let paper = c.surfaces.surface_container_lowest;
        let focused = self.focus_handle(cx).is_focused(w);
        let (size, line) = text_metrics(st.typography.mono_px, self.zoom);
        let gutter = GutterStyle::default()
            .with_gap(px((size * 1.25).round()))
            .with_line_number_font_size(px((size - 1.5).max(10.)))
            .with_line_number_color(
                cx.theme()
                    .highlight_theme
                    .style
                    .editor_line_number
                    .unwrap_or_else(|| hs(c.on_surface_muted)),
            )
            .with_active_line_number_color(if focused {
                cx.theme()
                    .highlight_theme
                    .style
                    .editor_active_line_number
                    .unwrap_or_else(|| hs(c.primary))
            } else {
                hs(c.on_surface)
            });
        let editor = Editor::new(&self.input)
            .h(relative(1.))
            .w_full()
            .text_size(px(size))
            .line_height(px(line))
            .gutter_style(gutter)
            .bordered(false)
            .readonly(self.read_only(cx))
            .aria_label("Source code");
        let border_color = hs(if focused {
            match st.border_style {
                BorderStyle::BoldInk | BorderStyle::BeveledChassis => c.primary,
                _ => c.outline_variant.blend(c.primary, 0.72),
            }
        } else {
            match st.border_style {
                BorderStyle::BoldInk | BorderStyle::BeveledChassis => c.outline,
                _ => c.outline_variant,
            }
        });
        v_flex()
            .size_full()
            .min_h(px(0.))
            .min_w(px(0.))
            .bg(hs(paper))
            .when(self.framed, |root| {
                let root = root.rounded(px(st.radius.sm));
                match st.border_style {
                    BorderStyle::None if !focused => root,
                    BorderStyle::BoldInk => root.border_2().border_color(border_color),
                    _ => root.border_1().border_color(border_color),
                }
            })
            .capture_key_down(cx.listener(Self::search_key))
            .on_action(cx.listener(|this, _: &Search, _, cx| this.find(false, cx)))
            .on_action(cx.listener(|this, _: &Replace, _, cx| this.find(true, cx)))
            .capture_action(cx.listener(|this, _: &Escape, w, cx| {
                if this.find_open(cx) && !this.search.read(cx).composing(cx) {
                    this.close_find(w, cx);
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(Self::key_down))
            .child(self.search.clone())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .w_full()
                    .min_h(px(0.))
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(Self::wheel_layer(cx))
                    .child(editor)
                    .child(self.caret_layer(cx)),
            )
            .when(self.status, |view| view.child(self.footer(cx)))
    }
}
