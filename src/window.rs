use crate::style::{GlassBackgroundPattern, GlassStyle};
use gpui::{
    Bounds, Div, IntoElement, ParentElement, Pixels, Size, Styled, TitlebarOptions,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, bounds, canvas, div,
    fill, point, prelude::FluentBuilder as _, px, size,
};

/// Logical pixel spacing between seamless background dots or grid lines.
pub const GLASS_PATTERN_PITCH: f32 = 20.0;

#[inline]
fn snap_to_device_px(v: f32, scale: f32) -> f32 {
    (v * scale).round() / scale
}

pub(crate) fn pattern_axis_positions(
    origin: f32,
    extent: f32,
    pitch: f32,
    scale: f32,
) -> Vec<f32> {
    if extent <= 0.0 || pitch <= 0.0 {
        return Vec::new();
    }
    let scale = scale.max(1.0);
    let end = origin + extent;
    let mut positions = Vec::with_capacity(((extent / pitch).ceil() as usize).saturating_add(1));
    let mut pos = origin + pitch * 0.5;
    while pos < end {
        positions.push(snap_to_device_px(pos, scale));
        pos += pitch;
    }
    positions
}

/// Renders a seamless procedural dotted or squared overlay sized to the container bounds.
pub fn glass_background_pattern_layer(style: &GlassStyle) -> impl IntoElement {
    let pattern = style.pattern;
    let color = style.pattern_color();

    canvas(
        move |_, _, _| {},
        move |rect, _, window, _| {
            if pattern == GlassBackgroundPattern::None || color.a <= 0.0 {
                return;
            }
            let width = f32::from(rect.size.width);
            let height = f32::from(rect.size.height);
            if width <= 0.0 || height <= 0.0 {
                return;
            }

            let scale = window.scale_factor().max(1.0);
            let left = f32::from(rect.left());
            let top = f32::from(rect.top());
            let xs = pattern_axis_positions(left, width, GLASS_PATTERN_PITCH, scale);
            let ys = pattern_axis_positions(top, height, GLASS_PATTERN_PITCH, scale);

            match pattern {
                GlassBackgroundPattern::None => {}
                GlassBackgroundPattern::Dotted => {
                    let dot_size = (2.0 * scale).round().max(2.0) / scale;
                    let half = dot_size * 0.5;
                    for &y in &ys {
                        for &x in &xs {
                            let mut quad = fill(
                                Bounds::new(
                                    point(px(x - half), px(y - half)),
                                    size(px(dot_size), px(dot_size)),
                                ),
                                color,
                            );
                            quad.corner_radii = px(half).into();
                            window.paint_quad(quad);
                        }
                    }
                }
                GlassBackgroundPattern::Squared => {
                    let line_w = (1.0 * scale).floor().max(1.0) / scale;
                    let half = line_w * 0.5;
                    for &x in &xs {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(px(x - half), rect.top()),
                                size(px(line_w), rect.size.height),
                            ),
                            color,
                        ));
                    }
                    for &y in &ys {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(rect.left(), px(y - half)),
                                size(rect.size.width, px(line_w)),
                            ),
                            color,
                        ));
                    }
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Builds frameless transparent GPUI `WindowOptions` compatible with Windows 11 DWM Acrylic.
pub fn glass_window_options(
    title: impl Into<String>,
    size_logical: Size<Pixels>,
    show: bool,
) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds(
            point(px(200.0), px(150.0)),
            size_logical,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into().into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        focus: show,
        show,
        kind: WindowKind::Normal,
        is_movable: true,
        app_owns_titlebar_drag: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    }
}

/// Root translucent glass surface container styled with the current `GlassStyle` tint, pattern, and corner radius.
pub fn glass_surface_container(style: &GlassStyle) -> Div {
    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .bg(style.fill_color())
        .rounded(px(style.corner_radius))
        .overflow_hidden()
        .when(style.pattern != GlassBackgroundPattern::None, |el| {
            el.child(glass_background_pattern_layer(style))
        })
}

#[cfg(test)]
mod tests {
    use super::{GLASS_PATTERN_PITCH, pattern_axis_positions};

    #[test]
    fn test_pattern_axis_positions_seamless_and_uniform() {
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            for extent in [100.0_f32, 440.0, 580.0, 1200.0] {
                let positions = pattern_axis_positions(0.0, extent, GLASS_PATTERN_PITCH, scale);
                assert!(!positions.is_empty());
                assert!(positions[0] > 0.0 && positions[0] < GLASS_PATTERN_PITCH);
                assert!(*positions.last().unwrap() < extent);
                for win in positions.windows(2) {
                    let delta = win[1] - win[0];
                    assert!(
                        (delta - GLASS_PATTERN_PITCH).abs() <= 1.0 / scale + 1e-4,
                        "non-uniform step {delta} at scale {scale}"
                    );
                }
            }
        }
        assert!(pattern_axis_positions(0.0, 0.0, GLASS_PATTERN_PITCH, 1.0).is_empty());
    }
}
