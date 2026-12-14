//! Passive Taffy bounds recording and transition-only spring controller for
//! [`crate::nav_rail::NorelNavRail`].
//!
//! Settled states (including Frame 0) render indicators directly inside the active row/pill as
//! native layout children (`0.000px` drift at every DPI, font scale, locale, and row height, with
//! zero Frame-0 `request_animation_frame()` bursts). Only active selection transitions spawn a
//! short-lived gliding overlay between passively recorded prior-frame bounds.

use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::{Bounds, IntoElement, Pixels, Point, SharedString, Styled as _, canvas};
use norel_design::spec::{NavStyle, SpringSpec};

/// Sharp `2px` vertical bar width shared by `ExpandedSidebar` and `EditorialNav` bookmark ticks.
pub(crate) const PRECISION_BAR_WIDTH: f32 = 2.0;

/// Indicator rectangle relative to the parent stack's top-left origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RelativeSlot {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Passive, zero-notify storage of Taffy-laid-out bounds updated during normal prepaint.
#[derive(Default)]
pub(crate) struct NavBoundsBook {
    pub stack_origin: Option<Point<Pixels>>,
    slots: Vec<(SharedString, Bounds<Pixels>)>,
}

impl NavBoundsBook {
    pub(crate) fn record_stack(&mut self, origin: Point<Pixels>) {
        self.stack_origin = Some(origin);
        self.slots.clear();
    }

    pub(crate) fn record_slot(&mut self, id: SharedString, bounds: Bounds<Pixels>) {
        // Append-only per prepaint pass: `record_stack` clears and reuses `slots` before each
        // pass, so skipping linear deduplication avoids O(n^2) prepaint work; `relative_slot`
        // searches in reverse so the last recorded bounds for a duplicate key wins.
        self.slots.push((id, bounds));
    }

    /// Computes exact indicator coordinates relative to `stack_origin`.
    #[must_use]
    pub(crate) fn relative_slot(
        &self,
        id: &SharedString,
        centered_height: Option<f32>,
    ) -> Option<RelativeSlot> {
        let origin = self.stack_origin?;
        let (_, bounds) = self.slots.iter().rev().find(|(k, _)| k == id)?;
        let raw_x = f32::from(bounds.origin.x - origin.x);
        let raw_y = f32::from(bounds.origin.y - origin.y);
        let raw_w = f32::from(bounds.size.width).max(0.0);
        let raw_h = f32::from(bounds.size.height).max(0.0);

        match centered_height {
            Some(bar_h) => Some(RelativeSlot {
                x: 0.0,
                y: raw_y + (raw_h - bar_h).max(0.0) * 0.5,
                width: PRECISION_BAR_WIDTH,
                height: bar_h,
            }),
            None => Some(RelativeSlot {
                x: raw_x,
                y: raw_y,
                width: raw_w,
                height: raw_h,
            }),
        }
    }
}

/// Active transition-only vertical spring driving the gliding indicator overlay.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ActiveGlide {
    pub position_y: f32,
    pub velocity_y: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub width: f32,
    pub height: f32,
    pub last_tick: Instant,
}

impl ActiveGlide {
    pub(crate) fn step(&mut self, now: Instant, spec: SpringSpec) -> bool {
        let dt = now
            .saturating_duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.0, 0.05);
        self.last_tick = now;

        let response = (spec.response_ms.max(40) as f32 / 1000.0).max(0.04);
        let omega = TAU / response;
        let damping = spec.damping_ratio.clamp(0.4, 2.0);
        let stiffness = omega * omega;
        let damper = 2.0 * damping * omega;

        let sub_steps = ((dt / 0.004).ceil() as usize).clamp(1, 16);
        let h = dt / sub_steps as f32;
        for _ in 0..sub_steps {
            let accel = -stiffness * (self.position_y - self.target_y) - damper * self.velocity_y;
            self.velocity_y += accel * h;
            self.position_y += self.velocity_y * h;
        }

        let pos_eps = spec.epsilon.max(0.25);
        let settled =
            (self.position_y - self.target_y).abs() <= pos_eps && self.velocity_y.abs() <= 1.5;
        if settled {
            self.position_y = self.target_y;
            self.velocity_y = 0.0;
        }
        settled
    }
}

/// Keyed per-rail transition controller + passive bounds book (zero Frame-0 animation).
pub(crate) struct NavRailMotion {
    pub book: Rc<RefCell<NavBoundsBook>>,
    pub last_active_id: Option<SharedString>,
    pub last_layout_key: Option<(NavStyle, bool)>,
    pub glide: Option<ActiveGlide>,
}

impl NavRailMotion {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            book: Rc::new(RefCell::new(NavBoundsBook::default())),
            last_active_id: None,
            last_layout_key: None,
            glide: None,
        }
    }

    /// Synchronizes active item / layout mode and advances any in-flight glide.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn sync_and_sample(
        &mut self,
        active_id: &SharedString,
        nav_style: NavStyle,
        compact: bool,
        centered_height: Option<f32>,
        allow_motion: bool,
        spec: SpringSpec,
        now: Instant,
    ) -> Option<RelativeSlot> {
        let layout_key = (nav_style, compact);
        if self.last_layout_key != Some(layout_key) || !allow_motion {
            self.last_layout_key = Some(layout_key);
            self.last_active_id = Some(active_id.clone());
            self.glide = None;
            return None;
        }

        let prev_id = self.last_active_id.clone();
        if prev_id.as_ref() != Some(active_id) {
            self.last_active_id = Some(active_id.clone());
            self.begin_or_retarget(prev_id.as_ref(), active_id, centered_height, now);
        }

        self.advance_glide(active_id, centered_height, spec, now)
    }

    fn begin_or_retarget(
        &mut self,
        prev_id: Option<&SharedString>,
        active_id: &SharedString,
        centered_height: Option<f32>,
        now: Instant,
    ) {
        let book = self.book.borrow();
        let to_slot = book.relative_slot(active_id, centered_height);
        let from_y = self.glide.map(|g| g.position_y).or_else(|| {
            prev_id
                .and_then(|pid| book.relative_slot(pid, centered_height))
                .map(|s| s.y)
        });
        let from_vel = self.glide.map_or(0.0, |g| g.velocity_y);
        drop(book);

        if let (Some(start_y), Some(dst)) = (from_y, to_slot)
            && (dst.y - start_y).abs() > 0.5
        {
            self.glide = Some(ActiveGlide {
                position_y: start_y,
                velocity_y: from_vel,
                target_x: dst.x,
                target_y: dst.y,
                width: dst.width,
                height: dst.height,
                last_tick: now,
            });
        } else {
            self.glide = None;
        }
    }

    fn advance_glide(
        &mut self,
        active_id: &SharedString,
        centered_height: Option<f32>,
        spec: SpringSpec,
        now: Instant,
    ) -> Option<RelativeSlot> {
        let glide = self.glide.as_mut()?;
        if let Some(dst) = self.book.borrow().relative_slot(active_id, centered_height) {
            glide.target_x = dst.x;
            glide.target_y = dst.y;
            glide.width = dst.width;
            glide.height = dst.height;
        }
        if glide.step(now, spec) {
            self.glide = None;
            return None;
        }
        Some(RelativeSlot {
            x: glide.target_x,
            y: glide.position_y,
            width: glide.width,
            height: glide.height,
        })
    }
}

/// Natural height for the `2px` vertical accent bar inside a row of `row_height`.
#[inline]
#[must_use]
pub(crate) fn precision_bar_height(row_height: f32) -> f32 {
    (row_height - 12.0).max(12.0)
}

/// Passive zero-paint stack bounds observer (must be mounted before row children).
pub(crate) fn stack_bounds_observer(book: Rc<RefCell<NavBoundsBook>>) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            book.borrow_mut().record_stack(bounds.origin);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

/// Passive zero-paint per-item slot bounds observer.
pub(crate) fn slot_bounds_observer(
    book: Rc<RefCell<NavBoundsBook>>,
    id: SharedString,
) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            book.borrow_mut().record_slot(id.clone(), bounds);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

/// Requests the next animation frame ONLY while a transition overlay is mounted.
pub(crate) fn request_glide_frame() -> impl IntoElement {
    canvas(
        |_, window, cx| {
            if window.is_window_active() && !cx.reduce_motion() {
                window.request_animation_frame();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui_kit::{point, px, size};

    use super::*;

    #[test]
    fn layout_driven_bounds_align_across_arbitrary_heights_and_fractional_dpis() {
        for scale in [1.0_f32, 1.1, 1.25, 1.33, 1.5, 1.75, 2.0] {
            for row_h in [28.0_f32, 31.5, 34.0, 37.0, 41.25] {
                let mut book = NavBoundsBook::default();
                let origin = point(px(11.3 / scale), px(47.7 / scale));
                book.record_stack(origin);

                let offsets = [19.3_f32, 19.3 + row_h + 3.0, 19.3 + 2.0 * row_h + 33.9];
                let ids = ["colors", "overlays", "workbench"];
                for (id, rel_y) in ids.into_iter().zip(offsets) {
                    let b = Bounds::new(
                        point(origin.x, origin.y + px(rel_y)),
                        size(px(184.0), px(row_h)),
                    );
                    book.record_slot(SharedString::from(id), b);
                }

                let bar_h = precision_bar_height(row_h);
                for (id, rel_y) in ids.into_iter().zip(offsets) {
                    let Some(slot) = book.relative_slot(&SharedString::from(id), Some(bar_h))
                    else {
                        panic!("missing recorded slot for {id}");
                    };
                    let drift = ((slot.y + slot.height * 0.5) - (rel_y + row_h * 0.5)).abs();
                    assert!(drift < 1e-3, "drift={drift} scale={scale} row_h={row_h}");
                }
            }
        }
    }

    #[test]
    fn hybrid_motion_glides_retargets_and_resets_across_all_four_nav_styles() {
        let mut motion = NavRailMotion::new();
        let spec = SpringSpec::new(220, 0.92, 0.5);
        let t0 = Instant::now();
        let (a, b, c) = (
            SharedString::from("a"),
            SharedString::from("b"),
            SharedString::from("c"),
        );
        let book_ref = Rc::clone(&motion.book);
        let mut sample = |id: &SharedString, style, bar, ok, ms| {
            motion.sync_and_sample(
                id,
                style,
                false,
                bar,
                ok,
                spec,
                t0 + Duration::from_millis(ms),
            )
        };

        assert!(sample(&a, NavStyle::ExpandedSidebar, Some(20.0), true, 0).is_none());
        {
            let mut book = book_ref.borrow_mut();
            book.record_stack(point(px(8.0), px(48.0)));
            for (id, y) in [(&a, 67.5_f32), (&b, 133.25), (&c, 211.75)] {
                book.record_slot(
                    id.clone(),
                    Bounds::new(point(px(8.0), px(y)), size(px(180.0), px(34.0))),
                );
            }
        }

        assert!(sample(&b, NavStyle::ExpandedSidebar, Some(20.0), true, 16).is_some());
        let mid = sample(&b, NavStyle::ExpandedSidebar, Some(20.0), true, 64);
        assert!(mid.is_some_and(|s| s.y > 25.0 && s.y < 95.0));

        // Switching NavStyle cancels active glides immediately.
        assert!(sample(&c, NavStyle::EditorialNav, Some(20.0), true, 80).is_none());
        assert!(sample(&a, NavStyle::FloatingGlassRail, None, true, 96).is_none());
        assert!(sample(&c, NavStyle::FloatingGlassRail, None, true, 112).is_some());
        let settled = (1..=80)
            .any(|s| sample(&c, NavStyle::FloatingGlassRail, None, true, 112 + s * 16).is_none());
        assert!(settled, "spring must settle back to native layout child");
        assert!(sample(&a, NavStyle::TonalNavRail, None, false, 2000).is_none());
    }

    #[test]
    fn bounds_book_handles_multiple_items_last_write_wins_missing_and_stack_reuse() {
        let [a, b, c, missing] = ["a", "b", "c", "missing"].map(SharedString::from);
        let rect = |x, y, w, h| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let mut book = NavBoundsBook::default();
        assert!(book.relative_slot(&a, None).is_none());

        book.record_stack(point(px(10.0), px(20.0)));
        book.record_slot(a.clone(), rect(12.0, 30.0, 100.0, 28.0));
        book.record_slot(b.clone(), rect(14.0, 64.0, 110.0, 30.0));
        book.record_slot(a.clone(), rect(16.0, 98.0, 120.0, 32.0));
        book.record_slot(c.clone(), rect(18.0, 134.0, 130.0, 34.0));

        assert_eq!(
            book.relative_slot(&a, None),
            Some(RelativeSlot {
                x: 6.0,
                y: 78.0,
                width: 120.0,
                height: 32.0,
            })
        );
        assert_eq!(
            book.relative_slot(&a, Some(20.0)),
            Some(RelativeSlot {
                x: 0.0,
                y: 84.0,
                width: PRECISION_BAR_WIDTH,
                height: 20.0,
            })
        );
        assert_eq!(
            book.relative_slot(&b, None),
            Some(RelativeSlot {
                x: 4.0,
                y: 44.0,
                width: 110.0,
                height: 30.0,
            })
        );
        assert_eq!(
            book.relative_slot(&c, None),
            Some(RelativeSlot {
                x: 8.0,
                y: 114.0,
                width: 130.0,
                height: 34.0,
            })
        );
        assert!(book.relative_slot(&missing, None).is_none());

        let prev_cap = book.slots.capacity();
        let prev_ptr = book.slots.as_ptr();
        assert!(prev_cap >= 4);

        book.record_stack(point(px(24.0), px(50.0)));
        assert!(book.slots.is_empty());
        assert_eq!(book.slots.capacity(), prev_cap);
        assert!(book.relative_slot(&a, None).is_none());
        assert!(book.relative_slot(&b, None).is_none());

        book.record_slot(b.clone(), rect(30.0, 82.0, 90.0, 26.0));
        assert_eq!(book.slots.capacity(), prev_cap);
        assert!(std::ptr::eq(book.slots.as_ptr(), prev_ptr));
        assert_eq!(
            book.relative_slot(&b, None),
            Some(RelativeSlot {
                x: 6.0,
                y: 32.0,
                width: 90.0,
                height: 26.0,
            })
        );
        assert!(book.relative_slot(&a, None).is_none());
        assert!(book.relative_slot(&c, None).is_none());
    }
}
