//! Three-pane Norel Studio shell combining `NorelTitlebar`, morphing `NorelNavRail`,
//! 6-topology `ShellLayoutKind` stage framing, `NorelCommandPalette`, and collapsible `Inspector`.

mod actions;
mod actions_slice3;
mod actions_slice4;
mod actions_slice4b;
mod chrome;
mod chrome_switcher;
mod palette;
mod stage;
mod stage_shells;

pub use actions_slice4::bind_studio_slice4_keys;

use std::rc::Rc;
use std::time::Instant;

use actions_slice4::ToggleCodeContract;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{Icon, IconName, Placement, Sizable as _, v_flex};
use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, Window, px,
};
use norel_design::{DesignPreset, NavStyle, PlatformCapabilities, ShellLayoutKind, SurfaceLevel};
use norel_ui::{
    CloseActivePane, CyclePreset, CycleThemeMode, FocusSearch, NorelDrawerReveal, NorelInputFrame,
    NorelNavItem, NorelNavRail, OpenCommandPalette, ResetPresetDefaults, ToggleInspector,
    ToggleSidebar, active_backdrop_status, active_design_preset, active_surface_bg,
    detect_runtime_capabilities, norel_mono_font, norel_serif_font, norel_ui_font,
};

use crate::cli::{StudioCliArgs, StudioPage};
use crate::inspector::{
    InspectorAction, InspectorRenderProps, InspectorState, RightDrawerTab,
    drawer_width_for_viewport, parse_custom_seed_hex, render_inspector,
    sync_code_contract_for_page,
};
use crate::pages::patterns::LazyPatterns;
use crate::pages::{DemoActionHandler, StudioDemoState};
use crate::theme_ext::{page_icon, rgba_hsla};

/// Top-level 3-pane Norel Studio view mounted inside `NorelRoot::wrap`.
pub struct StudioShell {
    pub(super) focus_handle: FocusHandle,
    pub(super) active_page: StudioPage,
    pub(super) page_transition_started: Option<Instant>,
    pub(super) inspector: InspectorState,
    pub(super) nav_collapsed_override: Option<bool>,
    nav_search: Option<Entity<InputState>>,
    nav_query: String,
    custom_seed_input: Option<Entity<InputState>>,
    syncing_custom_seed_input: bool,
    pub(super) patterns: LazyPatterns,
    pub(super) demo: StudioDemoState,
    pub(super) subscriptions: Vec<Subscription>,
}

impl StudioShell {
    /// Constructs a lightweight [`StudioShell`]; heavy sub-views initialize lazily on demand.
    pub fn new(
        args: StudioCliArgs,
        caps: PlatformCapabilities,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut inspector =
            InspectorState::new(args.inspector_open || args.open_export, args.config, caps);
        if args.open_export {
            inspector.right_tab = RightDrawerTab::CodeAndContract;
        }
        inspector.code.view = args.export_view;
        sync_code_contract_for_page(&mut inspector.code, args.page.meta().slug);

        Self {
            focus_handle: cx.focus_handle(),
            active_page: args.page,
            page_transition_started: None,
            inspector,
            nav_collapsed_override: None,
            nav_search: None,
            nav_query: String::new(),
            custom_seed_input: None,
            syncing_custom_seed_input: false,
            patterns: LazyPatterns::with_visual(args.visual_state),
            demo: StudioDemoState::new(),
            subscriptions: Vec::new(),
        }
    }

    /// Reconciles live window backdrop polarity, focuses global key context, and triggers
    /// deterministic startup overlays (`--open-dialog` / `--open-sheet` / `--open-palette`).
    pub fn on_window_opened(
        &mut self,
        open_dialog: bool,
        open_sheet: bool,
        open_palette: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.inspector.capabilities = detect_runtime_capabilities(cx);
        self.apply_config(window, cx);
        let appearance_sub = cx.observe_window_appearance(window, |this, window, cx| {
            this.inspector.capabilities = detect_runtime_capabilities(cx);
            this.apply_config(window, cx);
        });
        self.subscriptions.push(appearance_sub);
        if window.focused(cx).is_none() {
            self.focus_handle.focus(window, cx);
        }

        if open_dialog {
            self.trigger_dialog(window, cx);
        }
        if open_sheet {
            self.trigger_sheet(Placement::Right, window, cx);
        }
        if open_palette {
            self.open_command_palette(window, cx);
        }
    }

    pub(super) fn ensure_nav_search(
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

    fn ensure_custom_seed_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(existing) = &self.custom_seed_input {
            return existing.clone();
        }
        let initial_hex = self.inspector.config.seed.color().to_hex_rgb();
        let created = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("#RRGGBB")
                .default_value(initial_hex)
        });
        let sub = cx.subscribe_in(
            &created,
            window,
            |this, state, event: &InputEvent, window, cx| {
                if !matches!(event, InputEvent::Change) || this.syncing_custom_seed_input {
                    return;
                }
                let raw = state.read(cx).value();
                match parse_custom_seed_hex(raw.as_ref()) {
                    Ok(rgb) => {
                        this.inspector.custom_seed_error = None;
                        if this.inspector.config.seed.color() != rgb {
                            this.handle_inspector_action(
                                InspectorAction::ApplyCustomSeedHex(rgb),
                                window,
                                cx,
                            );
                        } else {
                            cx.notify();
                        }
                    }
                    Err(msg) => {
                        this.inspector.custom_seed_error = Some(msg.into());
                        cx.notify();
                    }
                }
            },
        );
        self.subscriptions.push(sub);
        self.custom_seed_input = Some(created.clone());
        created
    }

    pub(super) fn sync_custom_seed_input_from_config(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(input) = self.custom_seed_input.clone() else {
            return;
        };
        let target_hex = self.inspector.config.seed.color().to_hex_rgb();
        if input
            .read(cx)
            .value()
            .as_ref()
            .eq_ignore_ascii_case(&target_hex)
        {
            return;
        }
        self.syncing_custom_seed_input = true;
        input.update(cx, |state, cx| {
            state.set_value(target_hex, window, cx);
        });
        self.syncing_custom_seed_input = false;
    }

    pub(super) fn effective_nav_collapsed(&self, preset: &DesignPreset, window: &Window) -> bool {
        if !preset.interaction.nav_style.supports_collapse() {
            return false;
        }
        if let Some(manual) = self.nav_collapsed_override {
            return manual;
        }
        let viewport_w = window.viewport_size().width;
        if viewport_w < px(preset.style.spacing.sidebar_collapse_breakpoint) {
            return true;
        }
        // When hosting multi-pane Patterns (each with its own inner sidebar or inspector),
        // collapse Studio's outer expanded sidebar below 1400px so two sidebars never stack.
        matches!(self.active_page, StudioPage::Patterns(_))
            && self.inspector.open
            && viewport_w < px(1400.0)
    }

    fn render_nav_rail(
        &mut self,
        preset: &DesignPreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> NorelNavRail {
        let is_tonal_rail = matches!(preset.interaction.nav_style, NavStyle::TonalNavRail);
        let nav_collapsed = self.effective_nav_collapsed(preset, window);
        let show_search = preset.interaction.nav_style.supports_collapse() && !nav_collapsed;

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
                        this.navigate_to_page(page, cx);
                    });
                }
            });

        if show_search {
            let nav_search = self.ensure_nav_search(window, cx);
            let muted = rgba_hsla(preset.style.colors.on_surface_muted);
            rail = rail.header(
                NorelInputFrame::new(&nav_search)
                    .xsmall()
                    .prefix(Icon::new(IconName::Search).xsmall().text_color(muted))
                    .cleanable(true),
            );
        }

        rail
    }

    pub(super) fn make_demo_handler(cx: &Context<Self>) -> DemoActionHandler {
        let weak = cx.weak_entity();
        Rc::new(move |action, window, cx| {
            let _ = weak.update(cx, |this, cx| {
                this.handle_demo_action(action, window, cx);
            });
        })
    }

    fn render_inspector_pane(
        &mut self,
        preset: &DesignPreset,
        mono_font: &SharedString,
        serif_font: &SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> NorelDrawerReveal {
        let viewport_w = window.viewport_size().width;
        let inspector_w = drawer_width_for_viewport(self.inspector.right_tab, viewport_w);
        let leading_gap = stage_shells::inspector_leading_gap(preset, viewport_w);
        let reveal =
            NorelDrawerReveal::new("studio-inspector-reveal", self.inspector.open, inspector_w)
                .leading_gap(leading_gap)
                .fade(true);

        let seed_input = if self.inspector.open {
            Some(self.ensure_custom_seed_input(window, cx))
        } else {
            self.custom_seed_input.clone()
        };
        let Some(seed_input) = seed_input else {
            return reveal;
        };

        if self.inspector.open {
            self.ensure_code_contract_cache(preset);
        }

        let mono_font = mono_font.clone();
        let serif_font = serif_font.clone();
        let page_meta = self.active_page.meta();
        let weak_shell = cx.weak_entity();
        let weak_act = cx.weak_entity();
        let on_inspector = Rc::new(
            move |action: InspectorAction, window: &mut Window, cx: &mut App| {
                let _ = weak_act.update(cx, |this, cx| {
                    this.handle_inspector_action(action, window, cx);
                });
            },
        );
        reveal.child_with_cx(move |_window, cx| {
            let Some(shell) = weak_shell.upgrade() else {
                return norel_ui::gpui_kit::div().into_any_element();
            };
            let state = shell.read(cx).inspector.clone();
            let preset = norel_ui::active_design_preset(cx);
            let (effective_backdrop, fallback_reason) = active_backdrop_status(cx);
            let effective_reduced_motion = cx.reduce_motion();
            render_inspector(
                InspectorRenderProps {
                    state: &state,
                    preset: &preset,
                    custom_seed_input: &seed_input,
                    effective_backdrop,
                    fallback_reason,
                    mono_font: &mono_font,
                    serif_font: &serif_font,
                    width: inspector_w,
                    effective_reduced_motion,
                    page_slug: page_meta.slug,
                    page_label: page_meta.label,
                },
                on_inspector,
            )
            .into_any_element()
        })
    }
}

impl Render for StudioShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let ui_font = norel_ui_font(cx);
        let mono_font = norel_mono_font(cx);
        let serif_font = norel_serif_font(cx);
        let colors = &preset.style.colors;
        let root_level = match preset.style.shell_layout {
            ShellLayoutKind::TonalBlocks => SurfaceLevel::Low,
            ShellLayoutKind::HardwareChassis => SurfaceLevel::Lowest,
            ShellLayoutKind::DockedGrid
            | ShellLayoutKind::EditorialCanvas
            | ShellLayoutKind::FloatingIsland
            | ShellLayoutKind::SwissGrid => SurfaceLevel::Canvas,
        };
        let root_bg = rgba_hsla(active_surface_bg(root_level, cx));
        let viewport_w = window.viewport_size().width;
        let is_pattern = matches!(self.active_page, StudioPage::Patterns(_));

        let titlebar = self.render_titlebar(&preset, window, cx);
        let nav_rail = self.render_nav_rail(&preset, window, cx);
        let stage = self.render_center_stage(&preset, &ui_font, &mono_font, window, cx);
        let inspector_drawer =
            self.render_inspector_pane(&preset, &mono_font, &serif_font, window, cx);
        let shell_body = stage_shells::render_shell_body(
            &preset,
            viewport_w,
            is_pattern,
            nav_rail,
            stage,
            inspector_drawer,
            cx,
        );

        v_flex()
            .key_context("NorelStudio")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &OpenCommandPalette, window, cx| {
                this.open_command_palette(window, cx);
            }))
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| {
                this.focus_nav_search(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseActivePane, _window, cx| {
                if this.inspector.open {
                    this.inspector.open = false;
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &CyclePreset, window, cx| {
                this.cycle_preset(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CycleThemeMode, window, cx| {
                this.cycle_theme_mode(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleInspector, _window, cx| {
                this.toggle_inspector(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleCodeContract, _window, cx| {
                this.toggle_code_contract(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, window, cx| {
                this.toggle_sidebar(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ResetPresetDefaults, window, cx| {
                this.reset_preset_defaults(window, cx);
            }))
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .bg(root_bg)
            .text_color(rgba_hsla(colors.on_surface))
            .font_family(ui_font)
            .overflow_hidden()
            .child(titlebar)
            .child(shell_body)
    }
}
