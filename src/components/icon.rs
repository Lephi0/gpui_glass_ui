use crate::style::with_alpha;
use gpui::{
    App, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Point, RenderOnce, Styled, Window,
    canvas, fill, point, px, size,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassIconKind {
    Plus,
    Grid,
    Copy,
    Pin,
    Gear,
    Hide,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Trash,
    Search,
    Undo,
    Close,
    Check,
    Document,
    Layers,
    Keyboard,
    Sliders,
    AppBadge,
}

#[derive(IntoElement)]
pub struct GlassIcon {
    kind: GlassIconKind,
    color: Hsla,
    size: Pixels,
}

impl GlassIcon {
    pub fn new(kind: GlassIconKind, color: Hsla) -> Self {
        Self {
            kind,
            color,
            size: px(16.0),
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
}

fn stroke_line(
    window: &mut Window,
    p0: Point<Pixels>,
    p1: Point<Pixels>,
    width: f32,
    color: Hsla,
) {
    let mut b = PathBuilder::stroke(px(width));
    b.move_to(p0);
    b.line_to(p1);
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn stroke_rect(
    window: &mut Window,
    rect: Bounds<Pixels>,
    width: f32,
    color: Hsla,
) {
    let l = rect.left();
    let r = rect.right();
    let t = rect.top();
    let b_y = rect.bottom();
    let mut pb = PathBuilder::stroke(px(width));
    pb.add_polygon(
        &[
            point(l, t),
            point(r, t),
            point(r, b_y),
            point(l, b_y),
        ],
        true,
    );
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

fn stroke_circle(
    window: &mut Window,
    center: Point<Pixels>,
    radius: f32,
    width: f32,
    color: Hsla,
) {
    let segments = 20;
    let mut pts = Vec::with_capacity(segments);
    for i in 0..segments {
        let ang = (i as f32) * std::f32::consts::TAU / (segments as f32);
        pts.push(point(
            center.x + px(ang.cos() * radius),
            center.y + px(ang.sin() * radius),
        ));
    }
    let mut pb = PathBuilder::stroke(px(width));
    pb.add_polygon(&pts, true);
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

fn fill_circle(
    window: &mut Window,
    center: Point<Pixels>,
    radius: f32,
    color: Hsla,
) {
    let segments = 16;
    let mut pts = Vec::with_capacity(segments);
    for i in 0..segments {
        let ang = (i as f32) * std::f32::consts::TAU / (segments as f32);
        pts.push(point(
            center.x + px(ang.cos() * radius),
            center.y + px(ang.sin() * radius),
        ));
    }
    let mut pb = PathBuilder::fill();
    pb.add_polygon(&pts, true);
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

impl RenderOnce for GlassIcon {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let kind = self.kind;
        let color = self.color;
        let sz = self.size;
        canvas(
            move |_, _, _| {},
            move |rect, _, window, _| {
                let c = rect.center();
                let rw = f32::from(rect.size.width);
                let rh = f32::from(rect.size.height);
                let s = (rw.min(rh) / 16.0).max(0.5);
                let pt = |dx: f32, dy: f32| point(c.x + px(dx * s), c.y + px(dy * s));

                match kind {
                    GlassIconKind::Plus => {
                        stroke_line(window, pt(-6.0, 0.0), pt(6.0, 0.0), 1.8 * s, color);
                        stroke_line(window, pt(0.0, -6.0), pt(0.0, 6.0), 1.8 * s, color);
                    }
                    GlassIconKind::Grid => {
                        for dx in [-3.8_f32, 3.8_f32] {
                            for dy in [-3.8_f32, 3.8_f32] {
                                let r = Bounds::new(
                                    pt(dx - 2.4, dy - 2.4),
                                    size(px(4.8 * s), px(4.8 * s)),
                                );
                                stroke_rect(window, r, 1.5 * s, color);
                            }
                        }
                    }
                    GlassIconKind::Copy => {
                        let back = Bounds::new(pt(2.3 - 4.4, -2.3 - 4.9), size(px(8.8 * s), px(9.8 * s)));
                        let front = Bounds::new(pt(-2.3 - 4.4, 2.3 - 4.9), size(px(8.8 * s), px(9.8 * s)));
                        stroke_rect(window, back, 1.5 * s, color);
                        window.paint_quad(fill(front, with_alpha(color, 0.18)));
                        stroke_rect(window, front, 1.5 * s, color);
                    }
                    GlassIconKind::Pin => {
                        stroke_circle(window, pt(0.0, -3.0), 3.6 * s, 1.6 * s, color);
                        stroke_line(window, pt(0.0, 1.0), pt(0.0, 6.4), 1.6 * s, color);
                        stroke_line(window, pt(-4.2, 1.0), pt(4.2, 1.0), 1.6 * s, color);
                    }
                    GlassIconKind::Gear => {
                        stroke_circle(window, c, 4.0 * s, 1.55 * s, color);
                        for i in 0..6 {
                            let ang = (i as f32) * std::f32::consts::TAU / 6.0;
                            stroke_line(
                                window,
                                pt(ang.cos() * 4.4, ang.sin() * 4.4),
                                pt(ang.cos() * 6.6, ang.sin() * 6.6),
                                1.55 * s,
                                color,
                            );
                        }
                    }
                    GlassIconKind::Hide => {
                        stroke_line(window, pt(-5.8, 2.0), pt(5.8, 2.0), 1.85 * s, color);
                    }
                    GlassIconKind::ChevronLeft => {
                        stroke_line(window, pt(2.8, -5.2), pt(-3.0, 0.0), 1.8 * s, color);
                        stroke_line(window, pt(-3.0, 0.0), pt(2.8, 5.2), 1.8 * s, color);
                    }
                    GlassIconKind::ChevronRight => {
                        stroke_line(window, pt(-2.8, -5.2), pt(3.0, 0.0), 1.8 * s, color);
                        stroke_line(window, pt(3.0, 0.0), pt(-2.8, 5.2), 1.8 * s, color);
                    }
                    GlassIconKind::ChevronDown => {
                        stroke_line(window, pt(-4.8, -2.2), pt(0.0, 2.8), 1.7 * s, color);
                        stroke_line(window, pt(0.0, 2.8), pt(4.8, -2.2), 1.7 * s, color);
                    }
                    GlassIconKind::ChevronUp => {
                        stroke_line(window, pt(-4.8, 2.2), pt(0.0, -2.8), 1.7 * s, color);
                        stroke_line(window, pt(0.0, -2.8), pt(4.8, 2.2), 1.7 * s, color);
                    }
                    GlassIconKind::Trash => {
                        stroke_line(window, pt(-5.6, -3.6), pt(5.6, -3.6), 1.5 * s, color);
                        stroke_line(window, pt(-2.2, -5.8), pt(2.2, -5.8), 1.5 * s, color);
                        let body = Bounds::new(pt(-4.2, -3.2), size(px(8.4 * s), px(9.0 * s)));
                        stroke_rect(window, body, 1.5 * s, color);
                    }
                    GlassIconKind::Search => {
                        stroke_circle(window, pt(-1.6, -1.6), 4.4 * s, 1.6 * s, color);
                        stroke_line(window, pt(1.7, 1.7), pt(5.8, 5.8), 1.6 * s, color);
                    }
                    GlassIconKind::Undo => {
                        stroke_line(window, pt(-5.2, -1.4), pt(3.6, -1.4), 1.6 * s, color);
                        stroke_line(window, pt(3.6, -1.4), pt(3.6, 4.4), 1.6 * s, color);
                        stroke_line(window, pt(-5.2, -1.4), pt(-2.0, -4.6), 1.6 * s, color);
                        stroke_line(window, pt(-5.2, -1.4), pt(-2.0, 1.8), 1.6 * s, color);
                    }
                    GlassIconKind::Close => {
                        stroke_line(window, pt(-4.4, -4.4), pt(4.4, 4.4), 1.6 * s, color);
                        stroke_line(window, pt(4.4, -4.4), pt(-4.4, 4.4), 1.6 * s, color);
                    }
                    GlassIconKind::Check => {
                        let mut pb = PathBuilder::stroke(px(1.8 * s));
                        pb.move_to(pt(-4.2, 0.3));
                        pb.line_to(pt(-1.1, 3.4));
                        pb.line_to(pt(4.5, -3.2));
                        if let Ok(path) = pb.build() {
                            window.paint_path(path, color);
                        }
                    }
                    GlassIconKind::Document => {
                        let page = Bounds::new(pt(-4.4, -5.2), size(px(8.8 * s), px(10.4 * s)));
                        stroke_rect(window, page, 1.3 * s, color);
                        stroke_line(window, pt(-2.4, -2.0), pt(2.4, -2.0), 1.3 * s, color);
                        stroke_line(window, pt(-2.4, 1.4), pt(1.6, 1.4), 1.3 * s, color);
                    }
                    GlassIconKind::Layers => {
                        let back = Bounds::new(pt(2.0 - 3.6, -1.6 - 3.6), size(px(7.2 * s), px(7.2 * s)));
                        let front = Bounds::new(pt(-2.0 - 3.6, 1.6 - 3.6), size(px(7.2 * s), px(7.2 * s)));
                        stroke_rect(window, back, 1.3 * s, color);
                        window.paint_quad(fill(front, with_alpha(color, 0.25)));
                        stroke_rect(window, front, 1.3 * s, color);
                    }
                    GlassIconKind::Keyboard => {
                        let cap = Bounds::new(pt(-5.6, -4.2), size(px(11.2 * s), px(8.4 * s)));
                        stroke_rect(window, cap, 1.3 * s, color);
                        stroke_line(window, pt(-2.8, 0.0), pt(2.8, 0.0), 1.3 * s, color);
                    }
                    GlassIconKind::Sliders => {
                        stroke_line(window, pt(-5.2, -2.6), pt(5.2, -2.6), 1.3 * s, color);
                        stroke_line(window, pt(-5.2, 2.6), pt(5.2, 2.6), 1.3 * s, color);
                        fill_circle(window, pt(2.0, -2.6), 1.9 * s, color);
                        fill_circle(window, pt(-2.0, 2.6), 1.9 * s, color);
                    }
                    GlassIconKind::AppBadge => {
                        let bg = crate::style::rgb_u8(46, 118, 232);
                        let border = crate::style::rgba_u8(255, 255, 255, 28);
                        let line_col = crate::style::rgb_u8(248, 251, 255);
                        let mut quad = fill(rect, bg);
                        quad.corner_radii = px(6.0).into();
                        quad.border_widths = px(1.0).into();
                        quad.border_color = border;
                        window.paint_quad(quad);
                        let w = rw;
                        let h = rh;
                        let x0 = rect.left() + px(w * 0.26);
                        let x1 = rect.right() - px(w * 0.26);
                        stroke_line(
                            window,
                            point(x0, rect.top() + px(h * 0.34)),
                            point(x1, rect.top() + px(h * 0.34)),
                            1.5,
                            line_col,
                        );
                        stroke_line(
                            window,
                            point(x0, rect.top() + px(h * 0.52)),
                            point(x1 - px(2.0), rect.top() + px(h * 0.52)),
                            1.5,
                            line_col,
                        );
                        stroke_line(
                            window,
                            point(x0, rect.top() + px(h * 0.70)),
                            point(x1 - px(4.0), rect.top() + px(h * 0.70)),
                            1.5,
                            line_col,
                        );
                    }
                }
            },
        )
        .size(sz)
        .flex_shrink_0()
    }
}
