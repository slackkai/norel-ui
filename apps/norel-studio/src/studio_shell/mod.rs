//! Three-pane Norel Studio shell combining `NorelTitlebar`, morphing `NorelNavRail`,
//! live 3-tier center stage, and collapsible right-hand `Inspector`.

mod actions;
mod chrome;

use std::rc::Rc;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, IconName, Placement, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, Window, div, px,
};
use norel_design::{DesignPreset, NavStyle, PlatformCapabilities};
use norel_ui::{NorelNavItem, NorelNavRail, active_design_preset, norel_mono_font, norel_ui_font};

use crate::cli::{ComponentsPage, FoundationsPage, StudioCliArgs, StudioPage};
use crate::inspector::{InspectorAction, InspectorState, render_inspector};
use crate::pages::components::{
    render_controls_and_inputs, render_navigation_and_tabs, render_overlays_and_feedback,
};
use crate::pages::foundations::{
    render_colors_and_elevation, render_motion_and_feedback, render_typography_and_density,
};
use crate::pages::patterns::LazyPatterns;
use crate::pages::{DemoActionHandler, StudioDemoState};
use crate::theme_ext::{page_icon, rgba_hsla};

/// Top-level 3-pane Norel Studio view mounted inside `NorelRoot::wrap`.
pub struct StudioShell {
    pub(super) active_page: StudioPage,
    pub(super) inspector: InspectorState,
    pub(super) nav_collapsed_override: Option<bool>,
    nav_search: Option<Entity<InputState>>,
    nav_query: String,
    pub(super) patterns: LazyPatterns,
    pub(super) demo: StudioDemoState,
    subscriptions: Vec<Subscription>,
}

impl StudioShell {
    /// Constructs a lightweight [`StudioShell`]; heavy sub-views initialize lazily on demand.
    pub fn new(
        args: StudioCliArgs,
        caps: PlatformCapabilities,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Self {
        let inspector = InspectorState::new(args.inspector_open, args.config, caps);

        Self {
            active_page: args.page,
            inspector,
            nav_collapsed_override: None,
            nav_search: None,
            nav_query: String::new(),
            patterns: LazyPatterns::default(),
            demo: StudioDemoState::new(),
            subscriptions: Vec::new(),
        }
    }

    fn ensure_nav_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(existing) = &self.nav_search {
            return existing.clone();
        }
        let created = cx.new(|cx| InputState::new(window, cx).placeholder("Filter navigation..."));
        let sub = cx.subscribe(&created, |this, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.nav_query = state.read(cx).value().to_string();
                cx.notify();
            }
        });
        self.subscriptions.push(sub);
        self.nav_search = Some(created.clone());
        created
    }

    pub(super) fn effective_nav_collapsed(&self, preset: &DesignPreset, window: &Window) -> bool {
        if let Some(manual) = self.nav_collapsed_override {
            return manual;
        }
        let viewport_w = window.viewport_size().width;
        if viewport_w < px(preset.style.spacing.sidebar_collapse_breakpoint) {
            return true;
        }
        // When hosting multi-pane Patterns (each with its own inner sidebar or inspector),
        // collapse Studio's outer expanded sidebar below 1400px so two sidebars never stack.
        matches!(preset.interaction.nav_style, NavStyle::ExpandedSidebar)
            && matches!(self.active_page, StudioPage::Patterns(_))
            && self.inspector.open
            && viewport_w < px(1400.0)
    }

    /// Triggers startup `--open-dialog` / `--open-sheet` CLI hooks once `NorelRoot` is mounted.
    pub fn trigger_startup_overlays(
        &mut self,
        open_dialog: bool,
        open_sheet: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if open_dialog {
            self.trigger_dialog(window, cx);
        }
        if open_sheet {
            self.trigger_sheet(Placement::Right, window, cx);
        }
    }

    fn render_nav_rail(
        &mut self,
        preset: &DesignPreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> NorelNavRail {
        let is_tonal_rail = matches!(preset.interaction.nav_style, NavStyle::TonalNavRail);
        let nav_collapsed = self.effective_nav_collapsed(preset, window);
        let show_search = !is_tonal_rail && !nav_collapsed;

        let mut items: Vec<NorelNavItem> = StudioPage::ALL
            .iter()
            .filter(|meta| !show_search || meta.page.matches_query(&self.nav_query))
            .map(|meta| {
                let label = if is_tonal_rail {
                    meta.short_label
                } else {
                    meta.label
                };
                NorelNavItem::new(meta.slug, label, page_icon(meta.page)).section(meta.section)
            })
            .collect();

        if items.is_empty() {
            let meta = self.active_page.meta();
            items.push(
                NorelNavItem::new(meta.slug, meta.label, page_icon(meta.page))
                    .section(meta.section),
            );
        }

        let weak = cx.weak_entity();
        let mut rail = NorelNavRail::new("studio-nav-rail", items, self.active_page.meta().slug)
            .collapsed(nav_collapsed)
            .on_select(move |id: &SharedString, _window, cx| {
                if let Some(page) = StudioPage::parse_slug(id.as_ref()) {
                    let _ = weak.update(cx, |this, cx| {
                        this.active_page = page;
                        cx.notify();
                    });
                }
            });

        if show_search {
            let nav_search = self.ensure_nav_search(window, cx);
            let muted = rgba_hsla(preset.style.colors.on_surface_muted);
            rail = rail.header(
                Input::new(&nav_search)
                    .xsmall()
                    .prefix(Icon::new(IconName::Search).xsmall().text_color(muted))
                    .cleanable(true),
            );
        }

        rail
    }

    fn make_demo_handler(cx: &Context<Self>) -> DemoActionHandler {
        let weak = cx.weak_entity();
        Rc::new(move |action, window, cx| {
            let _ = weak.update(cx, |this, cx| {
                this.handle_demo_action(action, window, cx);
            });
        })
    }

    fn render_center_stage(
        &mut self,
        preset: &DesignPreset,
        ui_font: &SharedString,
        mono_font: &SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let StudioPage::Patterns(pattern_page) = self.active_page {
            return self
                .patterns
                .render_page(pattern_page, window, cx)
                .into_any_element();
        }

        let page_body = match self.active_page {
            StudioPage::Foundations(FoundationsPage::ColorsAndElevation) => {
                render_colors_and_elevation(preset, mono_font)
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
            StudioPage::Components(ComponentsPage::OverlaysAndFeedback) => {
                let on_demo = Self::make_demo_handler(cx);
                render_overlays_and_feedback(preset, &self.demo, mono_font, on_demo)
            }
            StudioPage::Patterns(_) => div(),
        };

        let page_pad_x = if window.viewport_size().width < px(1020.0) {
            px(16.0)
        } else {
            px(24.0)
        };

        div()
            .id(("studio-page-canvas", self.active_page.index()))
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .overflow_y_scrollbar()
            .child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .max_w(px(940.0))
                    .mx_auto()
                    .px(page_pad_x)
                    .py(px(20.0))
                    .child(page_body),
            )
            .into_any_element()
    }
}

impl Render for StudioShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let ui_font = norel_ui_font(cx);
        let mono_font = norel_mono_font(cx);
        let colors = &preset.style.colors;
        let viewport_w = window.viewport_size().width;
        let inspector_w = if viewport_w < px(1060.0) {
            px(268.0)
        } else {
            px(276.0)
        };

        let titlebar = self.render_titlebar(&preset, window, cx);
        let nav_rail = self.render_nav_rail(&preset, window, cx);
        let stage = self.render_center_stage(&preset, &ui_font, &mono_font, window, cx);

        let inspector_el = self.inspector.open.then(|| {
            let weak = cx.weak_entity();
            let on_inspector = Rc::new(
                move |action: InspectorAction, window: &mut Window, cx: &mut App| {
                    let _ = weak.update(cx, |this, cx| {
                        this.handle_inspector_action(action, window, cx);
                    });
                },
            );
            render_inspector(
                &self.inspector,
                &preset,
                &mono_font,
                inspector_w,
                cx.reduce_motion(),
                on_inspector,
            )
        });

        v_flex()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .bg(rgba_hsla(colors.surfaces.surface))
            .text_color(rgba_hsla(colors.on_surface))
            .font_family(ui_font)
            .overflow_hidden()
            .child(titlebar)
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .w_full()
                    .overflow_hidden()
                    .child(nav_rail)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .h_full()
                            .overflow_hidden()
                            .child(stage),
                    )
                    .children(inspector_el),
            )
    }
}
