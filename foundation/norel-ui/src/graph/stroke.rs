//! Draw all wires with a single, fixed-size alpha tile. Pan, zoom and drag
//! only change sprite transforms. No screen coordinates enter a path cache key.
use super::geometry::Curve;
use crate::CanvasPoint as P;
use gpui_kit::{App, Bounds, Hsla, Pixels, TransformationMatrix, Window, point, px, size};

// Wide 128x8 tile keeps the 1-unit horizontal transparent margin below 0.65 device px
// for spans up to 160 device px, eliminating bilinear end-fade/port-bleed on straight wires.
const TILE_W: f32 = 128.;
const TILE_H: f32 = 8.;
const INNER_W: f32 = 126.;
const MAX_SPAN_DEV_PX: f32 = 160.;
const MASK: &[u8] = br##"<svg width="128" height="8" xmlns="http://www.w3.org/2000/svg">
<defs><linearGradient id="a" x1="0" y1="0" x2="0" y2="1">
<stop stop-opacity="0"/><stop offset=".25"/><stop offset=".75"/><stop offset="1" stop-opacity="0"/>
</linearGradient></defs><rect x="1" y="1" width="126" height="6" fill="url(#a)"/></svg>"##;

// Compact directional chevron anchored beside input ports at interactive zoom scales.
const ARROW: &[u8] = br##"<svg width="16" height="16" xmlns="http://www.w3.org/2000/svg">
<path d="M3 3 L13 8 L3 13 L5.6 8 Z" fill="#fff"/></svg>"##;

fn transform(a: P, b: P, width: f32) -> Option<TransformationMatrix> {
    let v = b - a;
    let len = v.length();
    if !len.is_finite() || len < 0.001 {
        return None;
    }
    let unit = v * len.recip();
    // Minimal overlap hides corner seams without heavy DirectWrite gamma knots at joins.
    let x = unit * ((len + width * 0.28) / INNER_W);
    let y = P::new(-unit.y, unit.x) * (width / 4.5);
    let origin = (a + b) * 0.5 - x * (TILE_W * 0.5) - y * (TILE_H * 0.5);
    Some(TransformationMatrix {
        rotation_scale: [[x.x, y.x], [x.y, y.y]],
        translation: [origin.x, origin.y],
    })
}

fn arrow_transform(tip: P, size_px: f32) -> TransformationMatrix {
    let s = size_px / 16.;
    TransformationMatrix {
        rotation_scale: [[s, 0.], [0., s]],
        translation: [tip.x - 13. * s, tip.y - 8. * s],
    }
}

#[derive(Clone, Copy)]
pub(super) struct Wire {
    pub curve: Curve,
    pub color: Hsla,
    pub width: f32,
    pub arrow: bool,
}

pub(super) fn paint(wire: Wire, zoom: f32, bounds: Bounds<Pixels>, w: &mut Window, cx: &App) {
    let Wire {
        curve,
        color,
        width,
        arrow,
    } = wire;
    let extent = P::new(bounds.size.width.into(), bounds.size.height.into());
    if !curve.visible(extent + P::new(width * 2., width * 2.)) {
        return;
    }
    let scale = w.scale_factor();
    let origin = P::new(bounds.origin.x.into(), bounds.origin.y.into());
    let depth = if zoom < 0.25 {
        2
    } else if zoom < 0.45 {
        3
    } else {
        5
    };
    // GPUI transforms the snapped sprite in device pixels, around the window origin.
    let tile = Bounds::new(
        point(px(0.), px(0.)),
        size(px(TILE_W / scale), px(TILE_H / scale)),
    );
    let mut paint_span = |a: P, b: P| {
        let da = (origin + a) * scale;
        let db = (origin + b) * scale;
        let parts = (((db - da).length() / MAX_SPAN_DEV_PX).ceil() as usize).clamp(1, 8);
        let step = (db - da) * (parts as f32).recip();
        for i in 0..parts {
            let p0 = da + step * i as f32;
            let p1 = if i + 1 == parts {
                db
            } else {
                da + step * (i + 1) as f32
            };
            if let Some(matrix) = transform(p0, p1, width * scale) {
                let _ = w.paint_svg(
                    tile,
                    "norel/wire-mask-v2.svg".into(),
                    Some(MASK),
                    matrix,
                    color,
                    cx,
                );
            }
        }
    };
    curve.segments_lod(depth, |a, b| {
        if a.x.max(b.x) < -width
            || a.y.max(b.y) < -width
            || a.x.min(b.x) > extent.x + width
            || a.y.min(b.y) > extent.y + width
        {
            return false;
        }
        paint_span(a, b);
        false
    });
    if arrow && zoom >= 0.45 {
        let tip_local = curve.0[3] - P::new(5.5 * zoom, 0.);
        if tip_local.x >= -12.
            && tip_local.x <= extent.x + 12.
            && tip_local.y >= -12.
            && tip_local.y <= extent.y + 12.
        {
            let arrow_tile = Bounds::new(
                point(px(0.), px(0.)),
                size(px(16. / scale), px(16. / scale)),
            );
            let tip = (origin + tip_local) * scale;
            let arrow_sz = (8.5 * zoom * scale).max(6. * scale);
            let _ = w.paint_svg(
                arrow_tile,
                "norel/wire-arrow-v1.svg".into(),
                Some(ARROW),
                arrow_transform(tip, arrow_sz),
                color,
                cx,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wire_tile_tracks_device_pixel_endpoints() {
        let a = P::new(-105.25, 22.75);
        for b in [
            P::new(40., 22.75),
            P::new(-105.25, -20.),
            P::new(200., 480.),
        ] {
            let Some(t) = transform(a, b, 2.) else {
                panic!("missing segment")
            };
            let [[xx, xy], [yx, yy]] = t.rotation_scale;
            let p = |x| {
                P::new(
                    xx * x + xy * (TILE_H * 0.5) + t.translation[0],
                    yx * x + yy * (TILE_H * 0.5) + t.translation[1],
                )
            };
            assert!((p(1.) - a).length() < 0.5 && (p(TILE_W - 1.) - b).length() < 0.5);
            assert!((p(TILE_W * 0.5) - (a + b) * 0.5).length() < 0.001);
        }
        assert!(transform(a, a, 2.).is_none());
    }
}
