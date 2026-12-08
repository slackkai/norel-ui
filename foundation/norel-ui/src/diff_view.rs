//! Eight-language card frame for the upstream [`Diff`] viewer: mono title, `+added` / `−removed`
//! semantic badges, gliding `Split | Unified` segmented switch and a concentric, square-cornered
//! code body. Syntax highlighting is always off (zero `syntect`).

use gpui_kit::component::diff::{
    Diff, DiffChangeIndicator, DiffFile, DiffHoverHighlight, DiffHunkSeparator, DiffMode,
    DiffParseError, DiffState,
};
use gpui_kit::component::h_flex;
use gpui_kit::{
    AnyElement, App, AppContext as _, Entity, FontWeight, IntoElement, ParentElement as _, Pixels,
    Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{BorderStyle, CardStyle, NorelScope, StyleSpec};

use crate::badge::NorelBadge;
use crate::dock_skin::resolve_card_frame;
use crate::segmented::{NorelSegmentItem, NorelSegmentedControl};
use crate::surface::paint_surface_container;
use crate::surface_style::resolve_card_style;
use crate::theme_bridge::{norel_mono_font, rgba_to_hsla};

/// Default code-body height of [`NorelDiffFrame`] in logical pixels.
pub const DEFAULT_DIFF_BODY_HEIGHT_PX: f32 = 360.0;

/// Eight-language card hosting an upstream [`Diff`] with zero `FastRoundedClip` and zero
/// `syntect`.
#[derive(IntoElement)]
pub struct NorelDiffFrame {
    state: Entity<DiffState>,
    title: Option<SharedString>,
    mode_switch: bool,
    line_numbers: bool,
    soft_wrap: bool,
    change_bars: bool,
    toolbar: Option<AnyElement>,
    body_height: Pixels,
    fill: bool,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

macro_rules! diff_flags {
    ($($(#[$m:meta])* $f:ident;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, on: bool) -> Self { self.$f = on; self })*
    };
}

impl NorelDiffFrame {
    /// Wraps an existing [`DiffState`] entity.
    #[must_use]
    pub fn new(state: &Entity<DiffState>) -> Self {
        Self {
            state: state.clone(),
            title: None,
            mode_switch: true,
            line_numbers: true,
            soft_wrap: false,
            change_bars: false,
            toolbar: None,
            body_height: px(DEFAULT_DIFF_BODY_HEIGHT_PX),
            fill: false,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Convenience: parses raw unified diff text into a new [`DiffState`] entity.
    ///
    /// # Errors
    /// Returns the upstream [`DiffParseError`] when `patch` is not a valid unified diff.
    pub fn state_from_patch(
        patch: &str,
        mode: DiffMode,
        cx: &mut App,
    ) -> Result<Entity<DiffState>, DiffParseError> {
        let files = DiffFile::parse(patch)?;
        Ok(cx.new(|cx| DiffState::new(files, cx).with_mode(mode)))
    }

    /// Header title (default: the single file path, or `"{n} files"`).
    #[must_use]
    pub fn title(mut self, t: impl Into<SharedString>) -> Self {
        self.title = Some(t.into());
        self
    }

    diff_flags! {
        /// Shows the gliding `Split | Unified` segmented switch (default `true`).
        mode_switch;
        /// Shows line-number gutters (default `true`).
        line_numbers;
        /// Soft-wraps long lines (default `false`).
        soft_wrap;
        /// Marks changes with coloured bars instead of `+`/`−` signs (default `false`).
        change_bars;
    }

    /// Trailing header toolbar element (before the mode switch).
    #[must_use]
    pub fn toolbar(mut self, el: impl IntoElement) -> Self {
        self.toolbar = Some(el.into_any_element());
        self
    }

    /// Explicit code-body height.
    #[must_use]
    pub fn body_height(mut self, h: Pixels) -> Self {
        self.body_height = h.max(px(0.));
        self
    }

    /// Editor-pane mode: the card takes its parent's full height and the code body grows into
    /// it (ignoring [`Self::body_height`]), so no dead band is left below a docked diff.
    #[must_use]
    pub fn fill_height(mut self, on: bool) -> Self {
        self.fill = on;
        self
    }

    /// Applies a local [`NorelScope`] override to the card, badges and switch.
    #[must_use]
    pub fn scope(mut self, s: NorelScope) -> Self {
        self.scope = Some(s);
        self
    }
}

impl Styled for NorelDiffFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Stable segmented-control value for a [`DiffMode`] (non-exhaustive: unknown → `"unified"`).
pub(crate) const fn mode_slug(mode: DiffMode) -> &'static str {
    match mode {
        DiffMode::Split => "split",
        _ => "unified",
    }
}

pub(crate) fn mode_from_slug(slug: &str) -> DiffMode {
    if slug == "split" {
        DiffMode::Split
    } else {
        DiffMode::Unified
    }
}

pub(crate) fn default_title(files: &[DiffFile]) -> SharedString {
    match files {
        [one] => one.path().clone(),
        many => SharedString::from(format!("{} files", many.len())),
    }
}

pub(crate) fn change_totals(files: &[DiffFile]) -> (usize, usize) {
    files
        .iter()
        .fold((0, 0), |(a, d), f| (a + f.additions(), d + f.deletions()))
}

fn mode_switch(state: &Entity<DiffState>, mode: DiffMode, scope: Option<NorelScope>) -> AnyElement {
    let items = vec![
        NorelSegmentItem::new("split", "Split"),
        NorelSegmentItem::new("unified", "Unified"),
    ];
    let target = state.clone();
    NorelSegmentedControl::new(
        ("norel-diff-mode", state.entity_id().as_u64()),
        items,
        mode_slug(mode),
    )
    .xsmall()
    .full_width(false)
    .when_some(scope, NorelSegmentedControl::scope)
    .on_change(move |v, _, cx| {
        let mode = mode_from_slug(v.as_ref());
        target.update(cx, |s, cx| s.set_mode(mode, cx));
    })
    .into_any_element()
}

impl NorelDiffFrame {
    /// Square-cornered inner [`Diff`]: highlighting off, opaque code background.
    fn code_view(&self, st: &StyleSpec, card: CardStyle, multi: bool, bold: bool) -> Diff {
        let s = st.colors.surfaces;
        let code_bg = if st.use_mono_ui || card == CardStyle::EditorialRule {
            s.surface
        } else {
            s.surface_container_lowest
        };
        let separator = if st.use_mono_ui {
            DiffHunkSeparator::Metadata
        } else {
            DiffHunkSeparator::Simple
        };
        let indicator = if self.change_bars {
            DiffChangeIndicator::Bars
        } else {
            DiffChangeIndicator::Signs
        };
        Diff::new(&self.state)
            .syntax_highlight(false)
            .line_number(self.line_numbers)
            .soft_wrap(self.soft_wrap)
            .header_visible(multi)
            .sticky_header(multi)
            .hunk_separator(separator)
            .change_indicator(indicator)
            .hover_highlight(DiffHoverHighlight::Line)
            .size_full()
            .min_h(px(0.))
            .when(bold, |d| {
                d.border_1().border_color(rgba_to_hsla(st.colors.outline))
            })
            .when(!bold, Styled::border_0)
            .bg(rgba_to_hsla(code_bg.with_alpha(255)))
    }
}

impl RenderOnce for NorelDiffFrame {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (preset, visual, inset) = resolve_card_frame(self.scope, cx);
        let st = &preset.style;
        let card = resolve_card_style(None, &self.scope.unwrap_or_default(), st);
        let (files, title, (added, removed), mode) = {
            let s = self.state.read(cx);
            let title = self
                .title
                .clone()
                .unwrap_or_else(|| default_title(s.files()));
            (s.files().len(), title, change_totals(s.files()), s.mode())
        };
        let bold = st.border_style == BorderStyle::BoldInk;
        let diff = self.code_view(st, card, files > 1, bold);
        let badge = |text: String| {
            NorelBadge::new(text)
                .small()
                .when_some(self.scope, NorelBadge::scope)
        };
        let header = h_flex()
            .flex_none()
            .w_full()
            .min_w(px(0.))
            .items_center()
            .gap(px(st.spacing.sm))
            .px(px(st.spacing.sm.max(inset)))
            .py(px(st.spacing.sm))
            .child(
                div()
                    .min_w(px(0.))
                    .truncate()
                    .font_family(norel_mono_font(cx))
                    .text_size(px(st.typography.caption_px))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            )
            .child(badge(format!("+{added}")).success())
            .child(badge(format!("\u{2212}{removed}")).danger())
            .child(div().flex_1())
            .children(self.toolbar)
            .when(self.mode_switch, |d| {
                d.child(mode_switch(&self.state, mode, self.scope))
            });
        let rule = (card != CardStyle::BorderlessTonal).then(|| {
            let h = if bold { 2.0 } else { 1.0 };
            div().flex_none().w_full().h(px(h)).bg(visual.border_color)
        });
        let body = div()
            .flex()
            .flex_col()
            .map(|d| {
                if self.fill {
                    d.flex_1()
                } else {
                    d.h(self.body_height)
                }
            })
            .min_w(px(0.))
            .min_h(px(0.))
            .px(px(inset))
            .pb(px(inset))
            .when(rule.is_none(), |d| d.pt(px(st.spacing.xxs)))
            .child(diff);
        let mut style = StyleRefinement::default()
            .flex()
            .flex_col()
            .w_full()
            .min_w(px(0.));
        if self.fill {
            style = style.h_full().min_h(px(0.));
        }
        style.refine(&self.style);
        let mut children = vec![header.into_any_element()];
        children.extend(rule.map(IntoElement::into_any_element));
        children.push(body.into_any_element());
        paint_surface_container(
            visual,
            rgba_to_hsla(st.colors.on_surface),
            false,
            style,
            children,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dock_skin::card_frame_visual;
    use norel_design::pal::{BackdropCapability, PlatformCapabilities};
    use norel_design::preset::{DesignConfig, DesignPreset, PresetId};
    use norel_design::spec::ThemeMode;

    const PATCH: &str = "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n\
@@ -1,2 +1,2 @@\n-old\n+new\n same\n\
diff --git a/src/b.rs b/src/b.rs\n--- a/src/b.rs\n+++ b/src/b.rs\n\
@@ -1 +1,2 @@\n keep\n+added\n";

    #[test]
    fn two_file_patch_titles_and_sums() {
        let files = DiffFile::parse(PATCH).unwrap_or_default();
        assert_eq!(files.len(), 2);
        assert_eq!(default_title(&files).as_ref(), "2 files");
        assert_eq!(change_totals(&files), (2, 1));
        assert_eq!(default_title(&files[..1]).as_ref(), "src/a.rs");
        assert_eq!(default_title(&[]).as_ref(), "0 files");
    }

    #[test]
    fn mode_slug_round_trips() {
        for mode in [DiffMode::Split, DiffMode::Unified] {
            assert_eq!(mode_from_slug(mode_slug(mode)), mode);
        }
        assert_eq!(mode_from_slug("bogus"), DiffMode::Unified);
    }

    #[test]
    fn frame_defaults_and_inset_match_contract_for_all_presets() {
        // `PresetId::ALL`: Precision, Tonal, Paper, Atmosphere, Tactile, Swiss, Terminal, Ceramic.
        let want = [3.0, 6.0, 2.0, 6.0, 4.0, 2.0, 2.0, 6.0];
        let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
        for (id, want) in PresetId::ALL.into_iter().zip(want) {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let mut cfg = DesignConfig::for_preset(id);
                cfg.mode = mode;
                let p = DesignPreset::resolve(cfg, caps);
                let (_, got) = card_frame_visual(&p, None, BackdropCapability::Opaque);
                assert!(
                    (got - want).abs() < 1e-4,
                    "{id:?}/{mode:?}: {got} != {want}"
                );
            }
        }
        assert!((DEFAULT_DIFF_BODY_HEIGHT_PX - 360.0).abs() < 1e-4);
    }
}
