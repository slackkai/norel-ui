//! Preset-morphing single-line input frame wrapping upstream `gpui-component` [`Input`]
//! with `appearance(false).bordered(false).focus_bordered(false)` so IME, text selection,
//! undo/redo, context menu, and clear button stay 100% intact across all six [`InputStyle`]s:
//! `CrispBox`, `FilledPill`, `UnderlineRule`, `GlassField`, `RecessedWell`, and `BoldGridBox`.

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Sizable, Size};
use gpui_kit::{
    AnyElement, App, Entity, Focusable as _, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::spec::{InputStyle, NorelScope};

use crate::input_frame_style::{FrameBorder, resolve_input_frame_visual};
use crate::scope::with_scoped_preset;
use crate::theme_bridge::{density_control_size, rgba_to_hsla};

/// Adaptive single-line text input frame morphing cleanly across all six [`InputStyle`] paradigms.
#[derive(IntoElement)]
pub struct NorelInputFrame {
    state: Entity<InputState>,
    size: Option<Size>,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    cleanable: bool,
    mask_toggle: bool,
    invalid: bool,
    disabled: bool,
    readonly: bool,
    aria_label: Option<SharedString>,
    input_style_override: Option<InputStyle>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelInputFrame {
    /// Creates a new adaptive input frame bound to an existing upstream [`InputState`].
    #[must_use]
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            size: None,
            prefix: None,
            suffix: None,
            cleanable: false,
            mask_toggle: false,
            invalid: false,
            disabled: false,
            readonly: false,
            aria_label: None,
            input_style_override: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets an explicit [`Size`] instead of tracking the active preset's [`norel_design::Density`].
    #[must_use]
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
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

    /// Places a leading icon or inline addon inside the input before the text field.
    #[must_use]
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// Places a trailing icon or inline addon inside the input after the text field.
    #[must_use]
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    /// Shows the upstream clear button when the field is editable and non-empty.
    #[must_use]
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }

    /// Shows the upstream password visibility toggle button (pair with `InputState::masked(true)`).
    #[must_use]
    pub fn mask_toggle(mut self, mask_toggle: bool) -> Self {
        self.mask_toggle = mask_toggle;
        self
    }

    /// Displays the field frame in validation-error state using the active preset's `danger` token.
    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Disables editing and pointer interaction on the input field.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the input read-only (selectable and copyable, rejects text mutations).
    #[must_use]
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Sets the accessible label forwarded to the wrapped [`Input`].
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Overrides the preset's [`InputStyle`].
    #[must_use]
    pub fn input_style(mut self, style: InputStyle) -> Self {
        self.input_style_override = Some(style);
        self
    }

    /// Applies an optional local [`NorelScope`] override (`density`, `radius_override`, `accent_override`).
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl Sizable for NorelInputFrame {
    fn with_size(self, size: impl Into<Size>) -> Self {
        self.size(size.into())
    }
}

impl Styled for NorelInputFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelInputFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = self.scope.unwrap_or_default();
        let focused = !self.disabled && self.state.read(cx).focus_handle(cx).is_focused(window);
        let (size, mut visual, text_color, danger) =
            with_scoped_preset(self.scope.as_ref(), cx, |resolved| {
                let style = &resolved.preset().style;
                let effective_density = scope.density.unwrap_or(style.density);
                let size = self
                    .size
                    .unwrap_or_else(|| density_control_size(effective_density));
                let input_style = self.input_style_override.unwrap_or(style.input_style);
                let visual = resolve_input_frame_visual(
                    style,
                    input_style,
                    focused,
                    size,
                    scope,
                    resolved.backdrop(),
                );
                (
                    size,
                    visual,
                    rgba_to_hsla(style.colors.on_surface),
                    rgba_to_hsla(style.colors.danger),
                )
            });
        if self.invalid {
            visual.border = recolor_frame_border(visual.border, danger);
        }

        let inner_input = Input::new(&self.state)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .with_size(size)
            .cleanable(self.cleanable)
            .when(self.mask_toggle, Input::mask_toggle)
            .disabled(self.disabled)
            .readonly(self.readonly)
            .when_some(self.aria_label, |this, label| this.aria_label(label))
            .when_some(self.prefix, |this, el| this.prefix(el))
            .when_some(self.suffix, |this, el| this.suffix(el));

        let sheen_radius = (visual.radius_px - 1.0).max(0.0);
        let has_overlay = visual.top_sheen.is_some() || visual.bottom_sheen.is_some();

        let mut frame = div()
            .when(has_overlay, |this| this.relative())
            .flex()
            .items_center()
            .w_full()
            .min_w(px(0.0))
            .rounded(px(visual.radius_px))
            .text_color(text_color)
            .when_some(visual.bg, |this, bg| this.bg(rgba_to_hsla(bg)))
            .when(visual.extra_px > 0.0, |this| this.px(px(visual.extra_px)))
            .when(!visual.shadows.is_empty(), |this| {
                this.shadow(visual.shadows)
            })
            .when(self.disabled, |this| this.opacity(0.62));

        frame = match visual.border {
            FrameBorder::All1(color) => frame.border_1().border_color(color),
            FrameBorder::All2(color) => frame.border_2().border_color(color),
            FrameBorder::BottomOnly {
                thickness_px,
                pad_bottom_px,
                color,
            } => frame
                .when(thickness_px > 1.5, |this| this.border_b_2())
                .when(thickness_px <= 1.5, |this| this.border_b_1())
                .pb(px(pad_bottom_px))
                .border_color(color),
        };

        frame.style().refine(&self.style);
        frame
            .child(inner_input)
            .when_some(visual.top_sheen, |this, sheen| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(sheen_radius))
                        .border_t_1()
                        .border_color(sheen),
                )
            })
            .when_some(visual.bottom_sheen, |this, sheen| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(sheen_radius))
                        .border_b_1()
                        .border_color(sheen),
                )
            })
    }
}

const fn recolor_frame_border(border: FrameBorder, color: gpui_kit::Hsla) -> FrameBorder {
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
