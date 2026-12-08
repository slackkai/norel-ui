//! Transition-only horizontal `(x, width)` spring glide engine shared by
//! [`crate::segmented::NorelSegmentedControl`] and [`crate::tabs::NorelTabs`].

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::{
    App, Bounds, ElementId, IntoElement, SharedString, SpringState, Styled as _, Window, canvas,
    point, px, size,
};
use norel_design::spec::SpringSpec;

pub(crate) use crate::nav_rail_motion::{
    NavBoundsBook, RelativeSlot, request_glide_frame, stack_bounds_observer,
};
use crate::switch_physics::spring_config_from_spec;

const SAME_ROW_Y_EPS_PX: f32 = 2.0;

const fn ss(position: f32, velocity: f32) -> SpringState {
    SpringState { position, velocity }
}

#[derive(Clone, Copy, Debug)]
struct ActiveHorizontalGlide {
    x: SpringState,
    w: SpringState,
    dst: RelativeSlot,
    last_tick: Instant,
}

impl ActiveHorizontalGlide {
    fn step(&mut self, now: Instant, spec: SpringSpec) -> bool {
        let dt = now
            .saturating_duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.0, 0.05);
        self.last_tick = now;
        let eps = spec.epsilon.max(0.25);
        let cfg = spring_config_from_spec(SpringSpec::new(
            spec.response_ms.max(40),
            spec.damping_ratio.clamp(0.45, 2.0),
            eps,
        ));
        let (nx, nw) = (
            cfg.step(self.x, self.dst.x, dt),
            cfg.step(self.w, self.dst.width, dt),
        );
        let ve = eps * 6.0;
        let done = !nx.position.is_finite()
            || !nw.position.is_finite()
            || ((nx.position - self.dst.x).abs() <= eps
                && nx.velocity.abs() <= ve
                && (nw.position - self.dst.width).abs() <= eps
                && nw.velocity.abs() <= ve);
        (self.x, self.w) = if done {
            (ss(self.dst.x, 0.0), ss(self.dst.width, 0.0))
        } else {
            (nx, ss(nw.position.max(0.0), nw.velocity))
        };
        done
    }

    const fn rect(&self) -> RelativeSlot {
        let d = self.dst;
        RelativeSlot {
            x: self.x.position,
            y: d.y,
            width: self.w.position,
            height: d.height,
        }
    }
}

#[derive(Default)]
pub(crate) struct HorizontalIndicatorMotion {
    pub book: Rc<RefCell<NavBoundsBook>>,
    last_selected: Option<SharedString>,
    last_layout_key: Option<u64>,
    glide: Option<ActiveHorizontalGlide>,
}

impl HorizontalIndicatorMotion {
    pub(crate) fn sync_and_sample(
        &mut self,
        selected: &SharedString,
        layout_key: u64,
        allow: bool,
        spec: SpringSpec,
        now: Instant,
    ) -> Option<RelativeSlot> {
        if self.last_layout_key != Some(layout_key) || !allow {
            (self.last_layout_key, self.last_selected, self.glide) =
                (Some(layout_key), Some(selected.clone()), None);
            return None;
        }
        if let Some(prev) = self.last_selected.replace(selected.clone())
            && prev != *selected
        {
            self.begin_or_retarget(&prev, selected, now);
        }
        let g = self.glide.as_mut()?;
        let Some(dst) = self
            .book
            .borrow()
            .relative_slot(selected, None)
            .filter(|d| (d.y - g.dst.y).abs() < SAME_ROW_Y_EPS_PX)
        else {
            self.glide = None;
            return None;
        };
        g.dst = dst;
        if g.step(now, spec) {
            self.glide = None;
            return None;
        }
        Some(g.rect())
    }

    fn begin_or_retarget(&mut self, prev: &SharedString, selected: &SharedString, now: Instant) {
        let bk = self.book.borrow();
        let dst = bk.relative_slot(selected, None);
        let from = self
            .glide
            .map(|g| (g.rect(), g.x.velocity, g.w.velocity))
            .or_else(|| bk.relative_slot(prev, None).map(|r| (r, 0.0, 0.0)));
        drop(bk);
        self.glide = dst.zip(from).and_then(|(dst, (src, vx, vw))| {
            let ok = (src.y - dst.y).abs() < SAME_ROW_Y_EPS_PX
                && ((dst.x - src.x).abs() > 0.5 || (dst.width - src.width).abs() > 0.5);
            ok.then_some(ActiveHorizontalGlide {
                x: ss(src.x, vx),
                w: ss(src.width, vw),
                dst,
                last_tick: now,
            })
        });
    }
}

pub(crate) fn sample_horizontal_glide(
    id: &ElementId,
    selected: &SharedString,
    layout_key: u64,
    spec: SpringSpec,
    window: &mut Window,
    cx: &mut App,
) -> (Rc<RefCell<NavBoundsBook>>, Option<RelativeSlot>) {
    let ent = window.use_keyed_state((id.clone(), "h-indicator-glide"), cx, |_, _| {
        HorizontalIndicatorMotion::default()
    });
    let (now, allow) = (
        cx.background_executor().now(),
        !cx.reduce_motion() && window.is_window_active(),
    );
    ent.update(cx, |m, _| {
        (
            Rc::clone(&m.book),
            m.sync_and_sample(selected, layout_key, allow, spec, now),
        )
    })
}

/// Passive slot observer expanding padding-box bounds outward by `(border_all, border_bottom)`.
pub(crate) fn item_bounds_observer(
    book: Rc<RefCell<NavBoundsBook>>,
    key: SharedString,
    b_all: f32,
    b_bot: f32,
) -> impl IntoElement {
    canvas(
        move |b, _, _| {
            let (ba, bb) = (px(b_all), px(b_all * 2.0 + b_bot));
            let rect = Bounds::new(
                point(b.origin.x - ba, b.origin.y - ba),
                size(b.size.width + ba * 2.0, b.size.height + bb),
            );
            book.borrow_mut().record_slot(key.clone(), rect);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn glides_same_row_snaps_cross_row_and_skips_unmatched_keys() {
        let mut m = HorizontalIndicatorMotion::default();
        let (spec, t0) = (SpringSpec::new(200, 0.92, 0.5), Instant::now());
        let [a, b, w, empty] = ["a", "b", "w", ""].map(SharedString::from);
        let mk = |x, y, wd| Bounds::new(point(px(x), px(y)), size(px(wd), px(28.0)));
        assert!(m.sync_and_sample(&a, 1, true, spec, t0).is_none());
        {
            let mut bk = m.book.borrow_mut();
            bk.record_stack(point(px(10.0), px(20.0)));
            bk.record_slot(a.clone(), mk(12.0, 22.0, 60.0));
            bk.record_slot(b.clone(), mk(76.0, 22.0, 90.0));
            bk.record_slot(w.clone(), mk(12.0, 56.0, 80.0));
        }
        let mut s = |k: &SharedString, ms| {
            m.sync_and_sample(k, 1, true, spec, t0 + Duration::from_millis(ms))
        };
        assert!(s(&b, 16).is_some());
        assert!(s(&b, 64).is_some_and(|r| r.x > 4.0 && r.x < 66.0 && r.width > 62.0));
        assert!((5..=90).any(|i| s(&b, i * 16).is_none()));
        assert!(s(&w, 2000).is_none() && s(&empty, 3000).is_none() && s(&a, 4000).is_none());
    }
}
