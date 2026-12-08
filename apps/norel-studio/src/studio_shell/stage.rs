//! Center stage page dispatcher, `NorelSmoothScroll` canvas, 130ms page-switch fade/settle
//! transition, and lazy page-entity subscriptions for [`super::StudioShell`].

use gpui_kit::component::input::InputEvent;
use gpui_kit::component::select::{SearchableVec, SelectEvent};
use gpui_kit::{
    AnyElement, App, Context, Div, IntoElement, ParentElement as _, SharedString, Styled, Window,
    div, px,
};
use norel_design::{DesignPreset, ShellLayoutKind};
use norel_ui::{NorelSmoothScroll, active_backdrop_status};

use super::StudioShell;
use crate::cli::{ComponentsPage, FoundationsPage, StudioPage};
use crate::pages::components::{
    render_controls_and_inputs, render_layout_primitives, render_lists_and_data,
    render_navigation_and_tabs, render_overlays_and_feedback,
};
use crate::pages::foundations::{
    render_colors_and_elevation, render_motion_and_feedback, render_styles_and_materials,
    render_typography_and_density,
};

const PAGE_TRANSITION_MS: u64 = 130;
const PAGE_TRANSITION_OFFSET_PX: f32 = 6.0;

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Computes `(opacity, device_pixel_snapped_mt_px)` for the 130ms page-switch transition,
/// or `None` once settled. Snapping `mt` to whole device pixels avoids subpixel path-cache churn.
fn page_transition_step(elapsed_ms: f32, scale_factor: f32) -> Option<(f32, f32)> {
    let duration_ms = PAGE_TRANSITION_MS as f32;
    if !elapsed_ms.is_finite() || elapsed_ms >= duration_ms {
        return None;
    }
    let d = ease_out_cubic((elapsed_ms / duration_ms).clamp(0.0, 1.0));
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    let offset_px = (((1.0 - d) * PAGE_TRANSITION_OFFSET_PX) * scale).floor() / scale;
    Some((d, offset_px))
}

impl StudioShell {
    /// Applies the 130ms ease-out-cubic fade/settle directly to `content` without pushing a
    /// per-navigation `ElementId`, keeping descendant `GlobalElementId`s stable across visits.
    fn apply_page_transition<E: Styled + IntoElement + 'static>(
        &mut self,
        content: E,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let Some(started) = self.page_transition_started else {
            return content.into_any_element();
        };
        if cx.reduce_motion() || !window.is_window_active() {
            self.page_transition_started = None;
            return content.into_any_element();
        }
        let elapsed_ms = started.elapsed().as_secs_f32() * 1000.0;
        let Some((opacity, offset_px)) = page_transition_step(elapsed_ms, window.scale_factor())
        else {
            self.page_transition_started = None;
            return content.into_any_element();
        };
        window.request_animation_frame();
        content
            .opacity(opacity)
            .mt(px(offset_px))
            .into_any_element()
    }
    pub(super) fn render_center_stage(
        &mut self,
        preset: &DesignPreset,
        ui_font: &SharedString,
        mono_font: &SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let StudioPage::Patterns(pattern_page) = self.active_page {
            let content = div()
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .child(self.patterns.render_page(pattern_page, window, cx));
            return self.apply_page_transition(content, window, cx);
        }

        let page_pad_x = if window.viewport_size().width < px(1020.0) {
            px(16.0)
        } else {
            px(24.0)
        };
        let (max_measure, page_pad_y) = match preset.style.shell_layout {
            ShellLayoutKind::EditorialCanvas => (px(820.0), px(24.0)),
            ShellLayoutKind::DockedGrid
            | ShellLayoutKind::TonalBlocks
            | ShellLayoutKind::FloatingIsland
            | ShellLayoutKind::HardwareChassis
            | ShellLayoutKind::SwissGrid => (px(940.0), px(20.0)),
        };
        let page_body = self
            .render_non_pattern_page(preset, ui_font, mono_font, window, cx)
            .max_w(max_measure)
            .mx_auto()
            .px(page_pad_x)
            .py(page_pad_y);
        let scroll = NorelSmoothScroll::new(("studio-page-canvas", self.active_page.index()))
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .child(page_body);

        self.apply_page_transition(scroll, window, cx)
    }

    fn render_non_pattern_page(
        &mut self,
        preset: &DesignPreset,
        ui_font: &SharedString,
        mono_font: &SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        match self.active_page {
            StudioPage::Foundations(FoundationsPage::ColorsAndElevation) => {
                render_colors_and_elevation(preset, mono_font)
            }
            StudioPage::Foundations(FoundationsPage::StylesAndMaterials) => {
                let (effective_backdrop, fallback_reason) = active_backdrop_status(cx);
                let on_demo = Self::make_demo_handler(cx);
                render_styles_and_materials(
                    preset,
                    &self.demo,
                    self.inspector.capabilities,
                    effective_backdrop,
                    fallback_reason,
                    mono_font,
                    cx,
                    on_demo,
                )
            }
            StudioPage::Foundations(FoundationsPage::TypographyAndDensity) => {
                render_typography_and_density(preset, ui_font, mono_font)
            }
            StudioPage::Foundations(FoundationsPage::MotionAndFeedback) => {
                let on_demo = Self::make_demo_handler(cx);
                render_motion_and_feedback(preset, &self.demo, mono_font, window, cx, on_demo)
            }
            StudioPage::Components(ComponentsPage::ControlsAndInputs) => {
                let (entities, newly_created) = self.demo.ensure_controls(window, cx);
                if newly_created {
                    let sub =
                        cx.subscribe(&entities.text_input, |_this, _, event: &InputEvent, cx| {
                            if matches!(event, InputEvent::Change) {
                                cx.notify();
                            }
                        });
                    self.subscriptions.push(sub);
                }
                let datetime_color = self.ensure_datetime_color_entities(window, cx);
                let on_demo = Self::make_demo_handler(cx);
                render_controls_and_inputs(
                    preset,
                    &self.demo,
                    &entities,
                    &datetime_color,
                    mono_font,
                    cx,
                    on_demo,
                )
            }
            StudioPage::Components(ComponentsPage::NavigationAndTabs) => {
                let on_demo = Self::make_demo_handler(cx);
                render_navigation_and_tabs(
                    preset,
                    &self.demo,
                    &self.inspector.local_scope_preview,
                    mono_font,
                    on_demo,
                )
            }
            StudioPage::Components(ComponentsPage::ListsAndData) => {
                let (entities, newly_created) = self.demo.ensure_lists(window, cx);
                if newly_created {
                    let input_sub = cx.subscribe(
                        &entities.filter_input,
                        |_this, _, event: &InputEvent, cx| {
                            if matches!(event, InputEvent::Change) {
                                cx.notify();
                            }
                        },
                    );
                    let select_sub = cx.subscribe(
                        &entities.category_select,
                        |_this, _, event: &SelectEvent<SearchableVec<SharedString>>, cx| {
                            if matches!(event, SelectEvent::Confirm(_)) {
                                cx.notify();
                            }
                        },
                    );
                    self.subscriptions.push(input_sub);
                    self.subscriptions.push(select_sub);
                }
                let diff = self.ensure_diff_entity(cx);
                let on_demo = Self::make_demo_handler(cx);
                render_lists_and_data(preset, &self.demo, &entities, &diff, mono_font, on_demo)
            }
            StudioPage::Components(ComponentsPage::OverlaysAndFeedback) => {
                let on_demo = Self::make_demo_handler(cx);
                render_overlays_and_feedback(preset, &self.demo, mono_font, on_demo)
            }
            StudioPage::Components(ComponentsPage::LayoutPrimitives) => {
                let dock = self.ensure_dock_entities(window, cx);
                let on_demo = Self::make_demo_handler(cx);
                render_layout_primitives(preset, &self.demo, &dock, mono_font, on_demo)
            }
            StudioPage::Patterns(_) => div(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_out_cubic_bounds_and_monotonic_deceleration() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert_eq!(ease_out_cubic(-0.5), 0.0);
        assert_eq!(ease_out_cubic(1.5), 1.0);
        assert!(ease_out_cubic(0.5) > 0.85 && ease_out_cubic(0.5) < 1.0);
    }

    #[test]
    fn page_transition_step_snaps_to_device_pixels_and_settles_at_duration() {
        assert_eq!(page_transition_step(PAGE_TRANSITION_MS as f32, 1.5), None);
        assert_eq!(page_transition_step(200.0, 1.0), None);
        assert_eq!(page_transition_step(f32::NAN, 1.5), None);

        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            for elapsed_ms in [0.0_f32, 16.0, 45.0, 90.0, 129.0] {
                let (opacity, offset_px) = page_transition_step(elapsed_ms, scale)
                    .unwrap_or_else(|| panic!("expected active step at {elapsed_ms}ms"));
                assert!((0.0..=1.0).contains(&opacity));
                assert!((0.0..=PAGE_TRANSITION_OFFSET_PX).contains(&offset_px));
                let device_px = offset_px * scale;
                assert!(
                    (device_px - device_px.round()).abs() < 1e-4,
                    "offset {offset_px} at scale {scale} must land on a whole device pixel"
                );
            }
        }
    }
}
