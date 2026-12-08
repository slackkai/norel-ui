//! Data and navigation row primitives: [`NorelAvatar`], [`NorelBreadcrumb`], and [`NorelListRow`],
//! morphing across all six Norel design languages with zero permanent rounded overflow clips.

use gpui_kit::{
    AnyElement, App, FontWeight, ImageSource, IntoElement, ObjectFit, ParentElement as _,
    Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, StyledImage as _, Window,
    div, img, prelude::FluentBuilder as _, px, relative,
};
use norel_design::spec::NorelScope;

pub use crate::data_primitives_rows::{NorelBreadcrumb, NorelBreadcrumbItem, NorelListRow};
use crate::data_primitives_style::resolve_avatar_visual;
use crate::theme_bridge::{
    active_backdrop_status, active_design_preset, active_heading_font, rgba_to_hsla,
};

/// Discrete size tokens for [`NorelAvatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AvatarSize {
    /// `22px` compact avatar.
    XSmall,
    /// `28px` small avatar.
    Small,
    /// `36px` standard avatar (default).
    #[default]
    Medium,
    /// `48px` large profile avatar.
    Large,
}

impl AvatarSize {
    /// All four avatar sizes in ascending order.
    pub const ALL: [Self; 4] = [Self::XSmall, Self::Small, Self::Medium, Self::Large];

    /// Logical-pixel diameter/side length.
    #[must_use]
    pub const fn pixels(self) -> f32 {
        match self {
            Self::XSmall => 22.0,
            Self::Small => 28.0,
            Self::Medium => 36.0,
            Self::Large => 48.0,
        }
    }

    /// Short human-readable size label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XS",
            Self::Small => "SM",
            Self::Medium => "MD",
            Self::Large => "LG",
        }
    }

    const fn font_px(self) -> f32 {
        match self {
            Self::XSmall => 9.5,
            Self::Small => 11.0,
            Self::Medium => 13.0,
            Self::Large => 17.0,
        }
    }

    const fn status_dot_px(self) -> f32 {
        match self {
            Self::XSmall => 7.0,
            Self::Small => 8.0,
            Self::Medium => 10.0,
            Self::Large => 12.0,
        }
    }
}

/// Semantic presence indicator rendered at the bottom-right corner of [`NorelAvatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AvatarStatus {
    /// Available / active (`colors.success`).
    Online,
    /// Busy / do-not-disturb (`colors.danger`).
    Busy,
    /// Away / idle (`colors.warning`).
    Away,
    /// Offline / inactive (`colors.on_surface_muted`).
    Offline,
}

impl AvatarStatus {
    /// All four presence status variants.
    pub const ALL: [Self; 4] = [Self::Online, Self::Busy, Self::Away, Self::Offline];

    /// Human-readable status label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Busy => "Busy",
            Self::Away => "Away",
            Self::Offline => "Offline",
        }
    }
}

const fn is_cjk_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{3040}'..='\u{30FF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{AC00}'..='\u{D7AF}'
            | '\u{F900}'..='\u{FAFF}'
    )
}

/// Extracts clean Unicode/CJK/Latin initials from a display `name` (never panics or slices UTF-8 mid-char).
///
/// - Empty or whitespace-only input returns `"?"`;
/// - Multi-word names take the first character of the first and last words (uppercased);
/// - Single CJK words take the first ideograph so `22px` avatars remain crisp;
/// - Single Latin/Unicode words take up to the first two characters (uppercased).
#[must_use]
pub fn avatar_initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let Some(first_word) = words.first() else {
        return "?".to_string();
    };
    if words.len() >= 2
        && let Some(last_word) = words.last()
    {
        let mut out = String::new();
        if let Some(ch) = first_word.chars().next() {
            out.extend(ch.to_uppercase());
        }
        if let Some(ch) = last_word.chars().next() {
            out.extend(ch.to_uppercase());
        }
        return if out.is_empty() { "?".to_string() } else { out };
    }
    let mut chars = first_word.chars();
    let Some(first) = chars.next() else {
        return "?".to_string();
    };
    if is_cjk_char(first) {
        return first.to_string();
    }
    let mut out: String = first.to_uppercase().collect();
    if let Some(second) = chars.next() {
        out.extend(second.to_uppercase());
    }
    out
}

/// Six-language adaptive avatar rendering either an image (`img(source).rounded(...)` with zero
/// `overflow_hidden`) or Unicode initials, with an optional bottom-right [`AvatarStatus`] dot.
#[derive(IntoElement)]
pub struct NorelAvatar {
    name: SharedString,
    image: Option<ImageSource>,
    size: AvatarSize,
    status: Option<AvatarStatus>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelAvatar {
    /// Creates a new avatar displaying initials derived from `name` (unless [`Self::image`] is provided).
    #[must_use]
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            image: None,
            size: AvatarSize::default(),
            status: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets an image source rendered directly with `img(source).rounded(...)` (no rounded overflow clip).
    #[must_use]
    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }

    /// Sets the [`AvatarSize`] (`XSmall`, `Small`, `Medium`, `Large`).
    #[must_use]
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Attaches a bottom-right [`AvatarStatus`] presence indicator dot.
    #[must_use]
    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl Styled for NorelAvatar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelAvatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (backdrop, _) = active_backdrop_status(cx);
        let style = &preset.style;
        let colors = &style.colors;
        let scope = self.scope.unwrap_or_default();
        let visual = resolve_avatar_visual(style, scope, backdrop);
        let dim = self.size.pixels();
        let inner_dim = (dim - visual.border_px * 2.0).max(8.0);
        let inner_r = (visual.radius_px - visual.border_px).max(0.0);
        let initials = avatar_initials(&self.name);
        let heading_font = active_heading_font(cx);

        let status_dot = self.status.map(|status| {
            render_avatar_status_dot(status, self.size, visual.status_radius_px, colors)
        });

        let mut root = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(px(dim))
            .h(px(dim))
            .rounded(px(visual.radius_px))
            .bg(visual.bg)
            .text_color(visual.fg)
            .when(visual.border_px > 0.0, |this| {
                this.border(px(visual.border_px))
                    .border_color(visual.border_color)
            })
            .when(!visual.shadows.is_empty(), |this| {
                this.shadow(visual.shadows)
            });
        root.style().refine(&self.style);

        let body: AnyElement = match self.image {
            Some(source) => img(source)
                .w(px(inner_dim))
                .h(px(inner_dim))
                .rounded(px(inner_r))
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            None => div()
                .font_family(heading_font)
                .text_size(px(self.size.font_px()))
                .font_weight(FontWeight::SEMIBOLD)
                .line_height(relative(1.0))
                .whitespace_nowrap()
                .child(initials)
                .into_any_element(),
        };

        root.child(body)
            .when_some(visual.top_overlay, |this, color| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(inner_r))
                        .border_t_1()
                        .border_color(color),
                )
            })
            .when_some(visual.bottom_lip, |this, color| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(inner_r))
                        .border_b_2()
                        .border_color(color),
                )
            })
            .when_some(status_dot, |this, dot| this.child(dot))
    }
}

fn render_avatar_status_dot(
    status: AvatarStatus,
    size: AvatarSize,
    radius_px: f32,
    colors: &norel_design::spec::ColorRoles,
) -> impl IntoElement {
    let color = match status {
        AvatarStatus::Online => colors.success,
        AvatarStatus::Busy => colors.danger,
        AvatarStatus::Away => colors.warning,
        AvatarStatus::Offline => colors.on_surface_muted,
    };
    let dot_px = size.status_dot_px();
    div()
        .absolute()
        .bottom(px(-1.0))
        .right(px(-1.0))
        .w(px(dot_px))
        .h(px(dot_px))
        .rounded(px(radius_px))
        .bg(rgba_to_hsla(color))
        .border(px(1.5))
        .border_color(rgba_to_hsla(colors.surfaces.surface))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_initials_handles_latin_unicode_cjk_and_empty_inputs() {
        assert_eq!(avatar_initials("Ada Lovelace"), "AL");
        assert_eq!(avatar_initials("  dieter   rams  "), "DR");
        assert_eq!(avatar_initials("John von Neumann"), "JN");
        assert_eq!(avatar_initials("norel"), "NO");
        assert_eq!(avatar_initials("élan"), "ÉL");
        assert_eq!(avatar_initials("X"), "X");
        assert_eq!(avatar_initials("林清玄"), "林");
        assert_eq!(avatar_initials("张 三"), "张三");
        assert_eq!(avatar_initials(""), "?");
        assert_eq!(avatar_initials("   \t\n  "), "?");

        let av = NorelAvatar::new("Ada Lovelace")
            .size(AvatarSize::Large)
            .status(AvatarStatus::Online);
        assert_eq!(av.size, AvatarSize::Large);
        assert_eq!(av.status, Some(AvatarStatus::Online));
        assert!((AvatarSize::XSmall.pixels() - 22.0).abs() < 1e-5);
        assert!((AvatarSize::Large.pixels() - 48.0).abs() < 1e-5);
    }
}
