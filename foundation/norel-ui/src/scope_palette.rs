//! Thread-local fixed-slot cache for diverging mode-only [`NorelScope`] palette resolution.

#[cfg(test)]
use std::cell::Cell;
use std::cell::RefCell;

use norel_design::pal::PlatformCapabilities;
use norel_design::preset::{DesignConfig, DesignPreset};
use norel_design::spec::{ColorRoles, NorelScope, ThemeMode};

const MODE_SLOT_COUNT: usize = 3;

#[derive(Debug, PartialEq, Eq)]
struct PaletteCacheKey {
    config: DesignConfig,
    capabilities: PlatformCapabilities,
}

impl PaletteCacheKey {
    fn for_mode(base: &DesignPreset, target_mode: ThemeMode) -> Self {
        let mut config = base.config.clone();
        config.mode = target_mode;
        Self {
            config,
            capabilities: base.capabilities,
        }
    }
}

#[derive(Debug)]
struct PaletteCacheEntry {
    key: PaletteCacheKey,
    colors: ColorRoles,
}

#[derive(Debug)]
struct ScopedPaletteCache {
    slots: [Option<PaletteCacheEntry>; MODE_SLOT_COUNT],
}

impl ScopedPaletteCache {
    const fn new() -> Self {
        Self {
            slots: [None, None, None],
        }
    }

    fn get(&self, key: &PaletteCacheKey) -> Option<ColorRoles> {
        let entry = self.slots[mode_slot(key.config.mode)].as_ref()?;
        if entry.key == *key {
            Some(entry.colors)
        } else {
            None
        }
    }

    fn insert(&mut self, key: PaletteCacheKey, colors: ColorRoles) {
        let slot = mode_slot(key.config.mode);
        self.slots[slot] = Some(PaletteCacheEntry { key, colors });
    }
}

const fn mode_slot(mode: ThemeMode) -> usize {
    match mode {
        ThemeMode::Light => 0,
        ThemeMode::Dark => 1,
        ThemeMode::Oled => 2,
    }
}

thread_local! {
    static SCOPED_PALETTE_CACHE: RefCell<ScopedPaletteCache> = const {
        RefCell::new(ScopedPaletteCache::new())
    };
}

#[cfg(test)]
thread_local! {
    static PALETTE_RESOLVE_COUNT: Cell<usize> = const { Cell::new(0) };
}

/// Applies `scope` to `global`, reusing a thread-local cached [`ColorRoles`] when `scope`
/// diverges only by `mode_override` without explicit `colors`.
#[must_use]
pub(crate) fn apply_scope_with_cached_palette(
    scope: &NorelScope,
    global: &DesignPreset,
) -> DesignPreset {
    match (scope.colors, scope.mode_override) {
        (None, Some(target_mode)) if target_mode != global.style.mode => {
            let mut effective = *scope;
            effective.colors = Some(cached_mode_palette(global, target_mode));
            effective.apply_to_preset(global)
        }
        _ => scope.apply_to_preset(global),
    }
}

fn cached_mode_palette(global: &DesignPreset, target_mode: ThemeMode) -> ColorRoles {
    let key = PaletteCacheKey::for_mode(global, target_mode);
    if let Some(colors) =
        SCOPED_PALETTE_CACHE.with(|cell| cell.try_borrow().ok().and_then(|cache| cache.get(&key)))
    {
        return colors;
    }

    let colors = resolve_mode_palette(&key);
    SCOPED_PALETTE_CACHE.with(|cell| {
        if let Ok(mut cache) = cell.try_borrow_mut() {
            cache.insert(key, colors);
        }
    });
    colors
}

fn resolve_mode_palette(key: &PaletteCacheKey) -> ColorRoles {
    #[cfg(test)]
    PALETTE_RESOLVE_COUNT.set(PALETTE_RESOLVE_COUNT.get().saturating_add(1));

    DesignPreset::resolve(key.config.clone(), key.capabilities)
        .style
        .colors
}

#[cfg(test)]
fn reset_palette_cache_for_test() {
    SCOPED_PALETTE_CACHE.with(|cell| {
        if let Ok(mut cache) = cell.try_borrow_mut() {
            *cache = ScopedPaletteCache::new();
        }
    });
    PALETTE_RESOLVE_COUNT.set(0);
}

#[cfg(test)]
fn palette_resolve_count_for_test() -> usize {
    PALETTE_RESOLVE_COUNT.get()
}

#[cfg(test)]
#[path = "scope_palette_tests.rs"]
mod tests;
