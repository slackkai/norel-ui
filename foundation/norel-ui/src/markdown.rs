//! Themed text views backed by GPUI's native Markdown parser, selection and virtual list.
use gpui_kit::base::text::{
    CodeBlock, MarkdownExtensions, TextView, TextViewMotion, TextViewStyle,
};
pub use gpui_kit::base::text::{SelectionFormat, TaskToggleEvent, TextViewState as MarkdownState};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::highlighter::HighlightTheme;
use gpui_kit::{
    App, ClipboardItem, ElementId, Entity, HighlightStyle, ImageSource, IntoElement, RenderOnce,
    SharedString, SharedUri, StyleRefinement, Styled, Window, px,
};
use norel_design::spec::{BorderStyle, StyleSpec};
use norel_design::{NorelScope, SurfaceLevel};
use std::{
    ops::Range,
    sync::{Arc, OnceLock},
};

use crate::{
    NorelButton, norel_mono_font, norel_sans_font, norel_serif_font, resolve_scoped_preset,
    rgba_to_hsla, scoped_surface_bg,
};

fn no_raw_html_extensions() -> &'static MarkdownExtensions {
    // Calling `.markdown_raw_html(false)` per render bumps gpui-base's global
    // revision counter and forces TextViewState to re-parse every frame. Reuse
    // one stable MarkdownExtensions value across all renders.
    static EXT: OnceLock<MarkdownExtensions> = OnceLock::new();
    EXT.get_or_init(|| MarkdownExtensions::default().raw_html(false))
}

/// Inline by default. Use `scrollable(true)` in a bounded container for a virtualized document.
/// Links and images require an explicit host handler before they can access external resources.
#[derive(IntoElement)]
pub struct NorelMarkdown {
    id: ElementId,
    view: TextView,
    scope: Option<NorelScope>,
    copy_code: bool,
    links: bool,
}

impl NorelMarkdown {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        let id = id.into();
        Self::wrap(id.clone(), TextView::markdown(id, text))
    }

    /// Retain a MarkdownState in the caller and use set_text or push_str on it between frames.
    pub fn from_state(state: &Entity<MarkdownState>) -> Self {
        Self::wrap(("markdown", state.entity_id()).into(), TextView::new(state))
    }

    fn wrap(id: ElementId, view: TextView) -> Self {
        Self {
            id,
            view: view
                .markdown_extensions(no_raw_html_extensions().clone())
                .selectable(true)
                .scrollable(false)
                .image_source(|_| "icons/file-text.svg".into()),
            scope: None,
            copy_code: true,
            links: false,
        }
    }

    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    #[must_use]
    pub fn copy_code(mut self, enabled: bool) -> Self {
        self.copy_code = enabled;
        self
    }

    #[must_use]
    pub fn selectable(mut self, enabled: bool) -> Self {
        self.view = self.view.selectable(enabled);
        self
    }

    #[must_use]
    pub fn selection_format(mut self, format: SelectionFormat) -> Self {
        self.view = self.view.selection_format(format);
        self
    }

    #[must_use]
    pub fn scrollable(mut self, enabled: bool) -> Self {
        self.view = self.view.scrollable(enabled);
        self
    }

    /// The host decides which targets can be opened.
    #[must_use]
    pub fn on_link(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.links = true;
        self.view = self
            .view
            .on_link_click(move |url, _, w, cx| handler(url, w, cx));
        self
    }

    #[must_use]
    pub fn image_source(
        mut self,
        resolve: impl Fn(&SharedUri) -> ImageSource + Send + Sync + 'static,
    ) -> Self {
        self.view = self.view.image_source(resolve);
        self
    }

    #[must_use]
    pub fn on_task_toggle(
        mut self,
        handler: impl Fn(&TaskToggleEvent, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.view = self.view.on_task_toggle(handler);
        self
    }
}

// TextView compares Arc identity to invalidate both measured rows and fence tokens.
// Keep one resolver per mounted document, including documents in opposite color scopes.
type FenceHighlighter = dyn Fn(&CodeBlock) -> Vec<(Range<usize>, HighlightStyle)> + Send + Sync;
struct Syntax {
    style: StyleSpec,
    source: Arc<HighlightTheme>,
    highlight: Arc<FenceHighlighter>,
}
impl Syntax {
    fn new(style: &StyleSpec, cx: &App) -> Self {
        let source = cx.theme().highlight_theme.clone();
        // The global palette was already projected when the preset was applied.
        // Share it across chat messages and only project an actual color override.
        let base = crate::active_design_preset(cx).style;
        let syntax = if base.colors == style.colors && base.mode == style.mode {
            source.clone()
        } else {
            let mut theme = cx.theme().clone();
            crate::editor::palette::project(&mut theme, style);
            theme.highlight_theme
        };
        Self {
            style: *style,
            source,
            highlight: Arc::new(move |block| {
                let Some(tag) = block.lang() else {
                    return Vec::new();
                };
                crate::editor::code_styles(
                    crate::CodeLanguage::detect(&tag),
                    &block.code(),
                    syntax.as_ref(),
                )
            }),
        }
    }
    fn for_view(
        id: ElementId,
        st: &StyleSpec,
        w: &mut Window,
        cx: &mut App,
    ) -> Arc<FenceHighlighter> {
        let cached = w.use_keyed_state((id, "markdown-syntax"), cx, |_, cx| Self::new(st, cx));
        let old = cached.read(cx);
        if old.style != *st || !Arc::ptr_eq(&old.source, &cx.theme().highlight_theme) {
            cached.update(cx, |slot, cx| *slot = Self::new(st, cx));
        }
        cached.read(cx).highlight.clone()
    }
}

impl RenderOnce for NorelMarkdown {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = self.scope.as_ref();
        let preset = resolve_scoped_preset(scope, cx);
        let st = &preset.style;
        let colors = &st.colors;
        let fg = rgba_to_hsla(colors.on_surface);
        let muted = rgba_to_hsla(colors.on_surface_muted);
        let surface_bg = scoped_surface_bg(&preset, scope, SurfaceLevel::Canvas, cx);
        let link = rgba_to_hsla(crate::editor::palette::readable_on(
            colors.primary,
            surface_bg,
            colors.on_surface,
        ));
        let primary = rgba_to_hsla(colors.primary);
        let border = rgba_to_hsla(colors.outline_variant);
        // Use opaque elevated surfaces so code blocks and inline spans stay distinct from the canvas
        // and keep syntax contrast valid even when the host uses translucent Atmosphere backdrop.
        let code_bg = colors.surfaces.surface_container_lowest;
        let inline_bg = colors.surfaces.surface_container_low;
        let code = rgba_to_hsla(code_bg);
        let inline_code = rgba_to_hsla(inline_bg);
        let code_block_style = StyleRefinement::default()
            .bg(code)
            .pt(px(if self.copy_code { 36. } else { st.spacing.sm }))
            .rounded(px(st.radius.sm));
        let code_block_style = match st.border_style {
            BorderStyle::None => code_block_style.border_0(),
            BorderStyle::BoldInk => code_block_style
                .border_2()
                .border_color(rgba_to_hsla(colors.outline)),
            BorderStyle::BeveledChassis => code_block_style
                .border_1()
                .border_color(rgba_to_hsla(colors.outline)),
            _ => code_block_style.border_1().border_color(border),
        };
        let mut style = TextViewStyle::default()
            .with_foreground(fg)
            .with_muted_foreground(muted)
            .with_link(link)
            .with_link_hover(link)
            .with_selection(primary.alpha(if st.mode.is_dark() { 0.24 } else { 0.18 }))
            .with_border(border)
            .with_code_background(code)
            .with_code_block(code_block_style)
            .with_inline_code_style(
                StyleRefinement::default()
                    .font_family(norel_mono_font(cx))
                    .bg(inline_code)
                    .rounded(px(st.radius.sm)),
            )
            .with_blockquote_style(
                StyleRefinement::default()
                    .border_color(link)
                    .text_color(muted),
            )
            .with_table_head(StyleRefinement::default().bg(inline_code).text_color(fg))
            .with_table_row_hover(primary.alpha(0.06))
            .with_dark(st.mode.is_dark());
        if st.use_serif_headings {
            let serif = norel_serif_font(cx);
            style =
                style.with_heading(move |_| StyleRefinement::default().font_family(serif.clone()));
        }
        let syntax = Syntax::for_view(self.id, st, w, cx);
        let mut view = self
            .view
            .style(style)
            .motion(TextViewMotion::default())
            .shared_code_block_highlighter(syntax);
        if !self.links {
            view = view.link(|_, _| None).on_link_click(|_, _, _, _| {});
        }
        if self.copy_code {
            view = view.code_block_actions(move |block, _, _| {
                let text = block.code();
                let button = NorelButton::new("copy-markdown-code");
                let button = if let Some(scope) = self.scope {
                    button.scope(scope)
                } else {
                    button
                };
                button
                    .xsmall()
                    .ghost()
                    .label("Copy")
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()))
                    })
            });
        }
        let body_font = if st.use_mono_ui {
            norel_mono_font(cx)
        } else {
            norel_sans_font(cx)
        };
        view.w_full()
            .min_w(px(0.))
            .text_size(px(st.typography.body_px))
            .font_family(body_font)
    }
}

/// Apply a task toggle to its source only if the byte range still refers to the expected marker.
pub fn update_markdown_task(
    text: &mut String,
    range: std::ops::Range<usize>,
    checked: bool,
) -> bool {
    let Some(marker) = text.get(range.clone()) else {
        return false;
    };
    match (marker, checked) {
        ("[ ]", true) => text.replace_range(range, "[x]"),
        ("[x]" | "[X]", false) => text.replace_range(range, "[ ]"),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn task_ranges_are_utf8_byte_offsets_and_reject_stale_toggles() {
        let mut text = String::from("一\n- [ ] two");
        assert!(update_markdown_task(&mut text, 6..9, true));
        assert_eq!(text, "一\n- [x] two");
        assert!(!update_markdown_task(&mut text, 6..9, true));
        assert!(!update_markdown_task(&mut text, 1..4, false));
        assert!(update_markdown_task(&mut text, 6..9, false));
    }

    #[test]
    fn markdown_extensions_singleton_is_reused_without_bumping_revision() {
        assert!(std::ptr::eq(
            no_raw_html_extensions(),
            no_raw_html_extensions()
        ));
    }
}
