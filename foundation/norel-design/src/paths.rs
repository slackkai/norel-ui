//! Platform-independent application directory resolution traits and implementations.

use std::env;
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::pal::PlatformKind;

/// Errors returned when resolving platform application directories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PalError {
    /// A required environment variable was missing or empty.
    MissingEnvVar(&'static str),
    /// The provided application name was empty or contained invalid path segments.
    InvalidAppName,
}

impl fmt::Display for PalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingEnvVar(var) => write!(f, "required environment variable `{var}` is unset"),
            Self::InvalidAppName => {
                write!(f, "application name must be a single non-empty segment")
            }
        }
    }
}

impl std::error::Error for PalError {}

/// Abstraction over platform-specific configuration, cache, and data directories.
pub trait AppPaths: Send + Sync {
    /// Returns the per-user configuration directory for `app_name`.
    fn config_dir(&self, app_name: &str) -> Result<PathBuf, PalError>;

    /// Returns the per-user cache directory for `app_name`.
    fn cache_dir(&self, app_name: &str) -> Result<PathBuf, PalError>;

    /// Returns the per-user persistent data directory for `app_name`.
    fn data_dir(&self, app_name: &str) -> Result<PathBuf, PalError>;
}

fn validate_app_name(app_name: &str) -> Result<&str, PalError> {
    let trimmed = app_name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return Err(PalError::InvalidAppName);
    }
    Ok(trimmed)
}

fn non_empty_env(env_fn: &impl Fn(&str) -> Option<OsString>, key: &'static str) -> Option<PathBuf> {
    let value = env_fn(key)?;
    if value.is_empty() {
        return None;
    }
    Some(PathBuf::from(value))
}

/// Pure-Rust, environment-based [`AppPaths`] resolver supporting Windows, macOS,
/// Linux (XDG Base Directory Specification), and Android.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandardAppPaths {
    platform: PlatformKind,
}

impl StandardAppPaths {
    /// Creates a resolver targeting the current compile-time platform.
    #[must_use]
    pub const fn current() -> Self {
        Self {
            platform: PlatformKind::current(),
        }
    }

    /// Creates a resolver targeting an explicit [`PlatformKind`].
    #[must_use]
    pub const fn for_platform(platform: PlatformKind) -> Self {
        Self { platform }
    }

    /// Resolves the config directory using an injected environment lookup function.
    pub fn config_dir_with(
        &self,
        app_name: &str,
        env_fn: impl Fn(&str) -> Option<OsString>,
    ) -> Result<PathBuf, PalError> {
        let app = validate_app_name(app_name)?;
        match self.platform {
            PlatformKind::Windows => {
                let base =
                    non_empty_env(&env_fn, "APPDATA").ok_or(PalError::MissingEnvVar("APPDATA"))?;
                Ok(base.join(app).join("config"))
            }
            PlatformKind::MacOs => {
                let home = non_empty_env(&env_fn, "HOME").ok_or(PalError::MissingEnvVar("HOME"))?;
                Ok(home
                    .join("Library")
                    .join("Application Support")
                    .join(app)
                    .join("config"))
            }
            PlatformKind::Linux => {
                if let Some(xdg) = non_empty_env(&env_fn, "XDG_CONFIG_HOME") {
                    return Ok(xdg.join(app));
                }
                let home = non_empty_env(&env_fn, "HOME").ok_or(PalError::MissingEnvVar("HOME"))?;
                Ok(home.join(".config").join(app))
            }
            PlatformKind::Android => {
                let base = non_empty_env(&env_fn, "ANDROID_APP_DATA")
                    .or_else(|| non_empty_env(&env_fn, "HOME"))
                    .ok_or(PalError::MissingEnvVar("ANDROID_APP_DATA"))?;
                Ok(base.join(app).join("config"))
            }
        }
    }

    /// Resolves the cache directory using an injected environment lookup function.
    pub fn cache_dir_with(
        &self,
        app_name: &str,
        env_fn: impl Fn(&str) -> Option<OsString>,
    ) -> Result<PathBuf, PalError> {
        let app = validate_app_name(app_name)?;
        match self.platform {
            PlatformKind::Windows => {
                let base = non_empty_env(&env_fn, "LOCALAPPDATA")
                    .or_else(|| non_empty_env(&env_fn, "APPDATA"))
                    .ok_or(PalError::MissingEnvVar("LOCALAPPDATA"))?;
                Ok(base.join(app).join("cache"))
            }
            PlatformKind::MacOs => {
                let home = non_empty_env(&env_fn, "HOME").ok_or(PalError::MissingEnvVar("HOME"))?;
                Ok(home.join("Library").join("Caches").join(app))
            }
            PlatformKind::Linux => {
                if let Some(xdg) = non_empty_env(&env_fn, "XDG_CACHE_HOME") {
                    return Ok(xdg.join(app));
                }
                let home = non_empty_env(&env_fn, "HOME").ok_or(PalError::MissingEnvVar("HOME"))?;
                Ok(home.join(".cache").join(app))
            }
            PlatformKind::Android => {
                let base = non_empty_env(&env_fn, "ANDROID_APP_CACHE")
                    .or_else(|| non_empty_env(&env_fn, "HOME"))
                    .ok_or(PalError::MissingEnvVar("ANDROID_APP_CACHE"))?;
                Ok(base.join(app).join("cache"))
            }
        }
    }

    /// Resolves the persistent data directory using an injected environment lookup function.
    pub fn data_dir_with(
        &self,
        app_name: &str,
        env_fn: impl Fn(&str) -> Option<OsString>,
    ) -> Result<PathBuf, PalError> {
        let app = validate_app_name(app_name)?;
        match self.platform {
            PlatformKind::Windows => {
                let base = non_empty_env(&env_fn, "LOCALAPPDATA")
                    .or_else(|| non_empty_env(&env_fn, "APPDATA"))
                    .ok_or(PalError::MissingEnvVar("LOCALAPPDATA"))?;
                Ok(base.join(app).join("data"))
            }
            PlatformKind::MacOs => {
                let home = non_empty_env(&env_fn, "HOME").ok_or(PalError::MissingEnvVar("HOME"))?;
                Ok(home
                    .join("Library")
                    .join("Application Support")
                    .join(app)
                    .join("data"))
            }
            PlatformKind::Linux => {
                if let Some(xdg) = non_empty_env(&env_fn, "XDG_DATA_HOME") {
                    return Ok(xdg.join(app));
                }
                let home = non_empty_env(&env_fn, "HOME").ok_or(PalError::MissingEnvVar("HOME"))?;
                Ok(home.join(".local").join("share").join(app))
            }
            PlatformKind::Android => {
                let base = non_empty_env(&env_fn, "ANDROID_APP_DATA")
                    .or_else(|| non_empty_env(&env_fn, "HOME"))
                    .ok_or(PalError::MissingEnvVar("ANDROID_APP_DATA"))?;
                Ok(base.join(app).join("data"))
            }
        }
    }
}

impl Default for StandardAppPaths {
    fn default() -> Self {
        Self::current()
    }
}

impl AppPaths for StandardAppPaths {
    fn config_dir(&self, app_name: &str) -> Result<PathBuf, PalError> {
        self.config_dir_with(app_name, |key| env::var_os(key))
    }

    fn cache_dir(&self, app_name: &str) -> Result<PathBuf, PalError> {
        self.cache_dir_with(app_name, |key| env::var_os(key))
    }

    fn data_dir(&self, app_name: &str) -> Result<PathBuf, PalError> {
        self.data_dir_with(app_name, |key| env::var_os(key))
    }
}

/// Deterministic root-scoped [`AppPaths`] implementation for tests, sandboxes,
/// and mobile shells that receive an explicit storage root from the host runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedAppPaths {
    root: PathBuf,
}

impl ScopedAppPaths {
    /// Creates a new [`ScopedAppPaths`] rooted under `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Returns the base root directory.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

impl AppPaths for ScopedAppPaths {
    fn config_dir(&self, app_name: &str) -> Result<PathBuf, PalError> {
        let app = validate_app_name(app_name)?;
        Ok(self.root.join("config").join(app))
    }

    fn cache_dir(&self, app_name: &str) -> Result<PathBuf, PalError> {
        let app = validate_app_name(app_name)?;
        Ok(self.root.join("cache").join(app))
    }

    fn data_dir(&self, app_name: &str) -> Result<PathBuf, PalError> {
        let app = validate_app_name(app_name)?;
        Ok(self.root.join("data").join(app))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_app_paths_resolve_per_platform() {
        let win = StandardAppPaths::for_platform(PlatformKind::Windows);
        let win_env = |key: &str| match key {
            "APPDATA" => Some(OsString::from("/roaming")),
            "LOCALAPPDATA" => Some(OsString::from("/local")),
            _ => None,
        };
        assert_eq!(
            win.config_dir_with("norel-studio", win_env),
            Ok(PathBuf::from("/roaming")
                .join("norel-studio")
                .join("config"))
        );
        assert_eq!(
            win.cache_dir_with("norel-studio", win_env),
            Ok(PathBuf::from("/local").join("norel-studio").join("cache"))
        );

        let mac = StandardAppPaths::for_platform(PlatformKind::MacOs);
        let mac_env = |key: &str| match key {
            "HOME" => Some(OsString::from("/Users/dev")),
            _ => None,
        };
        assert_eq!(
            mac.cache_dir_with("norel-studio", mac_env),
            Ok(PathBuf::from("/Users/dev")
                .join("Library")
                .join("Caches")
                .join("norel-studio"))
        );

        let linux = StandardAppPaths::for_platform(PlatformKind::Linux);
        let xdg_env = |key: &str| match key {
            "XDG_CONFIG_HOME" => Some(OsString::from("/xdg/cfg")),
            "XDG_CACHE_HOME" => Some(OsString::from("/xdg/cache")),
            "HOME" => Some(OsString::from("/home/dev")),
            _ => None,
        };
        assert_eq!(
            linux.config_dir_with("norel-studio", xdg_env),
            Ok(PathBuf::from("/xdg/cfg").join("norel-studio"))
        );

        let android = StandardAppPaths::for_platform(PlatformKind::Android);
        let android_env = |key: &str| match key {
            "ANDROID_APP_DATA" => Some(OsString::from("/data/user/0/org.norel")),
            _ => None,
        };
        assert_eq!(
            android.data_dir_with("norel-studio", android_env),
            Ok(PathBuf::from("/data/user/0/org.norel")
                .join("norel-studio")
                .join("data"))
        );
    }

    #[test]
    fn scoped_app_paths_validate_app_name() {
        let scoped = ScopedAppPaths::new("/tmp/norel-test");
        assert_eq!(scoped.config_dir(""), Err(PalError::InvalidAppName));
        assert_eq!(
            scoped.config_dir("../escape"),
            Err(PalError::InvalidAppName)
        );
        assert_eq!(
            scoped.data_dir("norel-studio"),
            Ok(PathBuf::from("/tmp/norel-test")
                .join("data")
                .join("norel-studio"))
        );
    }
}
