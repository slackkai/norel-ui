//! Eight-language date & time wrappers around upstream `gpui-component` `Calendar`,
//! `DatePicker` and `TimeField` (zero `jiff` dependency, zero `PresetId`, zero clip).
//!
//! * [`NorelCalendarFrame`] mounts a borderless `Calendar` inside the shared `NorelSurface` card
//!   pipeline (concentric inset, optional title row and mono selection footer).
//! * [`NorelDatePicker`] / [`NorelTimeField`] suppress upstream chrome
//!   (`DatePicker::appearance(false).border_0().focus_ring(false)`; `TimeField` nulled via
//!   refined style) and delegate the outer frame to [`crate::picker_style`], so all six
//!   `InputStyle`s apply. Popup chrome stays upstream/theme-projected (no restyle hook).

use gpui_kit::component::calendar::{Calendar, CalendarState};
use gpui_kit::component::date_picker::{DatePicker, DatePickerState, DateRangePreset};
use gpui_kit::component::time_field::{TimeField, TimeFieldState};
use gpui_kit::component::{Disableable as _, FocusableExt as _, Sizable, Size};
use gpui_kit::{
    AnyElement, App, Entity, FocusHandle, Focusable as _, FontWeight, Hsla, IntoElement,
    ParentElement as _, Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window,
    div, prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::{InputStyle, NorelScope};

use crate::datetime_style::{resolve_calendar_frame_visual, time_field_null_style};
use crate::extras_style::{builder_setters, impl_styled};
use crate::input_frame_style::{FrameBorder, InputFrameVisual};
use crate::picker_style::{render_picker_frame, resolve_picker_visual};
use crate::scope::{
    resolve_scoped_preset, scoped_backdrop, scoped_heading_font, scoped_ui_font, with_scoped_preset,
};
use crate::surface::paint_surface_container;
use crate::theme_bridge::{density_control_size, norel_mono_font, rgba_to_hsla};

/// Resolved shared picker-frame context for field-like wrappers (date, time, color).
pub(crate) struct FieldFrame {
    pub preset: DesignPreset,
    pub size: Size,
    pub visual: InputFrameVisual,
    pub fg: Hsla,
}

/// Mirrors `NorelSelect`'s frame resolution: density-tracked size, `InputStyle` override, and
/// focus-within detection on the upstream state's [`FocusHandle`].
pub(crate) fn resolve_field_frame(
    scope: Option<NorelScope>,
    (size, input_style): (Option<Size>, Option<InputStyle>),
    fh: &FocusHandle,
    disabled: bool,
    window: &Window,
    cx: &App,
) -> FieldFrame {
    let preset = resolve_scoped_preset(scope.as_ref(), cx);
    let backdrop = scoped_backdrop(&preset, scope.as_ref(), cx);
    let scope = scope.unwrap_or_default();
    let size =
        size.unwrap_or_else(|| density_control_size(scope.density.unwrap_or(preset.style.density)));
    let input_style = input_style.unwrap_or(preset.style.input_style);
    let focused = !disabled && (fh.is_focused(window) || fh.contains_focused(window, cx));
    let visual = resolve_picker_visual(&preset.style, input_style, focused, size, scope, backdrop);
    let fg = rgba_to_hsla(preset.style.colors.on_surface);
    FieldFrame {
        preset,
        size,
        visual,
        fg,
    }
}

/// Recolours any [`FrameBorder`] variant (used for the invalid-time `danger` border).
const fn recolor_border(border: FrameBorder, color: Hsla) -> FrameBorder {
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

/// Eight-language calendar card wrapping a borderless upstream [`Calendar`].
#[derive(IntoElement)]
pub struct NorelCalendarFrame {
    state: Entity<CalendarState>,
    months: usize,
    title: Option<SharedString>,
    show_selection: bool,
    size: Size,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelCalendarFrame {
    /// Creates a one-month calendar card bound to an upstream [`CalendarState`].
    #[must_use]
    pub fn new(state: &Entity<CalendarState>) -> Self {
        Self {
            state: state.clone(),
            months: 1,
            title: None,
            show_selection: true,
            size: Size::Medium,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    builder_setters! {
        /// Number of side-by-side months (minimum `1`).
        number_of_months(n: usize) => months = n.max(1);
        /// Optional heading row (serif on editorial languages, mono on terminal languages).
        title(t: impl Into<SharedString>) => title = Some(t.into());
        /// Shows the mono `Selected · YYYY-MM-DD` footer (default `true`).
        show_selection(on: bool) => show_selection = on;
        /// Day-cell [`Size`] (default `Size::Medium`).
        size(s: Size) => size = s;
        /// Applies an optional local [`NorelScope`] override.
        scope(s: NorelScope) => scope = Some(s);
    }
}

impl RenderOnce for NorelCalendarFrame {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_title = self.title.is_some();
        let (v, typo, fg, gap_sm, title_font) = with_scoped_preset(self.scope.as_ref(), cx, |sd| {
            let p = sd.preset();
            let v = resolve_calendar_frame_visual(
                &p.style,
                &p.feedback,
                self.scope.unwrap_or_default(),
                sd.backdrop(),
            );
            let font = has_title.then(|| {
                if v.title_serif {
                    scoped_heading_font(p, cx)
                } else {
                    scoped_ui_font(p, cx)
                }
            });
            (
                v,
                p.style.typography,
                rgba_to_hsla(p.style.colors.on_surface),
                p.style.spacing.sm,
                font,
            )
        });
        let mut children: Vec<AnyElement> = Vec::with_capacity(3);
        if let (Some(title), Some(font)) = (self.title, title_font) {
            let title_row = div()
                .font_family(font)
                .text_size(px(typo.subheading_px))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title);
            children.push(title_row.into_any_element());
        }
        let body = Calendar::new(&self.state)
            .number_of_months(self.months)
            .with_size(self.size)
            .border_0()
            .rounded(px(0.0))
            .p(px(0.0))
            .bg(transparent_black());
        children.push(body.into_any_element());
        if self.show_selection {
            let picked = self.state.read(cx).date().format("%Y-%m-%d");
            let text = format!("Selected · {}", picked.as_deref().unwrap_or("—"));
            let footer = div()
                .font_family(norel_mono_font(cx))
                .text_size(px(typo.caption_px))
                .text_color(v.caption_fg)
                .when(v.mono, |t| t.font_weight(FontWeight::MEDIUM))
                .child(text);
            children.push(footer.into_any_element());
        }
        let mut style = StyleRefinement::default()
            .flex()
            .flex_col()
            .gap(px(gap_sm))
            .p(px(v.inset_px));
        style.refine(&self.style);
        paint_surface_container(v.surface, fg, false, style, children)
    }
}

/// Eight-language single/range date picker wrapping upstream [`DatePicker`].
#[derive(IntoElement)]
pub struct NorelDatePicker {
    state: Entity<DatePickerState>,
    placeholder: Option<SharedString>,
    cleanable: bool,
    months: usize,
    presets: Option<Vec<DateRangePreset>>,
    size: Option<Size>,
    invalid: bool,
    disabled: bool,
    input_style_override: Option<InputStyle>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelDatePicker {
    /// Creates a date picker bound to an upstream [`DatePickerState`].
    #[must_use]
    pub fn new(state: &Entity<DatePickerState>) -> Self {
        Self {
            state: state.clone(),
            placeholder: None,
            cleanable: false,
            months: 1,
            presets: None,
            size: None,
            invalid: false,
            disabled: false,
            input_style_override: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    builder_setters! {
        /// Placeholder shown while no date is selected.
        placeholder(p: impl Into<SharedString>) => placeholder = Some(p.into());
        /// Shows a clear button while a date is selected.
        cleanable(on: bool) => cleanable = on;
        /// Number of months in the popup calendar (minimum `1`).
        number_of_months(n: usize) => months = n.max(1);
        /// Quick-pick presets listed beside the popup calendar.
        presets(p: Vec<DateRangePreset>) => presets = Some(p);
        /// Sets an explicit [`Size`] instead of tracking the preset density.
        size(s: Size) => size = Some(s);
        /// Displays validation error state using the active preset's `danger` border token.
        invalid(on: bool) => invalid = on;
        /// Disables pointer and keyboard interaction.
        disabled(d: bool) => disabled = d;
        /// Overrides the preset's [`InputStyle`] for the trigger frame.
        input_style(s: InputStyle) => input_style_override = Some(s);
        /// Applies an optional local [`NorelScope`] override.
        scope(s: NorelScope) => scope = Some(s);
    }
}

impl RenderOnce for NorelDatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fh = self.state.read(cx).focus_handle(cx);
        let mut f = resolve_field_frame(
            self.scope,
            (self.size, self.input_style_override),
            &fh,
            self.disabled,
            window,
            cx,
        );
        if self.invalid {
            let danger = rgba_to_hsla(f.preset.style.colors.danger);
            f.visual.border = recolor_border(f.visual.border, danger);
        }
        let inner = DatePicker::new(&self.state)
            .appearance(false)
            .border_0()
            .focus_ring(false)
            .with_size(f.size)
            .cleanable(self.cleanable)
            .number_of_months(self.months)
            .disabled(self.disabled)
            .when_some(self.placeholder, |d, p| d.placeholder(p))
            .when_some(self.presets, |d, p| d.presets(p));
        render_picker_frame(f.visual, f.fg, self.disabled, self.style, inner)
    }
}

/// Eight-language segmented time editor wrapping upstream [`TimeField`].
#[derive(IntoElement)]
pub struct NorelTimeField {
    state: Entity<TimeFieldState>,
    invalid: bool,
    size: Option<Size>,
    disabled: bool,
    input_style_override: Option<InputStyle>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelTimeField {
    /// Creates a time field bound to an upstream [`TimeFieldState`].
    #[must_use]
    pub fn new(state: &Entity<TimeFieldState>) -> Self {
        Self {
            state: state.clone(),
            invalid: false,
            size: None,
            disabled: false,
            input_style_override: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    builder_setters! {
        /// Displays the caller's validation result as a `danger` frame border.
        invalid(on: bool) => invalid = on;
        /// Sets an explicit [`Size`] instead of tracking the preset density.
        size(s: Size) => size = Some(s);
        /// Disables pointer and keyboard interaction.
        disabled(d: bool) => disabled = d;
        /// Overrides the preset's [`InputStyle`] for the field frame.
        input_style(s: InputStyle) => input_style_override = Some(s);
        /// Applies an optional local [`NorelScope`] override.
        scope(s: NorelScope) => scope = Some(s);
    }
}

impl RenderOnce for NorelTimeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fh = self.state.read(cx).focus_handle(cx);
        let mut f = resolve_field_frame(
            self.scope,
            (self.size, self.input_style_override),
            &fh,
            self.disabled,
            window,
            cx,
        );
        if self.invalid {
            let danger = rgba_to_hsla(f.preset.style.colors.danger);
            f.visual.border = recolor_border(f.visual.border, danger);
        }
        let mut inner = TimeField::new(&self.state)
            .with_size(f.size)
            .disabled(self.disabled)
            .invalid(self.invalid);
        inner.style().refine(&time_field_null_style(f.size));
        render_picker_frame(f.visual, f.fg, self.disabled, self.style, inner)
    }
}

macro_rules! impl_sizable {
    ($($ty:ty),*) => {$(
        impl Sizable for $ty {
            fn with_size(self, size: impl Into<Size>) -> Self {
                self.size(size.into())
            }
        }
    )*};
}

impl_styled!(NorelCalendarFrame, NorelDatePicker, NorelTimeField);
impl_sizable!(NorelDatePicker, NorelTimeField);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recolor_border_preserves_geometry_for_every_variant() {
        let red = gpui_kit::red();
        assert_eq!(
            recolor_border(FrameBorder::All1(Hsla::default()), red),
            FrameBorder::All1(red)
        );
        assert_eq!(
            recolor_border(FrameBorder::All2(Hsla::default()), red),
            FrameBorder::All2(red)
        );
        let under = FrameBorder::BottomOnly {
            thickness_px: 2.0,
            pad_bottom_px: 3.0,
            color: Hsla::default(),
        };
        assert_eq!(
            recolor_border(under, red),
            FrameBorder::BottomOnly {
                thickness_px: 2.0,
                pad_bottom_px: 3.0,
                color: red,
            }
        );
    }
}
