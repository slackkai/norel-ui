//! Center stage page dispatcher, `NorelSmoothScroll` canvas, 130ms page-switch fade/settle
//! transition, and lazy page-entity subscriptions for [`super::StudioShell`].

use std::time::Duration;

use gpui_kit::component::input::InputEvent;
use gpui_kit::component::select::{SearchableVec, SelectEvent};
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, Context, Div, ElementId, IntoElement,
    ParentElement as _, SharedString, Styled as _, Window, div, px,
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

fn wrap_page_transition(content: Div, page_transition_gen: u64, cx: &App) -> AnyElement {
    if page_transition_gen == 0 || cx.reduce_motion() {
        return content.into_any_element();
    }
    let id = ElementId::Name(format!("studio-page-fade-{page_transition_gen}").into());
    let anim =
        Animation::new(Duration::from_millis(PAGE_TRANSITION_MS)).with_easing(ease_out_cubic);
    content
        .with_animation(id, anim, |el, delta| {
            let d = delta.clamp(0.0, 1.0);
            el.opacity(d).mt(px((1.0 - d) * PAGE_TRANSITION_OFFSET_PX))
        })
        .into_any_element()
}

impl StudioShell {
    pub(super) fn render_center_stage(
        &mut self,
        preset: &DesignPreset,
        ui_font: &SharedString,
        mono_font: &SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = if let StudioPage::Patterns(pattern_page) = self.active_page {
            div()
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .child(self.patterns.render_page(pattern_page, window, cx))
        } else {
            let page_body = self.render_non_pattern_page(preset, ui_font, mono_font, window, cx);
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

            div().size_full().min_w(px(0.0)).min_h(px(0.0)).child(
                NorelSmoothScroll::new(("studio-page-canvas", self.active_page.index()))
                    .size_full()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .child(
                        div()
                            .w_full()
                            .min_w(px(0.0))
                            .max_w(max_measure)
                            .mx_auto()
                            .px(page_pad_x)
                            .py(page_pad_y)
                            .child(page_body),
                    ),
            )
        };

        wrap_page_transition(content, self.page_transition_gen, cx)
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
                let on_demo = Self::make_demo_handler(cx);
                render_controls_and_inputs(preset, &self.demo, &entities, mono_font, cx, on_demo)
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
                let on_demo = Self::make_demo_handler(cx);
                render_lists_and_data(preset, &self.demo, &entities, mono_font, on_demo)
            }
            StudioPage::Components(ComponentsPage::OverlaysAndFeedback) => {
                let on_demo = Self::make_demo_handler(cx);
                render_overlays_and_feedback(preset, &self.demo, mono_font, on_demo)
            }
            StudioPage::Components(ComponentsPage::LayoutPrimitives) => {
                let on_demo = Self::make_demo_handler(cx);
                render_layout_primitives(preset, &self.demo, mono_font, on_demo)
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
}
