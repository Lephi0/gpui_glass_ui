use crate::fonts::ui_font;
use crate::style::{GlassPalette, rgba_u8};
use gpui::{
    App, Bounds, CursorStyle, Element, ElementId, GlobalElementId, HitboxBehavior, IntoElement,
    LayoutId, MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce,
    SharedString, Style, Styled, Window, div, fill, point, px, relative, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// Stacked slider row with label left, value pill right, and an interactive draggable slider bar underneath.
#[derive(IntoElement)]
pub struct GlassSliderRow {
    id: ElementId,
    label: SharedString,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    suffix: SharedString,
    palette: GlassPalette,
    on_change: Option<Rc<dyn Fn(f32, &mut Window, &mut App)>>,
}

impl GlassSliderRow {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f32,
        min: f32,
        max: f32,
        step: f32,
        suffix: impl Into<SharedString>,
        palette: GlassPalette,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            min,
            max,
            step: step.max(0.01),
            suffix: suffix.into(),
            palette,
            on_change: None,
        }
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlassSliderRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let value_text = format!("{:.0}{}", self.value, self.suffix);

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .font(ui_font(false))
                            .text_size(px(12.5))
                            .text_color(p.primary_text)
                            .child(self.label),
                    )
                    .child(
                        div()
                            .px(px(7.0))
                            .py(px(2.0))
                            .rounded(px(6.0))
                            .bg(p.control_fill)
                            .border_1()
                            .border_color(p.card_stroke)
                            .font(ui_font(false))
                            .text_size(px(11.5))
                            .text_color(p.secondary_text)
                            .child(value_text),
                    ),
            )
            .child(SliderTrackElement {
                id: self.id,
                value: self.value,
                min: self.min,
                max: self.max,
                step: self.step,
                palette: p,
                on_change: self.on_change,
            })
    }
}

struct SliderTrackElement {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    palette: GlassPalette,
    on_change: Option<Rc<dyn Fn(f32, &mut Window, &mut App)>>,
}

fn value_from_pointer_x(x: Pixels, bounds: Bounds<Pixels>, min: f32, max: f32, step: f32) -> f32 {
    let pad = 7.0_f32;
    let usable_w = (f32::from(bounds.size.width) - pad * 2.0).max(1.0);
    let rel = ((f32::from(x) - f32::from(bounds.left()) - pad) / usable_w).clamp(0.0, 1.0);
    let raw = min + rel * (max - min);
    let snapped = ((raw - min) / step).round() * step + min;
    snapped.clamp(min, max)
}

impl Element for SliderTrackElement {
    type RequestLayoutState = ();
    type PrepaintState = Rc<Cell<bool>>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = px(20.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        rect: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        let hitbox = window.insert_hitbox(rect, HitboxBehavior::Normal);
        window.set_cursor_style(CursorStyle::PointingHand, &hitbox);
        window.with_optional_element_state(id, |prev_state, _| {
            let dragging = prev_state.flatten().unwrap_or_else(|| Rc::new(Cell::new(false)));
            (dragging.clone(), Some(dragging))
        })
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        rect: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        dragging: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let p = self.palette;
        let min = self.min;
        let max = self.max;
        let step = self.step;
        let range = (max - min).max(f32::EPSILON);
        let frac = ((self.value - min) / range).clamp(0.0, 1.0);

        let pad = 7.0_f32;
        let track_w = (f32::from(rect.size.width) - pad * 2.0).max(1.0);
        let track_y = rect.center().y - px(2.0);

        let track_bounds = Bounds::new(
            point(rect.left() + px(pad), track_y),
            size(px(track_w), px(4.0)),
        );
        let mut track_quad = fill(track_bounds, p.toggle_off_fill);
        track_quad.corner_radii = px(2.0).into();
        window.paint_quad(track_quad);

        let fill_w = (track_w * frac).max(2.0);
        let fill_bounds = Bounds::new(
            point(rect.left() + px(pad), track_y),
            size(px(fill_w), px(4.0)),
        );
        let mut fill_quad = fill(fill_bounds, p.accent_fill);
        fill_quad.corner_radii = px(2.0).into();
        window.paint_quad(fill_quad);

        let knob_cx = rect.left() + px(pad + track_w * frac);
        let knob_bounds = Bounds::new(
            point(knob_cx - px(7.0), rect.center().y - px(7.0)),
            size(px(14.0), px(14.0)),
        );
        let mut knob_quad = fill(knob_bounds, p.toggle_knob_fill);
        knob_quad.corner_radii = px(7.0).into();
        knob_quad.border_widths = px(1.0).into();
        knob_quad.border_color = rgba_u8(0, 0, 0, 48);
        window.paint_quad(knob_quad);

        if let Some(on_change) = self.on_change.clone() {
            let drag_down = dragging.clone();
            let handler_down = on_change.clone();
            window.on_mouse_event(move |ev: &gpui::MouseDownEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Bubble
                    && ev.button == MouseButton::Left
                    && rect.contains(&ev.position)
                {
                    drag_down.set(true);
                    let next = value_from_pointer_x(ev.position.x, rect, min, max, step);
                    handler_down(next, window, cx);
                }
            });

            let drag_move = dragging.clone();
            let handler_move = on_change;
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Bubble && drag_move.get() {
                    let next = value_from_pointer_x(ev.position.x, rect, min, max, step);
                    handler_move(next, window, cx);
                }
            });

            let drag_up = dragging.clone();
            window.on_mouse_event(move |ev: &MouseUpEvent, phase, _window, _cx| {
                if phase == gpui::DispatchPhase::Bubble && ev.button == MouseButton::Left {
                    drag_up.set(false);
                }
            });
        }
    }
}
