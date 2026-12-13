//! Resolve the syntax palette once per preset change, outside layout and painting.
use crate::rgba_to_hsla as hs;
use gpui_kit::component::Theme;
use norel_design::{color::RgbaColor as Ink, spec::StyleSpec};
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Palette {
    paper: Ink,
    current: Ink,
    selection: Ink,
    text: Ink,
}

impl Palette {
    fn new(style: &StyleSpec) -> Self {
        let c = &style.colors;
        let is_dark = style.mode.is_dark();
        let paper = c.surfaces.surface_container_lowest;
        let current = paper.blend(c.primary, if is_dark { 0.095 } else { 0.06 });
        let selection = current.blend(c.primary, if is_dark { 0.24 } else { 0.18 });
        Self {
            paper,
            current,
            selection,
            text: c.on_surface,
        }
    }

    // Keep the hue while making small type readable against base, active line, and selection.
    fn readable(self, ink: Ink) -> Ink {
        readable_on_backgrounds(ink, &[self.paper, self.current, self.selection], self.text)
    }
}

/// Adjusts `ink` minimally toward a high-contrast fallback until WCAG AA (>= 4.5:1) holds on `bg`.
pub(crate) fn readable_on(ink: Ink, bg: Ink, fallback: Ink) -> Ink {
    readable_on_backgrounds(ink, &[bg], fallback)
}

fn readable_on_backgrounds(ink: Ink, bgs: &[Ink], fallback: Ink) -> Ink {
    let legible = |candidate: Ink| bgs.iter().all(|&bg| candidate.contrast_ratio(bg) >= 4.5);
    if legible(ink) {
        return ink;
    }
    let anchor = bgs[0];
    let target = if legible(fallback) {
        fallback
    } else if anchor.contrast_ratio(Ink::from_hex(0)) > 5.0 {
        Ink::from_hex(0)
    } else {
        Ink::from_hex(0xffffff)
    };
    let (mut low, mut high) = (0., 1.);
    for _ in 0..8 {
        let t = (low + high) * 0.5;
        if legible(ink.blend(target, t)) {
            high = t;
        } else {
            low = t;
        }
    }
    ink.blend(target, high)
}

pub(crate) fn project(theme: &mut Theme, style: &StyleSpec) {
    let p = Palette::new(style);
    let c = &style.colors;
    let n = &c.named;
    let tokens = &mut Arc::make_mut(&mut theme.highlight_theme).style;
    tokens.editor_background = Some(hs(p.paper));
    tokens.editor_foreground = Some(hs(p.text));
    tokens.editor_gutter_background = Some(hs(p.paper));
    tokens.editor_active_line = Some(hs(p.current));
    tokens.editor_line_number = Some(hs(p.readable(c.on_surface_muted.blend(p.paper, 0.18))));
    tokens.editor_active_line_number = Some(hs(p.readable(c.primary)));
    tokens.editor_invisible = Some(hs(p.paper.blend(p.text, 0.21)));

    // Inherit upstream styles for tags, diagnostics, links and host-specific tokens.
    let s = &mut tokens.syntax;
    let base = s.keyword.or(s.function);
    let blue = n.blue.blend(c.primary, 0.14);
    let amber = n.yellow.blend(n.red, 0.34);
    let violet = n.magenta.blend(n.blue, 0.22);
    for (slot, color) in [
        (&mut s.keyword, violet),
        (&mut s.preproc, violet),
        (&mut s.function, blue),
        (&mut s.property, n.blue.blend(n.cyan, 0.25)),
        (&mut s.type_, n.cyan),
        (&mut s.number, amber),
        (&mut s.constant, n.red.blend(n.yellow, 0.25)),
        (&mut s.string, n.green.blend(n.cyan, 0.18)),
        (&mut s.comment, c.on_surface_muted.blend(p.paper, 0.12)),
    ] {
        if let Some(mut item) = slot.or(base) {
            item.color = Some(hs(p.readable(color)));
            // Avoid shifting a line as a partial identifier becomes a keyword.
            item.font_weight = None;
            *slot = Some(item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::{DesignConfig, DesignPreset, PlatformCapabilities, PresetId, ThemeMode};

    #[test]
    fn syntax_ink_reads_on_base_and_highlighted_rows() {
        for preset in PresetId::ALL {
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
                let config = DesignConfig {
                    preset,
                    seed: preset.default_seed(),
                    mode,
                    ..Default::default()
                };
                let st = DesignPreset::resolve(
                    config,
                    PlatformCapabilities::windows_runtime(26100, false, true),
                )
                .style;
                let p = Palette::new(&st);
                let c = &st.colors;
                let n = &c.named;
                for sample in [
                    n.blue,
                    n.magenta,
                    n.cyan,
                    n.green,
                    n.red,
                    n.yellow,
                    c.primary,
                    c.on_surface_muted,
                    c.on_surface_muted.blend(p.paper, 0.18),
                    p.paper,
                ] {
                    let ink = p.readable(sample);
                    assert!(ink.contrast_ratio(p.paper) >= 4.5);
                    assert!(ink.contrast_ratio(p.current) >= 4.5);
                    assert!(ink.contrast_ratio(p.selection) >= 4.5);
                }
                let link = readable_on(c.primary, c.surfaces.surface, c.on_surface);
                assert!(link.contrast_ratio(c.surfaces.surface) >= 4.5);
                let danger = readable_on(c.danger, c.surfaces.surface_container_low, c.on_surface);
                assert!(danger.contrast_ratio(c.surfaces.surface_container_low) >= 4.5);
            }
        }
    }
}
