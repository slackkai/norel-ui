//! A bounded surface onto an unbounded world. Only the host owns the viewport.
mod overlay;
mod pointer;
mod viewport;
use crate::{active_design_preset, active_surface_bg, rgba_to_hsla};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, HitboxBehavior, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, Styled as _, Window, canvas, div, fill, point, px, size,
};
use norel_design::SurfaceLevel;
use std::rc::Rc;
pub use viewport::{CanvasInput, CanvasPoint, CanvasViewport};

type InputHandler = Rc<dyn Fn(&CanvasInput, &mut Window, &mut App)>;

/// Use in a bounded flex region. Place anchors in world coordinates and scale their contents
/// explicitly with viewport.scale(). Fixed children added via `.child(...)` block canvas input
/// across their entire bounding box; for full-viewport HUD containers, use `.decoration(...)`
/// and place `.occlude()` only on individual interactive HUD clusters.
#[derive(IntoElement)]
pub struct NorelCanvas {
    id: ElementId,
    viewport: CanvasViewport,
    children: Vec<AnyElement>,
    spacing: Option<f32>,
    input: Option<InputHandler>,
    gesture_active: Option<bool>,
}

impl NorelCanvas {
    pub fn new(id: impl Into<ElementId>, viewport: &CanvasViewport) -> Self {
        Self {
            id: id.into(),
            viewport: *viewport,
            children: vec![],
            spacing: Some(24.),
            input: None,
            gesture_active: None,
        }
    }

    /// Synchronize external gesture cancellation (such as keyboard Escape) with pointer capture.
    #[must_use]
    pub fn gesture_active(mut self, active: bool) -> Self {
        self.gesture_active = Some(active);
        self
    }

    #[must_use]
    pub fn on_input(
        mut self,
        handler: impl Fn(&CanvasInput, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.input = Some(Rc::new(handler));
        self
    }

    /// Set the base dot spacing in world units. A nonpositive value hides the grid.
    #[must_use]
    pub fn grid(mut self, spacing: f32) -> Self {
        self.spacing = (spacing.is_finite() && spacing > 0.).then_some(spacing);
        self
    }

    #[must_use]
    /// Paint a passive layer which allows background input. Regular children block input within their bounds.
    pub fn decoration(mut self, content: impl IntoElement) -> Self {
        self.children.push(content.into_any_element());
        self
    }

    #[must_use]
    /// Place a world-space layer. Use an occluding container around interactive controls.
    pub fn place(self, world: CanvasPoint, content: impl IntoElement) -> Self {
        let screen = self.viewport.to_screen(world);
        self.decoration(
            div()
                .absolute()
                .left(px(screen.x))
                .top(px(screen.y))
                .child(content),
        )
    }
}

impl ParentElement for NorelCanvas {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(
            elements
                .into_iter()
                .map(|child| overlay::Overlay(child).into_any_element()),
        );
    }
}

impl RenderOnce for NorelCanvas {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let viewport = self.viewport;
        let input = self
            .input
            .map(|handler| (pointer::Pointer::get(self.id.clone(), window, cx), handler));
        if let (Some(false), Some((pointer, _))) = (self.gesture_active, &input) {
            pointer.clear_active();
        }
        let measure = input.clone();
        let spacing = self.spacing;
        let dot = rgba_to_hsla(active_design_preset(cx).style.colors.outline).alpha(0.46);
        let grid = canvas(
            move |bounds, w, cx| {
                let (pointer, handler) = measure?;
                pointer.measure(bounds.origin);
                let size = CanvasPoint::new(bounds.size.width.into(), bounds.size.height.into());
                if size != viewport.size() {
                    w.defer(cx, move |w, cx| handler(&CanvasInput::Resize(size), w, cx));
                }
                Some(w.insert_hitbox(bounds, HitboxBehavior::Normal))
            },
            move |bounds, hit, w, _| {
                if let (Some((pointer, handler)), Some(hit)) = (input, hit) {
                    pointer.listen(hit, handler, w);
                }
                let Some(spacing) = spacing else { return };
                let size_px = CanvasPoint::new(bounds.size.width.into(), bounds.size.height.into());
                if !size_px.x.is_finite() || !size_px.y.is_finite() {
                    return;
                }
                let step = viewport.grid_step(spacing, size_px);
                let scale = w.scale_factor().max(0.5);
                let dot_px = (1.5 * scale).round().max(1.) / scale;
                let dot_size = size(px(dot_px), px(dot_px));
                let snap = |v: f32| (v * scale).round() / scale;
                let start = viewport.offset();
                let mut x = start.x.rem_euclid(step);
                let ox = f32::from(bounds.origin.x);
                let oy = f32::from(bounds.origin.y);
                while x < size_px.x {
                    let sx = px(snap(ox + x));
                    let mut y = start.y.rem_euclid(step);
                    while y < size_px.y {
                        let origin = point(sx, px(snap(oy + y)));
                        w.paint_quad(fill(Bounds::new(origin, dot_size), dot));
                        y += step;
                    }
                    x += step;
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full();

        div()
            .id(self.id)
            .relative()
            .size_full()
            .min_w(px(0.))
            .min_h(px(0.))
            .overflow_hidden()
            .bg(rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx)))
            .child(grid)
            .children(self.children)
    }
}
