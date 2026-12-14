//! Zero-boilerplate desktop launcher ([`NorelApp`]) handling host capabilities, assets,
//! 6-channel theme projection, standard keybindings, frameless chrome, [`NorelRoot`], and live
//! runtime backdrop polarity reconciliation.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::{
    App, AppContext as _, Application, Context, Pixels, Platform, Render, SharedString, Size,
    Window, WindowOptions, px, size,
};
use norel_design::keymap::CommandRegistry;
use norel_design::pal::{BackdropCapability, PlatformCapabilities};
use norel_design::preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
use norel_design::spec::{Density, ThemeMode};

use crate::backdrop::detect_host_capabilities;
use crate::desktop::{
    SystemThemePolicy, WindowStateStore, apply_system_appearance, track_window_state,
    watch_system_theme,
};
use crate::keymap_bridge::bind_standard_norel_keys;
use crate::root::NorelRoot;
use crate::theme_bridge::{apply_design_preset, init_norel_ui};
use crate::titlebar::frameless_window_options;

type AppSetupHook = Box<dyn FnOnce(&mut App) + 'static>;
type WindowOpenedHook = Box<dyn FnOnce(&mut Window, &mut App) + 'static>;

/// Default initial desktop window width and height in logical pixels.
pub const DEFAULT_WINDOW_WIDTH_PX: f32 = 1180.0;
pub const DEFAULT_WINDOW_HEIGHT_PX: f32 = 760.0;
/// Default minimum desktop window width and height in logical pixels.
pub const DEFAULT_MIN_WINDOW_WIDTH_PX: f32 = 720.0;
pub const DEFAULT_MIN_WINDOW_HEIGHT_PX: f32 = 520.0;

macro_rules! config_setters {
    ($($(#[$m:meta])* $fn_name:ident($arg:ident: $ty:ty) => $body:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $fn_name(mut self, $arg: $ty) -> Self { $body(&mut self, $arg); self })*
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum WindowPersistence {
    Disabled,
    AppId(String),
    Path(PathBuf),
}

/// Zero-boilerplate Norel desktop application launcher.
pub struct NorelApp {
    title: SharedString,
    config: DesignConfig,
    custom_preset: Option<DesignPreset>,
    window_size: Size<Pixels>,
    min_size: Option<Size<Pixels>>,
    command_registry: Option<CommandRegistry>,
    quit_when_last_window_closed: bool,
    window_persistence: WindowPersistence,
    system_theme_policy: SystemThemePolicy,
    on_setup: Option<AppSetupHook>,
    on_window_opened: Option<WindowOpenedHook>,
}

impl NorelApp {
    /// Creates a new desktop launcher with `title` and Norel default configuration.
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            config: DesignConfig::default(),
            custom_preset: None,
            window_size: size(px(DEFAULT_WINDOW_WIDTH_PX), px(DEFAULT_WINDOW_HEIGHT_PX)),
            min_size: None,
            command_registry: None,
            quit_when_last_window_closed: true,
            window_persistence: WindowPersistence::Disabled,
            system_theme_policy: SystemThemePolicy::Manual,
            on_setup: None,
            on_window_opened: None,
        }
    }

    config_setters! {
        /// Selects a built-in [`PresetId`] using its canonical defaults (clears `custom_preset`).
        preset(id: PresetId) => |s: &mut Self, id| { s.config = DesignConfig::for_preset(id); s.custom_preset = None; };
        /// Applies a pre-built custom [`DesignPreset`] (e.g. from `DesignPresetBuilder`).
        custom_preset(p: DesignPreset) => |s: &mut Self, p: DesignPreset| { s.config = p.config.clone(); s.custom_preset = Some(p); };
        /// Replaces the entire initial [`DesignConfig`] (clears `custom_preset`).
        config(cfg: DesignConfig) => |s: &mut Self, cfg| { s.config = cfg; s.custom_preset = None; };
        /// Sets the initial appearance [`ThemeMode`] (`Light`, `Dark`, or `Oled`).
        theme_mode(mode: ThemeMode) => |s: &mut Self, mode| s.config.mode = mode;
        /// Sets the initial HCT [`SeedColor`].
        seed(seed: SeedColor) => |s: &mut Self, seed| s.config.seed = seed;
        /// Sets the initial layout [`Density`].
        density(density: Density) => |s: &mut Self, density| s.config.density = Some(density);
        /// Sets the requested window [`BackdropCapability`].
        backdrop(backdrop: BackdropCapability) => |s: &mut Self, b| s.config.requested_backdrop = b;
        /// Supplies a custom [`CommandRegistry`] used to bind Norel actions at startup.
        keymap(registry: CommandRegistry) => |s: &mut Self, r| s.command_registry = Some(r);
        /// Controls whether closing the last open window quits the app (default `true`).
        quit_when_last_window_closed(quit: bool) => |s: &mut Self, q| s.quit_when_last_window_closed = q;
        /// Controls live OS light/dark appearance following (default [`SystemThemePolicy::Manual`]).
        follow_system_theme(policy: SystemThemePolicy) => |s: &mut Self, p| s.system_theme_policy = p;
    }

    /// Persists and restores window placement/geometry under the platform config directory for
    /// `app_id` (`%APPDATA%\<app_id>\config\window-state.json` on Windows).
    #[must_use]
    pub fn persist_window_state(mut self, app_id: impl Into<String>) -> Self {
        self.window_persistence = WindowPersistence::AppId(app_id.into());
        self
    }

    /// Persists and restores window placement/geometry at an explicit JSON file `path`.
    #[must_use]
    pub fn persist_window_state_at(mut self, path: impl Into<PathBuf>) -> Self {
        self.window_persistence = WindowPersistence::Path(path.into());
        self
    }

    /// Sets the initial window dimensions in logical pixels.
    #[must_use]
    pub fn window_size(mut self, width: Pixels, height: Pixels) -> Self {
        self.window_size = size(width.max(px(1.0)), height.max(px(1.0)));
        self
    }

    /// Sets the minimum resizable window dimensions in logical pixels.
    #[must_use]
    pub fn min_size(mut self, width: Pixels, height: Pixels) -> Self {
        self.min_size = Some(size(width.max(px(1.0)), height.max(px(1.0))));
        self
    }

    /// Registers a one-shot app-level setup hook invoked right after `init_norel_ui` and before
    /// the primary window opens (ideal for binding custom app shortcuts, loading globals, or
    /// setting UI locale).
    #[must_use]
    pub fn on_setup(mut self, hook: impl FnOnce(&mut App) + 'static) -> Self {
        self.on_setup = Some(Box::new(hook));
        self
    }

    /// Registers a one-shot hook invoked once the primary window has opened (ideal for attaching
    /// window close guards or startup focus/tasks).
    #[must_use]
    pub fn on_window_opened(mut self, hook: impl FnOnce(&mut Window, &mut App) + 'static) -> Self {
        self.on_window_opened = Some(Box::new(hook));
        self
    }

    fn effective_min_size(&self) -> Size<Pixels> {
        let def = size(
            px(DEFAULT_MIN_WINDOW_WIDTH_PX).min(self.window_size.width),
            px(DEFAULT_MIN_WINDOW_HEIGHT_PX).min(self.window_size.height),
        );
        self.min_size.unwrap_or(def)
    }

    fn resolve_window_store(&self) -> Option<WindowStateStore> {
        match &self.window_persistence {
            WindowPersistence::Disabled => None,
            WindowPersistence::AppId(app_id) => WindowStateStore::for_app(app_id).ok(),
            WindowPersistence::Path(path) => Some(WindowStateStore::at_path(path.clone())),
        }
    }

    fn resolve_initial_preset(&self, caps: PlatformCapabilities) -> DesignPreset {
        self.custom_preset
            .clone()
            .unwrap_or_else(|| DesignPreset::resolve(self.config.clone(), caps))
    }

    /// Boots GPUI on desktop/web, initializes `norel-ui`, opens a frameless window wrapped in
    /// [`NorelRoot::wrap`], reconciles live backdrop polarity via `window.defer`, and activates
    /// the application.
    ///
    /// On mobile targets (`android` / `ios`), supply the host platform backend via
    /// [`Self::run_with_platform`].
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    pub fn run<V, F>(self, build_root: F)
    where
        V: Render + 'static,
        F: FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    {
        self.run_app(gpui_kit::application(), build_root);
    }

    /// Boots GPUI with an explicit [`Platform`] backend (required on mobile targets such as
    /// Android and iOS, and available on desktop for custom platform hosts).
    pub fn run_with_platform<V, F>(self, platform: Rc<dyn Platform>, build_root: F)
    where
        V: Render + 'static,
        F: FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    {
        self.run_app(Application::with_platform(platform), build_root);
    }

    fn run_app<V, F>(self, app: Application, build_root: F)
    where
        V: Render + 'static,
        F: FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    {
        let caps = detect_host_capabilities();
        let initial_preset = self.resolve_initial_preset(caps);
        let min_size = self.effective_min_size();
        let window_store = self.resolve_window_store();
        let theme_policy = self.system_theme_policy;
        let (cfg, custom, title, win_size, on_setup, on_window_opened) = (
            self.config,
            self.custom_preset,
            self.title,
            self.window_size,
            self.on_setup,
            self.on_window_opened,
        );
        let reg = self
            .command_registry
            .unwrap_or_else(CommandRegistry::with_standard_commands);
        let quit_on_close = self.quit_when_last_window_closed;

        app.with_assets(gpui_kit::assets::Assets).run(move |cx| {
            init_norel_ui(cx, cfg, caps);
            if let Some(preset) = custom {
                apply_design_preset(preset, None, cx);
            }
            bind_standard_norel_keys(&reg, cx);
            if let Some(setup) = on_setup {
                setup(cx);
            }
            if quit_on_close {
                cx.on_window_closed(|cx, _| {
                    if cx.windows().is_empty() {
                        cx.quit();
                    }
                })
                .detach();
            }

            let opts = build_window_options(
                title,
                &initial_preset,
                win_size,
                min_size,
                window_store.as_ref(),
                cx,
            );
            let open_task = cx.open_window(opts, move |window, cx| {
                let view = cx.new(|cx| build_root(window, cx));
                NorelRoot::wrap(view, window, cx)
            });
            cx.spawn(async move |cx| match open_task.await {
                Ok(handle) => {
                    cx.update(|cx| {
                        let _ = handle.update(cx, |_, window, cx| {
                            attach_desktop_lifecycle(window_store, theme_policy, window, cx);
                            if let Some(opened) = on_window_opened {
                                opened(window, cx);
                            }
                        });
                        cx.activate(true);
                    });
                }
                Err(err) => {
                    eprintln!("norel-ui: failed to open desktop window: {err}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
    }
}

fn build_window_options(
    title: SharedString,
    initial_preset: &DesignPreset,
    win_size: Size<Pixels>,
    min_size: Size<Pixels>,
    window_store: Option<&WindowStateStore>,
    cx: &App,
) -> WindowOptions {
    let mut opts = frameless_window_options(title, initial_preset, win_size, cx);
    opts.window_min_size = Some(min_size);
    if let Some(store) = window_store
        && let Ok(Some(snapshot)) = store.load()
    {
        let (bounds, display_id) = snapshot.resolve_window_bounds_and_display(min_size, cx);
        opts.window_bounds = Some(bounds);
        opts.display_id = display_id;
    }
    opts
}

fn attach_desktop_lifecycle(
    window_store: Option<WindowStateStore>,
    theme_policy: SystemThemePolicy,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(store) = window_store {
        track_window_state(store, window, cx).detach();
    }
    watch_system_theme(window, theme_policy).detach();
    window.defer(cx, move |window, cx| {
        let _ = apply_system_appearance(theme_policy, window, cx);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::keymap::{CommandDescriptor, KeyChord};

    #[test]
    fn norel_app_defaults_and_builders_preserve_configuration() {
        let def = NorelApp::new("Hello Norel");
        let def_w = size(px(DEFAULT_WINDOW_WIDTH_PX), px(DEFAULT_WINDOW_HEIGHT_PX));
        let def_m = size(
            px(DEFAULT_MIN_WINDOW_WIDTH_PX),
            px(DEFAULT_MIN_WINDOW_HEIGHT_PX),
        );
        assert!(def.title.as_ref() == "Hello Norel" && def.window_size == def_w);
        assert!(def.effective_min_size() == def_m && def.quit_when_last_window_closed);
        let sm = NorelApp::new("S").window_size(px(500.0), px(360.0));
        assert_eq!(sm.effective_min_size(), size(px(500.0), px(360.0)));

        let mut reg = CommandRegistry::with_standard_commands();
        reg.register(
            CommandDescriptor::new("app.export", "Export", "File")
                .with_shortcut(KeyChord::primary('e')),
        );
        let cfg = NorelApp::new("Custom")
            .preset(PresetId::Paper)
            .theme_mode(ThemeMode::Dark)
            .seed(SeedColor::Signal)
            .density(Density::Compact)
            .backdrop(BackdropCapability::Opaque)
            .window_size(px(1280.0), px(820.0))
            .min_size(px(640.0), px(480.0))
            .keymap(reg)
            .quit_when_last_window_closed(false)
            .persist_window_state("NorelTestApp")
            .follow_system_theme(SystemThemePolicy::FollowSystem);
        assert!(cfg.config.preset == PresetId::Paper && cfg.config.mode == ThemeMode::Dark);
        assert!(
            cfg.config.seed == SeedColor::Signal && cfg.config.density == Some(Density::Compact)
        );
        assert!(
            cfg.effective_min_size() == size(px(640.0), px(480.0))
                && !cfg.quit_when_last_window_closed
        );
        assert_eq!(cfg.system_theme_policy, SystemThemePolicy::FollowSystem);
        assert_eq!(
            cfg.window_persistence,
            WindowPersistence::AppId("NorelTestApp".into())
        );
        let explicit = NorelApp::new("Path").persist_window_state_at("custom-window.json");
        assert_eq!(
            explicit.resolve_window_store(),
            Some(WindowStateStore::at_path("custom-window.json"))
        );
        assert!(cfg.command_registry.as_ref().is_some_and(|r| r.len() >= 9));

        let custom = DesignPreset::custom("Studio Amber")
            .custom_seed_hex("#C67A1E")
            .build();
        let resolved = NorelApp::new("Brand")
            .custom_preset(custom)
            .resolve_initial_preset(PlatformCapabilities::detect_baseline());
        assert!(resolved.display_name() == "Studio Amber" && resolved.is_custom());
    }
}
