//! World coordinates are independent of the window origin and the device scale factor.
use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CanvasPoint {
    pub x: f32,
    pub y: f32,
}
impl CanvasPoint {
    pub const ZERO: Self = Self::new(0., 0.);
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }
    pub fn snapped(self, spacing: f32) -> Self {
        if spacing > 0. && spacing.is_finite() {
            Self::new(
                (self.x / spacing).round() * spacing,
                (self.y / spacing).round() * spacing,
            )
        } else {
            self
        }
    }
}
impl Add for CanvasPoint {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}
impl Sub for CanvasPoint {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}
impl Mul<f32> for CanvasPoint {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

/// All input positions are relative to the top left of the canvas in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CanvasInput {
    Resize(CanvasPoint),
    Down { at: CanvasPoint, clicks: usize },
    Drag(CanvasPoint),
    Up(CanvasPoint),
    Cancel,
    Zoom { at: CanvasPoint, factor: f32 },
}

/// Retain this in the host. Feed events to handle() for default pan and zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasViewport {
    offset: CanvasPoint,
    size: CanvasPoint,
    scale: f32,
    pan: Option<CanvasPoint>,
}

impl Default for CanvasViewport {
    fn default() -> Self {
        Self {
            offset: CanvasPoint::ZERO,
            size: CanvasPoint::ZERO,
            scale: 1.,
            pan: None,
        }
    }
}

impl CanvasViewport {
    pub const MIN_ZOOM: f32 = 0.125;
    pub const MAX_ZOOM: f32 = 4.;
    pub fn scale(&self) -> f32 {
        self.scale
    }
    pub fn offset(&self) -> CanvasPoint {
        self.offset
    }
    pub fn size(&self) -> CanvasPoint {
        self.size
    }
    pub fn dragging(&self) -> bool {
        self.pan.is_some()
    }
    pub fn to_screen(&self, world: CanvasPoint) -> CanvasPoint {
        world * self.scale + self.offset
    }
    pub fn to_world(&self, screen: CanvasPoint) -> CanvasPoint {
        (screen - self.offset) * (1. / self.scale)
    }
    pub fn center(&self) -> CanvasPoint {
        self.to_world(self.size * 0.5)
    }

    pub fn intersects(&self, top_left: CanvasPoint, extent: CanvasPoint) -> bool {
        let start = self.to_screen(top_left);
        let end = start + extent * self.scale;
        start.x <= self.size.x && start.y <= self.size.y && end.x >= 0. && end.y >= 0.
    }

    /// Pan just enough to reveal a world rectangle without changing zoom. Center oversized axes.
    pub fn reveal(&mut self, origin: CanvasPoint, extent: CanvasPoint, padding: f32) -> bool {
        if !origin.is_finite()
            || !extent.is_finite()
            || !padding.is_finite()
            || extent.x < 0.
            || extent.y < 0.
            || self.size.x <= 0.
            || self.size.y <= 0.
        {
            return false;
        }
        let start = self.to_screen(origin);
        let size = extent * self.scale;
        let pad = padding.max(0.);
        let shift = |pos: f32, len: f32, limit: f32| {
            let end = limit - pad - len;
            if end <= pad {
                (limit - len) * 0.5 - pos
            } else {
                pos.clamp(pad, end) - pos
            }
        };
        let old = self.offset;
        self.pan_by(CanvasPoint::new(
            shift(start.x, size.x, self.size.x),
            shift(start.y, size.y, self.size.y),
        ));
        self.offset != old
    }

    pub fn pan_by(&mut self, delta: CanvasPoint) {
        let next = self.offset + delta;
        if next.is_finite() {
            self.offset = next;
        }
    }

    /// Keep the point under the pointer fixed through zoom and clamping.
    pub fn zoom_at(&mut self, at: CanvasPoint, factor: f32) {
        if !at.is_finite() || !factor.is_finite() || factor <= 0. {
            return;
        }
        let next = (self.scale * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        if next == self.scale {
            return;
        }
        let offset = at - self.to_world(at) * next;
        if offset.is_finite() {
            self.scale = next;
            self.offset = offset;
        }
    }

    pub fn reset(&mut self) {
        *self = Self {
            size: self.size,
            ..Self::default()
        };
    }

    /// Fit positive world bounds into the measured viewport. Padding uses logical pixels.
    pub fn fit(&mut self, origin: CanvasPoint, extent: CanvasPoint, padding: f32) -> bool {
        if !origin.is_finite()
            || !extent.is_finite()
            || extent.x <= 0.
            || extent.y <= 0.
            || !padding.is_finite()
        {
            return false;
        }
        let padding = padding.max(0.) * 2.;
        let factor = ((self.size.x - padding) / extent.x).min((self.size.y - padding) / extent.y);
        if factor <= 0. {
            return false;
        }
        let next = factor.clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let offset = self.size * 0.5 - (origin + extent * 0.5) * next;
        if !offset.is_finite() {
            return false;
        }
        self.scale = next;
        self.offset = offset;
        self.pan = None;
        true
    }

    pub fn handle(&mut self, event: CanvasInput) -> bool {
        let previous = *self;
        match event {
            CanvasInput::Resize(size) if size.is_finite() && size.x >= 0. && size.y >= 0. => {
                self.size = size
            }
            CanvasInput::Down { at, .. } if at.is_finite() => self.pan = Some(at),
            CanvasInput::Drag(at) | CanvasInput::Up(at) => {
                if let Some(last) = self.pan
                    && at.is_finite()
                {
                    self.pan_by(at - last);
                    self.pan = Some(at);
                }
                if matches!(event, CanvasInput::Up(_)) {
                    self.pan = None;
                }
            }
            CanvasInput::Cancel => self.pan = None,
            CanvasInput::Zoom { at, factor } => self.zoom_at(at, factor),
            _ => {}
        }
        previous != *self
    }

    // Double spacing at overview scales so paint cost stays bounded across 4K viewports.
    pub(super) fn grid_step(&self, spacing: f32, size: CanvasPoint) -> f32 {
        let mut step = spacing.clamp(4., 512.) * self.scale;
        // Preserve the world origin and drop every other row and column at each level.
        while step < 14. || ((size.x / step).ceil() + 1.) * ((size.y / step).ceil() + 1.) > 2048. {
            step *= 2.;
        }
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    type P = CanvasPoint;
    #[test]
    fn grid_budget_holds_at_large_sizes() {
        let view = CanvasViewport::default();
        for (w, h) in [(1920., 1080.), (3840., 2160.), (7680., 4320.)] {
            for spacing in [4., 14., 16., 24., 96.] {
                let step = view.grid_step(spacing, P::new(w, h));
                assert!((w / step).ceil() * (h / step).ceil() <= 2048.);
            }
        }
    }
    #[test]
    fn zoom_anchor_survives_both_limits_and_negative_coordinates() {
        let mut v = CanvasViewport::default();
        let cursor = P::new(225., -52.);
        v.pan_by(P::new(-55., 22.));
        let world = v.to_world(cursor);
        for factor in [1.75, 0.8, 200., 0.0001] {
            v.zoom_at(cursor, factor);
            assert!((v.to_screen(world) - cursor).length() < 0.001);
        }
        assert_eq!(v.scale(), CanvasViewport::MIN_ZOOM);
        let old = v;
        v.zoom_at(cursor, f32::NAN);
        v.pan_by(P::new(f32::INFINITY, 0.));
        assert_eq!(v, old);
        assert!(v.grid_step(4., v.size()) >= 14.);
    }

    #[test]
    fn fit_culling_and_drag_are_in_local_pixels() {
        let mut v = CanvasViewport::default();
        assert!(!v.fit(P::ZERO, P::new(40., 35.), 4.));
        v.handle(CanvasInput::Resize(P::new(520., 320.)));
        assert!(v.fit(P::new(-200., -100.), P::new(400., 200.), 60.));
        assert_eq!(v.center(), P::ZERO);
        assert!(v.intersects(P::new(-270., -100.), P::new(20., 60.)));
        assert!(!v.intersects(P::new(-300., -100.), P::new(20., 60.)));
        v.handle(CanvasInput::Down {
            at: P::new(10., 10.),
            clicks: 1,
        });
        v.handle(CanvasInput::Drag(P::new(25., 30.)));
        v.handle(CanvasInput::Up(P::new(30., 30.)));
        assert!(!v.dragging());
        assert_eq!(v.offset(), P::new(280., 180.));
        assert_eq!(P::new(-18., 31.).snapped(16.), P::new(-16., 32.));
    }
}
