use crate::components::button::{GlassButton, make_glass_tooltip};
use crate::components::text_input::GlassTextInput;
use crate::fonts::ui_font;
use crate::style::{GlassPalette, rgb_u8, rgba_u8};
use gpui::{
    App, Bounds, Corners, CursorStyle, DispatchPhase, Element, ElementId, Entity, GlobalElementId,
    HitboxBehavior, InteractiveElement, IntoElement, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Style, Styled, Window, div, fill, linear_color_stop,
    linear_gradient, point, prelude::FluentBuilder as _, px, relative, size, transparent_black,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Curated dark and light glass tint presets shown as quick-pick swatches in `GlassColorPicker`.
pub const DEFAULT_GLASS_COLOR_SWATCHES: [([u8; 3], &str); 12] = [
    ([20, 22, 28], "Midnight"),
    ([15, 23, 38], "Deep Navy"),
    ([18, 30, 28], "Forest"),
    ([32, 20, 38], "Plum"),
    ([34, 24, 20], "Espresso"),
    ([28, 32, 38], "Graphite"),
    ([240, 244, 250], "Frost"),
    ([248, 243, 232], "Warm Paper"),
    ([232, 242, 252], "Sky Mist"),
    ([234, 245, 238], "Sage"),
    ([248, 236, 242], "Blush"),
    ([242, 238, 252], "Lavender"),
];

/// Converts an sRGB `[r, g, b]` triple into normalized `(hue, saturation, value)` in `0.0..=1.0`.
pub fn rgb_to_hsv(rgb: [u8; 3]) -> (f32, f32, f32) {
    let r = f32::from(rgb[0]) / 255.0;
    let g = f32::from(rgb[1]) / 255.0;
    let b = f32::from(rgb[2]) / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() <= 1e-6 {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };

    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    (h.clamp(0.0, 1.0), s.clamp(0.0, 1.0), max.clamp(0.0, 1.0))
}

/// Converts normalized `(hue, saturation, value)` in `0.0..=1.0` into an sRGB `[r, g, b]` triple.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = if h >= 1.0 {
        0.0
    } else {
        h.rem_euclid(1.0)
    };
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);

    let sector = h * 6.0;
    let i = sector.floor() as i32;
    let f = sector - (i as f32);
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));

    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };

    [
        (r * 255.0).round().clamp(0.0, 255.0) as u8,
        (g * 255.0).round().clamp(0.0, 255.0) as u8,
        (b * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

/// Formats `[r, g, b]` as an uppercase `#RRGGBB` hex string.
pub fn format_hex_rgb(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

/// Parses a `#RRGGBB`, `RRGGBB`, `#RGB`, or `RGB` hex color string into `[r, g, b]`.
pub fn parse_hex_rgb(raw: &str) -> Option<[u8; 3]> {
    let trimmed = raw.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some([r, g, b])
        }
        3 => {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some([r, g, b])
        }
        _ => None,
    }
}

/// Reusable interactive HSV color picker widget with 2D Saturation/Value square, Hue spectrum bar,
/// optional hex input, optional reset button, and curated swatch presets.
#[derive(IntoElement)]
pub struct GlassColorPicker {
    id: ElementId,
    color: [u8; 3],
    palette: GlassPalette,
    label: Option<SharedString>,
    subtitle: Option<SharedString>,
    swatches: Vec<([u8; 3], SharedString)>,
    show_swatches: bool,
    sv_height: f32,
    hex_input: Option<Entity<GlassTextInput>>,
    reset_label: Option<SharedString>,
    on_change: Option<Rc<dyn Fn([u8; 3], &mut Window, &mut App)>>,
    on_reset: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl GlassColorPicker {
    pub fn new(id: impl Into<ElementId>, color: [u8; 3], palette: GlassPalette) -> Self {
        Self {
            id: id.into(),
            color,
            palette,
            label: None,
            subtitle: None,
            swatches: DEFAULT_GLASS_COLOR_SWATCHES
                .iter()
                .map(|&(rgb, name)| (rgb, SharedString::from(name)))
                .collect(),
            show_swatches: true,
            sv_height: 118.0,
            hex_input: None,
            reset_label: None,
            on_change: None,
            on_reset: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn swatches(mut self, swatches: Vec<([u8; 3], impl Into<SharedString>)>) -> Self {
        self.swatches = swatches
            .into_iter()
            .map(|(rgb, name)| (rgb, name.into()))
            .collect();
        self
    }

    pub fn show_swatches(mut self, show: bool) -> Self {
        self.show_swatches = show;
        self
    }

    pub fn sv_height(mut self, height: f32) -> Self {
        self.sv_height = height.max(64.0);
        self
    }

    pub fn hex_input(mut self, input: Entity<GlassTextInput>) -> Self {
        self.hex_input = Some(input);
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn([u8; 3], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    pub fn on_reset(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.reset_label = Some(label.into());
        self.on_reset = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlassColorPicker {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let color = self.color;
        let base_id = self.id;
        let on_change = self.on_change;
        let preview_color = rgb_u8(color[0], color[1], color[2]);

        let header_left = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .size(px(24.0))
                    .flex_shrink_0()
                    .rounded(px(6.0))
                    .bg(preview_color)
                    .border_1()
                    .border_color(p.control_stroke),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .when_some(self.label, |el, lbl| {
                        el.child(
                            div()
                                .font(ui_font(false))
                                .text_size(px(12.5))
                                .text_color(p.primary_text)
                                .child(lbl),
                        )
                    })
                    .when_some(self.subtitle, |el, sub| {
                        el.child(
                            div()
                                .font(ui_font(false))
                                .text_size(px(10.5))
                                .text_color(p.muted_text)
                                .child(sub),
                        )
                    }),
            );

        let hex_badge: gpui::AnyElement = if let Some(input) = self.hex_input {
            div().w(px(86.0)).flex_shrink_0().child(input).into_any_element()
        } else {
            div()
                .px(px(7.0))
                .py(px(3.0))
                .rounded(px(6.0))
                .bg(p.control_fill)
                .border_1()
                .border_color(p.card_stroke)
                .font(ui_font(false))
                .text_size(px(11.5))
                .text_color(p.secondary_text)
                .child(format_hex_rgb(color))
                .into_any_element()
        };

        let reset_btn = match (self.reset_label, self.on_reset) {
            (Some(label), Some(handler)) => Some(
                GlassButton::new((base_id.clone(), "reset"), label, p)
                    .small()
                    .on_click(move |_, window, cx| handler(window, cx)),
            ),
            _ => None,
        };

        let header = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(header_left)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .flex_shrink_0()
                    .child(hex_badge)
                    .when_some(reset_btn, |el, btn| el.child(btn)),
            );

        let swatches_row = (self.show_swatches && !self.swatches.is_empty()).then(|| {
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .gap(px(5.0))
                .children(self.swatches.into_iter().enumerate().map(|(idx, (sw_rgb, name))| {
                    let selected = sw_rgb == color;
                    let on_change = on_change.clone();
                    let border_col = if selected {
                        p.accent_fill
                    } else {
                        p.control_stroke
                    };
                    div()
                        .id((base_id.clone(), format!("swatch_{idx}")))
                        .size(px(22.0))
                        .rounded(px(6.0))
                        .bg(rgb_u8(sw_rgb[0], sw_rgb[1], sw_rgb[2]))
                        .border_1()
                        .border_color(border_col)
                        .cursor_pointer()
                        .hover(move |s| s.border_color(p.accent_fill))
                        .tooltip(make_glass_tooltip(
                            SharedString::from(format!("{name} ({})", format_hex_rgb(sw_rgb))),
                            p,
                        ))
                        .when_some(on_change, |el, handler| {
                            el.on_click(move |_, window, cx| handler(sw_rgb, window, cx))
                        })
                }))
        });

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(header)
            .child(ColorPickerCanvasElement {
                id: (base_id, "canvas").into(),
                color,
                sv_height: self.sv_height,
                palette: p,
                on_change,
            })
            .when_some(swatches_row, |el, row| el.child(row))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragTarget {
    None,
    SvSquare,
    HueBar,
}

#[derive(Debug, Clone, Copy)]
struct ColorPickerState {
    last_rgb: [u8; 3],
    hue: f32,
    sat: f32,
    val: f32,
    drag_target: DragTarget,
}

impl ColorPickerState {
    fn from_rgb(rgb: [u8; 3]) -> Self {
        let (hue, sat, val) = rgb_to_hsv(rgb);
        Self {
            last_rgb: rgb,
            hue,
            sat,
            val,
            drag_target: DragTarget::None,
        }
    }

    fn sync_external_rgb(&mut self, rgb: [u8; 3]) {
        if self.last_rgb != rgb {
            let (nh, ns, nv) = rgb_to_hsv(rgb);
            if ns > 0.0 && nv > 0.0 {
                self.hue = nh;
            }
            self.sat = ns;
            self.val = nv;
            self.last_rgb = rgb;
        }
    }
}

struct ColorPickerCanvasElement {
    id: ElementId,
    color: [u8; 3],
    sv_height: f32,
    palette: GlassPalette,
    on_change: Option<Rc<dyn Fn([u8; 3], &mut Window, &mut App)>>,
}

const HUE_GAP: f32 = 10.0;
const HUE_HIT_HEIGHT: f32 = 18.0;
const HUE_BAR_HEIGHT: f32 = 14.0;
const HUE_BAR_PAD: f32 = 7.0;

fn sv_from_point(pt_x: Pixels, pt_y: Pixels, sv_rect: Bounds<Pixels>) -> (f32, f32) {
    let w = f32::from(sv_rect.size.width).max(1.0);
    let h = f32::from(sv_rect.size.height).max(1.0);
    let sat = ((f32::from(pt_x) - f32::from(sv_rect.left())) / w).clamp(0.0, 1.0);
    let val = (1.0 - (f32::from(pt_y) - f32::from(sv_rect.top())) / h).clamp(0.0, 1.0);
    (sat, val)
}

fn hue_from_point(pt_x: Pixels, hue_bar_rect: Bounds<Pixels>) -> f32 {
    let usable_w = (f32::from(hue_bar_rect.size.width) - HUE_BAR_PAD * 2.0).max(1.0);
    ((f32::from(pt_x) - f32::from(hue_bar_rect.left()) - HUE_BAR_PAD) / usable_w).clamp(0.0, 1.0)
}

impl Element for ColorPickerCanvasElement {
    type RequestLayoutState = ();
    type PrepaintState = Rc<RefCell<ColorPickerState>>;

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
        style.size.height = px(self.sv_height + HUE_GAP + HUE_HIT_HEIGHT).into();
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

        let rgb = self.color;
        window.with_optional_element_state(id, |prev_state, _| {
            let state = prev_state
                .flatten()
                .unwrap_or_else(|| Rc::new(RefCell::new(ColorPickerState::from_rgb(rgb))));
            state.borrow_mut().sync_external_rgb(rgb);
            (state.clone(), Some(state))
        })
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        rect: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        state: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let p = self.palette;
        let snapshot = *state.borrow();
        let sv_rect = Bounds::new(rect.origin, size(rect.size.width, px(self.sv_height)));
        let hue_hit_rect = Bounds::new(
            point(rect.left(), rect.top() + px(self.sv_height + HUE_GAP)),
            size(rect.size.width, px(HUE_HIT_HEIGHT)),
        );
        let hue_bar_rect = Bounds::new(
            point(
                hue_hit_rect.left(),
                hue_hit_rect.center().y - px(HUE_BAR_HEIGHT * 0.5),
            ),
            size(hue_hit_rect.size.width, px(HUE_BAR_HEIGHT)),
        );

        let [hr, hg, hb] = hsv_to_rgb(snapshot.hue, 1.0, 1.0);
        let pure_hue = rgb_u8(hr, hg, hb);

        // 2D Saturation-Value square: horizontal White -> Pure Hue, then vertical Transparent -> Black.
        let mut sat_quad = fill(
            sv_rect,
            linear_gradient(
                90.0,
                linear_color_stop(rgb_u8(255, 255, 255), 0.0),
                linear_color_stop(pure_hue, 1.0),
            ),
        );
        sat_quad.corner_radii = px(8.0).into();
        window.paint_quad(sat_quad);

        let mut val_quad = fill(
            sv_rect,
            linear_gradient(
                180.0,
                linear_color_stop(rgba_u8(0, 0, 0, 0), 0.0),
                linear_color_stop(rgba_u8(0, 0, 0, 255), 1.0),
            ),
        );
        val_quad.corner_radii = px(8.0).into();
        val_quad.border_widths = px(1.0).into();
        val_quad.border_color = p.control_stroke;
        window.paint_quad(val_quad);

        // Reticle inside the SV square.
        let ret_x = sv_rect.left() + sv_rect.size.width * snapshot.sat;
        let ret_y = sv_rect.top() + sv_rect.size.height * (1.0 - snapshot.val);
        let [sr, sg, sb] = self.color;

        let mut halo_quad = fill(
            Bounds::new(point(ret_x - px(7.5), ret_y - px(7.5)), size(px(15.0), px(15.0))),
            rgba_u8(0, 0, 0, 110),
        );
        halo_quad.corner_radii = px(7.5).into();
        window.paint_quad(halo_quad);

        let mut reticle_quad = fill(
            Bounds::new(point(ret_x - px(6.0), ret_y - px(6.0)), size(px(12.0), px(12.0))),
            rgb_u8(sr, sg, sb),
        );
        reticle_quad.corner_radii = px(6.0).into();
        reticle_quad.border_widths = px(2.0).into();
        reticle_quad.border_color = rgb_u8(255, 255, 255);
        window.paint_quad(reticle_quad);

        // 6-sector Hue spectrum bar.
        let sector_stops = [
            (rgb_u8(255, 0, 0), rgb_u8(255, 255, 0)),
            (rgb_u8(255, 255, 0), rgb_u8(0, 255, 0)),
            (rgb_u8(0, 255, 0), rgb_u8(0, 255, 255)),
            (rgb_u8(0, 255, 255), rgb_u8(0, 0, 255)),
            (rgb_u8(0, 0, 255), rgb_u8(255, 0, 255)),
            (rgb_u8(255, 0, 255), rgb_u8(255, 0, 0)),
        ];
        let bar_w = f32::from(hue_bar_rect.size.width);
        let seg_w = bar_w / 6.0;
        let bar_left = f32::from(hue_bar_rect.left());
        for (i, (c0, c1)) in sector_stops.into_iter().enumerate() {
            let x0 = bar_left + seg_w * (i as f32);
            let x1 = if i == 5 {
                bar_left + bar_w
            } else {
                bar_left + seg_w * ((i + 1) as f32)
            };
            let seg_bounds = Bounds::new(
                point(px(x0), hue_bar_rect.top()),
                size(px((x1 - x0).max(1.0)), hue_bar_rect.size.height),
            );
            let mut seg_quad = fill(
                seg_bounds,
                linear_gradient(90.0, linear_color_stop(c0, 0.0), linear_color_stop(c1, 1.0)),
            );
            if i == 0 {
                seg_quad.corner_radii = Corners {
                    top_left: px(7.0),
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: px(7.0),
                };
            } else if i == 5 {
                seg_quad.corner_radii = Corners {
                    top_left: px(0.0),
                    top_right: px(7.0),
                    bottom_right: px(7.0),
                    bottom_left: px(0.0),
                };
            }
            window.paint_quad(seg_quad);
        }

        let mut hue_border = fill(hue_bar_rect, transparent_black());
        hue_border.corner_radii = px(7.0).into();
        hue_border.border_widths = px(1.0).into();
        hue_border.border_color = p.control_stroke;
        window.paint_quad(hue_border);

        // Hue thumb.
        let usable_hue_w = (bar_w - HUE_BAR_PAD * 2.0).max(1.0);
        let thumb_cx = hue_bar_rect.left() + px(HUE_BAR_PAD + usable_hue_w * snapshot.hue);
        let thumb_cy = hue_bar_rect.center().y;

        let mut thumb_halo = fill(
            Bounds::new(
                point(thumb_cx - px(8.5), thumb_cy - px(8.5)),
                size(px(17.0), px(17.0)),
            ),
            rgba_u8(0, 0, 0, 88),
        );
        thumb_halo.corner_radii = px(8.5).into();
        window.paint_quad(thumb_halo);

        let mut thumb_quad = fill(
            Bounds::new(
                point(thumb_cx - px(7.5), thumb_cy - px(7.5)),
                size(px(15.0), px(15.0)),
            ),
            pure_hue,
        );
        thumb_quad.corner_radii = px(7.5).into();
        thumb_quad.border_widths = px(2.0).into();
        thumb_quad.border_color = rgb_u8(255, 255, 255);
        window.paint_quad(thumb_quad);

        if let Some(on_change) = self.on_change.clone() {
            let st_down = state.clone();
            let handler_down = on_change.clone();
            window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && ev.button == MouseButton::Left {
                    if sv_rect.contains(&ev.position) {
                        let (sat, val) = sv_from_point(ev.position.x, ev.position.y, sv_rect);
                        let next_rgb = {
                            let mut st = st_down.borrow_mut();
                            st.drag_target = DragTarget::SvSquare;
                            st.sat = sat;
                            st.val = val;
                            let rgb = hsv_to_rgb(st.hue, st.sat, st.val);
                            st.last_rgb = rgb;
                            rgb
                        };
                        handler_down(next_rgb, window, cx);
                    } else if hue_hit_rect.contains(&ev.position) {
                        let hue = hue_from_point(ev.position.x, hue_bar_rect);
                        let next_rgb = {
                            let mut st = st_down.borrow_mut();
                            st.drag_target = DragTarget::HueBar;
                            st.hue = hue;
                            let rgb = hsv_to_rgb(st.hue, st.sat, st.val);
                            st.last_rgb = rgb;
                            rgb
                        };
                        handler_down(next_rgb, window, cx);
                    }
                }
            });

            let st_move = state.clone();
            let handler_move = on_change;
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let drag_target = st_move.borrow().drag_target;
                if drag_target == DragTarget::None {
                    return;
                }
                if ev.pressed_button != Some(MouseButton::Left) {
                    st_move.borrow_mut().drag_target = DragTarget::None;
                    return;
                }
                let next_rgb = match drag_target {
                    DragTarget::SvSquare => {
                        let (sat, val) = sv_from_point(ev.position.x, ev.position.y, sv_rect);
                        let mut st = st_move.borrow_mut();
                        st.sat = sat;
                        st.val = val;
                        let rgb = hsv_to_rgb(st.hue, st.sat, st.val);
                        st.last_rgb = rgb;
                        rgb
                    }
                    DragTarget::HueBar => {
                        let hue = hue_from_point(ev.position.x, hue_bar_rect);
                        let mut st = st_move.borrow_mut();
                        st.hue = hue;
                        let rgb = hsv_to_rgb(st.hue, st.sat, st.val);
                        st.last_rgb = rgb;
                        rgb
                    }
                    DragTarget::None => return,
                };
                handler_move(next_rgb, window, cx);
            });

            let st_up = state.clone();
            window.on_mouse_event(move |ev: &MouseUpEvent, phase, _window, _cx| {
                if phase == DispatchPhase::Bubble && ev.button == MouseButton::Left {
                    st_up.borrow_mut().drag_target = DragTarget::None;
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_hsv_roundtrip_and_boundaries() {
        let cases = [
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [255, 255, 0],
            [0, 255, 255],
            [255, 0, 255],
            [0, 0, 0],
            [255, 255, 255],
            [128, 128, 128],
        ];
        for rgb in cases {
            let (h, s, v) = rgb_to_hsv(rgb);
            assert_eq!(hsv_to_rgb(h, s, v), rgb);
        }
        for &(rgb, _) in &DEFAULT_GLASS_COLOR_SWATCHES {
            let (h, s, v) = rgb_to_hsv(rgb);
            assert_eq!(hsv_to_rgb(h, s, v), rgb);
        }
        assert_eq!(hsv_to_rgb(0.0, 1.0, 1.0), [255, 0, 0]);
        assert_eq!(hsv_to_rgb(1.0, 1.0, 1.0), [255, 0, 0]);
    }

    #[test]
    fn test_hex_formatting_and_parsing() {
        assert_eq!(format_hex_rgb([20, 22, 28]), "#14161C");
        assert_eq!(parse_hex_rgb("#14161C"), Some([20, 22, 28]));
        assert_eq!(parse_hex_rgb("  14161c "), Some([20, 22, 28]));
        assert_eq!(parse_hex_rgb("#f0a"), Some([255, 0, 170]));
        assert_eq!(parse_hex_rgb("08f"), Some([0, 136, 255]));
        assert_eq!(parse_hex_rgb("#12345"), None);
        assert_eq!(parse_hex_rgb("#GGGGGG"), None);
        assert_eq!(parse_hex_rgb(""), None);
    }
}
