//! Six-language single-select (`NorelSelect`) and searchable/multi-select (`NorelCombobox`)
//! wrappers around upstream `gpui-component` `Select` and `Combobox`.
//!
//! Suppresses upstream's post-`refine_style` focus border override via
//! `.appearance(false).border_0().focus_ring(false)` and delegates outer trigger framing to
//! [`crate::picker_style`] (`CrispBox`, `FilledPill`, `UnderlineRule`, `GlassField`,
//! `RecessedWell`, `BoldGridBox`), preserving 100% of upstream keyboard navigation, filtering,
//! multi-selection, and virtualized dropdown menus.

use gpui_kit::component::combobox::{Combobox, ComboboxState};
use gpui_kit::component::searchable_list::{SearchableListDelegate, SearchableListItem};
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::{FocusableExt as _, Sizable, Size};
use gpui_kit::{
    App, Entity, Focusable as _, IntoElement, Length, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, prelude::FluentBuilder as _,
};
use norel_design::spec::{InputStyle, NorelScope};

use crate::input_frame_style::FrameBorder;
use crate::picker_style::{render_picker_frame, resolve_picker_visual};
use crate::scope::with_scoped_preset;
use crate::theme_bridge::{density_control_size, rgba_to_hsla};

#[derive(Default)]
struct PickerCommonOptions {
    size: Option<Size>,
    placeholder: Option<SharedString>,
    search_placeholder: Option<SharedString>,
    aria_label: Option<SharedString>,
    cleanable: bool,
    highlight_matches: bool,
    invalid: bool,
    disabled: bool,
    menu_width: Option<Length>,
    menu_max_h: Option<Length>,
    input_style_override: Option<InputStyle>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

macro_rules! impl_picker_common {
    ($ty:ident) => {
        impl<D> $ty<D>
        where
            D: SearchableListDelegate + 'static,
            <D::Item as SearchableListItem>::Value: PartialEq + Clone,
        {
            /// Sets an explicit [`Size`] instead of tracking the active preset's density.
            #[must_use]
            pub fn size(mut self, size: Size) -> Self {
                self.opts.size = Some(size);
                self
            }

            /// Uses `Size::XSmall`.
            #[must_use]
            pub fn xsmall(self) -> Self {
                self.size(Size::XSmall)
            }

            /// Uses `Size::Small`.
            #[must_use]
            pub fn small(self) -> Self {
                self.size(Size::Small)
            }

            /// Uses `Size::Medium`.
            #[must_use]
            pub fn medium(self) -> Self {
                self.size(Size::Medium)
            }

            /// Uses `Size::Large`.
            #[must_use]
            pub fn large(self) -> Self {
                self.size(Size::Large)
            }

            /// Sets the placeholder shown when no option is selected.
            #[must_use]
            pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
                self.opts.placeholder = Some(placeholder.into());
                self
            }

            /// Sets the search input placeholder inside the searchable dropdown.
            #[must_use]
            pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
                self.opts.search_placeholder = Some(placeholder.into());
                self
            }

            /// Displays a clear button when one or more values are selected.
            #[must_use]
            pub fn cleanable(mut self, cleanable: bool) -> Self {
                self.opts.cleanable = cleanable;
                self
            }

            /// Highlights matched substrings in dropdown rows during search filtering.
            #[must_use]
            pub fn highlight_matches(mut self, highlight: bool) -> Self {
                self.opts.highlight_matches = highlight;
                self
            }

            /// Disables pointer and keyboard interaction on the picker trigger.
            #[must_use]
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.opts.disabled = disabled;
                self
            }

            /// Highlights the trigger frame in validation-error state using the preset `danger` token.
            #[must_use]
            pub fn invalid(mut self, invalid: bool) -> Self {
                self.opts.invalid = invalid;
                self
            }

            /// Sets the accessible label forwarded to the picker trigger.
            #[must_use]
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.opts.aria_label = Some(label.into());
                self
            }

            /// Sets the dropdown menu width (`Length::Auto` matches trigger width).
            #[must_use]
            pub fn menu_width(mut self, width: impl Into<Length>) -> Self {
                self.opts.menu_width = Some(width.into());
                self
            }

            /// Sets the maximum height of the dropdown menu.
            #[must_use]
            pub fn menu_max_h(mut self, max_h: impl Into<Length>) -> Self {
                self.opts.menu_max_h = Some(max_h.into());
                self
            }

            /// Overrides the active preset's [`InputStyle`] for this trigger frame.
            #[must_use]
            pub fn input_style(mut self, style: InputStyle) -> Self {
                self.opts.input_style_override = Some(style);
                self
            }

            /// Applies an optional local [`NorelScope`] override.
            #[must_use]
            pub fn scope(mut self, scope: NorelScope) -> Self {
                self.opts.scope = Some(scope);
                self
            }
        }

        impl<D> Sizable for $ty<D>
        where
            D: SearchableListDelegate + 'static,
            <D::Item as SearchableListItem>::Value: PartialEq + Clone,
        {
            fn with_size(self, size: impl Into<Size>) -> Self {
                self.size(size.into())
            }
        }

        impl<D> Styled for $ty<D>
        where
            D: SearchableListDelegate + 'static,
            <D::Item as SearchableListItem>::Value: PartialEq + Clone,
        {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.opts.style
            }
        }
    };
}

/// Six-language single-select dropdown wrapping upstream [`Select`].
#[derive(IntoElement)]
pub struct NorelSelect<D: SearchableListDelegate + 'static>
where
    <D::Item as SearchableListItem>::Value: PartialEq + Clone,
{
    state: Entity<SelectState<D>>,
    title_prefix: Option<SharedString>,
    opts: PickerCommonOptions,
}

impl_picker_common!(NorelSelect);

impl<D> NorelSelect<D>
where
    D: SearchableListDelegate + 'static,
    <D::Item as SearchableListItem>::Value: PartialEq + Clone,
{
    /// Creates a new six-language select bound to an existing upstream [`SelectState`].
    #[must_use]
    pub fn new(state: &Entity<SelectState<D>>) -> Self {
        Self {
            state: state.clone(),
            title_prefix: None,
            opts: PickerCommonOptions::default(),
        }
    }

    /// Sets a static label prefix shown before the selected title in the trigger.
    #[must_use]
    pub fn title_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.title_prefix = Some(prefix.into());
        self
    }
}

impl<D> RenderOnce for NorelSelect<D>
where
    D: SearchableListDelegate + 'static,
    <D::Item as SearchableListItem>::Value: PartialEq + Clone,
{
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opts = self.opts;
        let scope = opts.scope.unwrap_or_default();
        let fh = self.state.read(cx).focus_handle(cx);
        let focused = !opts.disabled && (fh.is_focused(window) || fh.contains_focused(window, cx));
        let (size, mut visual, fg, danger) = with_scoped_preset(opts.scope.as_ref(), cx, |res| {
            let style = &res.preset().style;
            let size = opts
                .size
                .unwrap_or_else(|| density_control_size(scope.density.unwrap_or(style.density)));
            let input_style = opts.input_style_override.unwrap_or(style.input_style);
            let visual =
                resolve_picker_visual(style, input_style, focused, size, scope, res.backdrop());
            (
                size,
                visual,
                rgba_to_hsla(style.colors.on_surface),
                rgba_to_hsla(style.colors.danger),
            )
        });
        if opts.invalid {
            visual.border = recolor_picker_border(visual.border, danger);
        }

        let inner = Select::new(&self.state)
            .appearance(false)
            .border_0()
            .focus_ring(false)
            .with_size(size)
            .cleanable(opts.cleanable)
            .highlight_matches(opts.highlight_matches)
            .disabled(opts.disabled)
            .when_some(opts.aria_label, |s, label| s.accessibility_label(label))
            .when_some(opts.placeholder, |s, p| s.placeholder(p))
            .when_some(opts.search_placeholder, |s, p| s.search_placeholder(p))
            .when_some(self.title_prefix, |s, p| s.title_prefix(p))
            .when_some(opts.menu_width, |s, w| s.menu_width(w))
            .when_some(opts.menu_max_h, |s, h| s.menu_max_h(h));

        render_picker_frame(visual, fg, opts.disabled, opts.style, inner)
    }
}

/// Six-language searchable single/multi-select combobox wrapping upstream [`Combobox`].
#[derive(IntoElement)]
pub struct NorelCombobox<D: SearchableListDelegate + 'static>
where
    <D::Item as SearchableListItem>::Value: PartialEq + Clone,
{
    state: Entity<ComboboxState<D>>,
    opts: PickerCommonOptions,
}

impl_picker_common!(NorelCombobox);

impl<D> NorelCombobox<D>
where
    D: SearchableListDelegate + 'static,
    <D::Item as SearchableListItem>::Value: PartialEq + Clone,
{
    /// Creates a new six-language combobox bound to an existing upstream [`ComboboxState`].
    #[must_use]
    pub fn new(state: &Entity<ComboboxState<D>>) -> Self {
        Self {
            state: state.clone(),
            opts: PickerCommonOptions::default(),
        }
    }
}

impl<D> RenderOnce for NorelCombobox<D>
where
    D: SearchableListDelegate + 'static,
    <D::Item as SearchableListItem>::Value: PartialEq + Clone,
{
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opts = self.opts;
        let scope = opts.scope.unwrap_or_default();
        let fh = self.state.read(cx).focus_handle(cx);
        let focused = !opts.disabled && (fh.is_focused(window) || fh.contains_focused(window, cx));
        let (size, mut visual, fg, danger) = with_scoped_preset(opts.scope.as_ref(), cx, |res| {
            let style = &res.preset().style;
            let size = opts
                .size
                .unwrap_or_else(|| density_control_size(scope.density.unwrap_or(style.density)));
            let input_style = opts.input_style_override.unwrap_or(style.input_style);
            let visual =
                resolve_picker_visual(style, input_style, focused, size, scope, res.backdrop());
            (
                size,
                visual,
                rgba_to_hsla(style.colors.on_surface),
                rgba_to_hsla(style.colors.danger),
            )
        });
        if opts.invalid {
            visual.border = recolor_picker_border(visual.border, danger);
        }

        let inner = Combobox::new(&self.state)
            .appearance(false)
            .border_0()
            .focus_ring(false)
            .with_size(size)
            .cleanable(opts.cleanable)
            .highlight_matches(opts.highlight_matches)
            .disabled(opts.disabled)
            .when_some(opts.placeholder, |c, p| c.placeholder(p))
            .when_some(opts.search_placeholder, |c, p| c.search_placeholder(p))
            .when_some(opts.menu_width, |c, w| c.menu_width(w))
            .when_some(opts.menu_max_h, |c, h| c.menu_max_h(h));

        render_picker_frame(visual, fg, opts.disabled, opts.style, inner)
    }
}

const fn recolor_picker_border(border: FrameBorder, color: gpui_kit::Hsla) -> FrameBorder {
    match border {
        FrameBorder::All1(_) => FrameBorder::All1(color),
        FrameBorder::All2(_) => FrameBorder::All2(color),
        FrameBorder::BottomOnly {
            thickness_px,
            pad_bottom_px,
            ..
        } => FrameBorder::BottomOnly {
            thickness_px,
            pad_bottom_px,
            color,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::px;

    #[test]
    fn picker_common_options_defaults_are_clean() {
        let opts = PickerCommonOptions::default();
        assert!(opts.size.is_none());
        assert!(opts.placeholder.is_none());
        assert!(opts.search_placeholder.is_none());
        assert!(!opts.cleanable && !opts.highlight_matches && !opts.disabled);
        assert!(opts.menu_width.is_none() && opts.menu_max_h.is_none());
        assert!(opts.input_style_override.is_none() && opts.scope.is_none());
        let _ = Length::from(px(240.0));
    }
}
