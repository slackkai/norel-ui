use super::{
    GraphNode, GraphSelection, NorelNodeEditor,
    geometry::{self, Curve, HEADER, PAD, Port, ROW, WIDTH},
    interaction::Gesture,
};
use crate::a11y_focus::{FocusRingPlacement, focus_ring_box_shadows, is_keyboard_focused};
use crate::surface::paint_surface_container;
use crate::surface_style::{BorderKind, SurfaceRequest, SurfaceVisual, resolve_surface_visual};
use crate::{
    CanvasPoint as P, NorelCanvas, active_backdrop_status, active_design_preset, rgba_to_hsla,
};
use gpui_kit::{
    App, BoxShadow, Context, Div, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _, Window, canvas,
    div, prelude::FluentBuilder as _, px,
};
use norel_design::{
    SurfaceLevel,
    spec::{BorderStyle, CardStyle},
};

struct Ink {
    fg: Hsla,
    muted: Hsla,
    panel: Hsla,
    primary: Hsla,
    border: Hsla,
    line: Hsla,
    card: SurfaceVisual,
    border_style: BorderStyle,
    hard_offset: bool,
    focus_shadows: Vec<BoxShadow>,
    label: f32,
    body: f32,
}
impl Ink {
    fn new(cx: &App, zoom: f32) -> Self {
        let preset = active_design_preset(cx);
        let st = preset.style;
        let mut card = resolve_surface_visual(
            &st,
            &preset.feedback,
            SurfaceRequest::scoped_box(
                SurfaceLevel::Default,
                true,
                Default::default(),
                active_backdrop_status(cx).0,
            ),
        );
        // Clamp card radius so bottom active port rings never undercut rounded corners.
        card.radius = card.radius.min(10.) * zoom;
        let c = &st.colors;
        if zoom < 0.42 {
            // At overview scale a full-size blur or offset obscures neighboring ports.
            card.shadows.clear();
            card.specular_rim_color = None;
            card.bottom_bevel_color = None;
            if card.border_kind == BorderKind::None {
                card.border_kind = BorderKind::Full1;
                card.border_color = rgba_to_hsla(c.outline_variant);
            }
        } else if zoom < 1. {
            for shadow in &mut card.shadows {
                shadow.offset.x *= zoom;
                shadow.offset.y *= zoom;
                shadow.blur_radius *= zoom;
                shadow.spread_radius *= zoom;
            }
        }
        Self {
            fg: rgba_to_hsla(c.on_surface),
            muted: rgba_to_hsla(c.on_surface_muted),
            primary: rgba_to_hsla(c.primary),
            border: rgba_to_hsla(c.outline_variant),
            line: rgba_to_hsla(c.outline),
            // Keep hollow input port cores opaque so wires never bleed through under Atmosphere.
            panel: rgba_to_hsla(card.bg.with_alpha(255)),
            card,
            border_style: st.border_style,
            hard_offset: st.card_style == CardStyle::HardOffsetCard,
            focus_shadows: focus_ring_box_shadows(&st, &preset.feedback, FocusRingPlacement::Inset),
            label: st.typography.caption_px,
            body: st.typography.body_px,
        }
    }
}

impl NorelNodeEditor {
    fn curves(&self, ink: &Ink) -> impl IntoElement + use<> {
        let view = self.viewport();
        let zoom = view.scale();
        let cull = view.size().x > 0. && view.size().y > 0.;
        let mut paths = Vec::new();
        for e in self.document().links() {
            let Some(curve) =
                geometry::link_curve(e, self.document(), &view, |n| self.board.position(n))
            else {
                continue;
            };
            let (color, width) = match self.selection() {
                Some(GraphSelection::Link(link)) if link == e => (ink.primary, 3.5),
                Some(GraphSelection::Node(id)) if e.touches(*id) => (ink.primary, 2.35),
                _ => (ink.line, 1.65),
            };
            if cull && !curve.visible(view.size() + P::new(width * 2. + 16., width * 2. + 16.)) {
                continue;
            }
            paths.push(super::stroke::Wire {
                curve,
                color,
                width,
                arrow: true,
            });
        }
        if let Some(Gesture::Wire { port, at }) = &self.board.gesture
            && let Some(n) = self.document().node(port.id)
        {
            let anchor = view.to_screen(port.anchor(n.position));
            paths.push(super::stroke::Wire {
                curve: if port.output {
                    Curve::new(anchor, *at, zoom)
                } else {
                    Curve::new(*at, anchor, zoom)
                },
                color: ink.primary,
                width: 2.4,
                arrow: false,
            });
        }
        canvas(
            |_, _, _| (),
            move |bounds, _, w, cx| {
                for wire in paths {
                    super::stroke::paint(wire, zoom, bounds, w, cx);
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }

    fn node_view(
        &self,
        n: &GraphNode,
        ink: &Ink,
        w: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let z = self.viewport().scale();
        let selected = self.selection() == Some(&GraphSelection::Node(n.id));
        let edge = if selected { ink.primary } else { ink.border };
        // The frame is an absolute sibling. Its border, bevel and shadow never
        // participate in layout, port placement, hit testing or drag coordinates.
        let mut card = ink.card.clone();
        if selected {
            card.border_kind = BorderKind::Full2;
            card.border_color = ink.primary;
            if ink.hard_offset {
                for shadow in &mut card.shadows {
                    shadow.color = ink.primary;
                }
            }
        }
        let (side_inset, top_inset, bottom_inset) = node_insets(&card);
        let header_radius = (card.radius - side_inset.max(top_inset)).max(0.);
        let size = geometry::extent(n, self.board.body);
        let header = div()
            .absolute()
            .left(px(side_inset))
            .top(px(top_inset))
            .right(px(side_inset))
            .h(px((HEADER * z - top_inset).max(0.)))
            .rounded_t(px(header_radius))
            .bg(ink.primary.alpha(if selected { 0.16 } else { 0.06 }))
            .border_b_1()
            .border_color(edge)
            .when(ink.body * z >= 5.0, |el| {
                el.flex()
                    .items_center()
                    .gap(px(8. * z))
                    .px(px(13. * z))
                    .child(
                        div()
                            .flex_none()
                            .size(px(7. * z))
                            .rounded_full()
                            .bg(ink.primary),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(ink.body * z))
                            .child(n.title.clone()),
                    )
            });
        let mut root = div()
            .id(("graph-node", n.id))
            .relative()
            .w(px(size.x * z))
            .h(px(size.y * z))
            .role(Role::Group)
            .aria_label(n.title.clone())
            .aria_selected(selected)
            .text_color(ink.fg)
            .cursor_pointer()
            .child(
                paint_surface_container(card, ink.fg, false, Default::default(), Vec::new())
                    .absolute()
                    .inset_0(),
            )
            .child(header);
        if z >= 0.22 {
            for output in [false, true] {
                let ports = if output { &n.outputs } else { &n.inputs };
                for (index, label) in ports.iter().enumerate() {
                    let port = Port {
                        id: n.id,
                        output,
                        index,
                    };
                    let active =
                        matches!(&self.board.gesture,Some(Gesture::Wire{port:p,..}) if *p==port);
                    root = root.child(port_view(port, label, z, ink, active));
                }
            }
        }
        if let Some(render) = &self.body
            && self.board.body > 0.
            && z >= 0.4
        {
            // Keep passive body slots transparent to canvas drag/wheel hit-testing;
            // interactive widgets placed inside may call `.occlude()` themselves.
            root = root.child(
                div()
                    .absolute()
                    .left(px(side_inset))
                    .right(px(side_inset))
                    .bottom(px(bottom_inset))
                    .h(px((self.board.body * z - bottom_inset).max(0.)))
                    .overflow_hidden()
                    .child(render(n, z, w, cx)),
            );
        }
        root
    }
}

fn node_insets(card: &SurfaceVisual) -> (f32, f32, f32) {
    let side = match card.border_kind {
        BorderKind::None | BorderKind::TopBottomOnly => 0.,
        BorderKind::Full1 => 1.,
        BorderKind::Full2 => 2.,
    };
    let top_base = match card.border_kind {
        BorderKind::None => 0.,
        BorderKind::Full1 | BorderKind::TopBottomOnly => 1.,
        BorderKind::Full2 => 2.,
    };
    let top = top_base
        + if card.specular_rim_color.is_some() {
            1.
        } else {
            0.
        };
    let bottom = top_base
        + if card.bottom_bevel_color.is_some() {
            1.
        } else {
            0.
        };
    (side, top, bottom)
}

fn port_view(port: Port, label: &str, z: f32, ink: &Ink, active: bool) -> Div {
    let p = port.anchor(P::ZERO);
    let fg = if port.output || active {
        ink.primary
    } else {
        ink.muted
    };
    let radius = if active { 6. } else { 4.5 };
    let dot = |left: f32, top: f32| {
        div()
            .absolute()
            .left(px(left * z))
            .top(px(top * z))
            .size(px(radius * 2. * z))
            .rounded_full()
            .border(px((1.6 * z).max(1.)))
            .border_color(fg)
            .bg(if port.output || active { fg } else { ink.panel })
    };
    if z < 0.42 {
        return dot(p.x - radius, p.y - radius);
    }
    let x = if port.output { WIDTH * 0.5 } else { 0. };
    let mut row = div()
        .absolute()
        .left(px(x * z))
        .top(px((HEADER + PAD + ROW * port.index as f32) * z))
        .w(px(WIDTH * z * 0.5))
        .h(px(ROW * z))
        .text_color(fg)
        .flex()
        .items_center()
        .px(px(13. * z))
        .text_size(px(ink.label * z));
    if port.output {
        row = row.justify_end();
    }
    row.child(div().min_w(px(0.)).truncate().child(label.to_owned()))
        .child(dot(p.x - x - radius, ROW * 0.5 - radius))
}

impl Render for NorelNodeEditor {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.viewport();
        let ink = Ink::new(cx, view.scale());
        let gesture_active = self.board.gesture.is_some() || self.board.view.dragging();
        let mut layer = NorelCanvas::new("graph-canvas", &view)
            .grid(if self.board.snap > 0. {
                self.board.snap
            } else {
                24.
            })
            .gesture_active(gesture_active)
            .on_input(cx.listener(|this, event, w, cx| this.handle_input(*event, w, cx)))
            .decoration(self.curves(&ink));
        let mut front = None;
        let margin = if ink.card.shadows.is_empty() {
            10.
        } else {
            (24. / view.scale()).max(10.)
        };
        let pad = P::new(margin, margin);
        for n in self.document().nodes() {
            let pos = self.board.position(n);
            if !view.intersects(pos - pad, geometry::extent(n, self.board.body) + pad * 2.) {
                continue;
            }
            if self.selection() == Some(&GraphSelection::Node(n.id)) {
                front = Some((pos, n));
            } else {
                layer = layer.place(pos, self.node_view(n, &ink, w, cx));
            }
        }
        if let Some((pos, n)) = front {
            layer = layer.place(pos, self.node_view(n, &ink, w, cx));
        }
        let kb_focused = is_keyboard_focused(&self.focus, w);
        let border_color = if kb_focused {
            ink.primary
        } else if matches!(
            ink.border_style,
            BorderStyle::BoldInk | BorderStyle::BeveledChassis
        ) {
            ink.line
        } else {
            ink.border
        };
        div()
            .id("node-editor")
            .size_full()
            .min_h(px(0.))
            .min_w(px(0.))
            .when(ink.border_style == BorderStyle::BoldInk, |el| {
                el.border_2().border_color(border_color)
            })
            .when(
                ink.border_style != BorderStyle::BoldInk
                    && (ink.border_style != BorderStyle::None || kb_focused),
                |el| el.border_1().border_color(border_color),
            )
            .when(kb_focused && !ink.focus_shadows.is_empty(), |el| {
                el.shadow(ink.focus_shadows)
            })
            .role(Role::Group)
            .aria_label("Node editor")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .child(layer)
    }
}
