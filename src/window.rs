use crate::style::{
    DEFAULT_GLASS_PATTERN_GRID_SIZE, GlassBackgroundPattern, GlassStyle,
    MAX_GLASS_PATTERN_GRID_SIZE, MIN_GLASS_PATTERN_GRID_SIZE,
};
use gpui::{
    Bounds, Div, Image, ImageFormat, IntoElement, ParentElement, Pixels, RenderImage, Size,
    Styled, SvgRenderer, TitlebarOptions, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions, bounds, canvas, div, point, prelude::FluentBuilder as _, px, size,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Default logical pixel spacing between seamless background dots or grid lines.
pub const GLASS_PATTERN_PITCH: f32 = DEFAULT_GLASS_PATTERN_GRID_SIZE;
const TARGET_TILE_LOGICAL_PX: f32 = 160.0;
const MAX_CACHED_PATTERN_TILES: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PatternTileKey {
    pattern: GlassBackgroundPattern,
    is_light: bool,
    pitch_px: u32,
    tile_cells: u32,
    scale_hundredths: u16,
}

static PATTERN_TILE_CACHE: OnceLock<Mutex<HashMap<PatternTileKey, Arc<RenderImage>>>> =
    OnceLock::new();

pub(crate) fn pattern_tile_metrics(grid_size: f32, scale: f32) -> (u32, u32, u32, f32) {
    let scale = scale.max(1.0);
    let clamped_grid = grid_size.clamp(MIN_GLASS_PATTERN_GRID_SIZE, MAX_GLASS_PATTERN_GRID_SIZE);
    let pitch_px = (clamped_grid * scale).round().max(4.0) as u32;
    let tile_cells = (TARGET_TILE_LOGICAL_PX / clamped_grid)
        .round()
        .clamp(2.0, 16.0) as u32;
    let tile_px = pitch_px * tile_cells;
    let tile_logical = tile_px as f32 / scale;
    (pitch_px, tile_cells, tile_px, tile_logical)
}

pub(crate) fn rasterize_pattern_tile_rgba(
    pattern: GlassBackgroundPattern,
    is_light: bool,
    grid_size: f32,
    scale: f32,
) -> (u32, Vec<u8>) {
    let (pitch_px, tile_cells, tile_px, _) = pattern_tile_metrics(grid_size, scale);
    let (r, g, b) = if is_light {
        (20u8, 28u8, 44u8)
    } else {
        (232u8, 240u8, 255u8)
    };
    let mut rgba = vec![0u8; (tile_px as usize) * (tile_px as usize) * 4];
    for px in rgba.chunks_exact_mut(4) {
        px[0] = r;
        px[1] = g;
        px[2] = b;
        px[3] = 0;
    }

    match pattern {
        GlassBackgroundPattern::None => {}
        GlassBackgroundPattern::Dotted => {
            let scale = scale.max(1.0);
            let dot_radius = (1.0 * scale).max(1.0);
            let reach = (dot_radius + 1.5).ceil() as i32;
            let max_i = tile_px as i32 - 1;

            for cy in 0..tile_cells {
                let center_y = (cy as f32 + 0.5) * pitch_px as f32;
                let y0 = (center_y.floor() as i32 - reach).clamp(0, max_i);
                let y1 = (center_y.ceil() as i32 + reach).clamp(0, max_i);

                for cx in 0..tile_cells {
                    let center_x = (cx as f32 + 0.5) * pitch_px as f32;
                    let x0 = (center_x.floor() as i32 - reach).clamp(0, max_i);
                    let x1 = (center_x.ceil() as i32 + reach).clamp(0, max_i);

                    for py in y0..=y1 {
                        let dy = (py as f32 + 0.5) - center_y;
                        let row_off = (py as usize) * (tile_px as usize);
                        for px_x in x0..=x1 {
                            let dx = (px_x as f32 + 0.5) - center_x;
                            let dist = (dx * dx + dy * dy).sqrt();
                            let cov = (dot_radius + 0.5 - dist).clamp(0.0, 1.0);
                            if cov > 0.0 {
                                let a = (cov * 255.0).round() as u8;
                                let idx = (row_off + px_x as usize) * 4 + 3;
                                rgba[idx] = rgba[idx].max(a);
                            }
                        }
                    }
                }
            }
        }
        GlassBackgroundPattern::Squared => {
            let line_w_px = (1.0 * scale.max(1.0)).floor().max(1.0) as u32;
            for i in 0..tile_cells {
                let center = i * pitch_px + pitch_px / 2;
                let start = center.saturating_sub(line_w_px / 2);
                let end = (start + line_w_px).min(tile_px);

                for x in start..end {
                    for y in 0..tile_px {
                        let idx = ((y as usize) * (tile_px as usize) + (x as usize)) * 4 + 3;
                        rgba[idx] = 255;
                    }
                }
                for y in start..end {
                    let row_off = (y as usize) * (tile_px as usize);
                    for x in 0..tile_px {
                        let idx = (row_off + x as usize) * 4 + 3;
                        rgba[idx] = 255;
                    }
                }
            }
        }
    }

    (tile_px, rgba)
}

#[inline]
fn png_crc32(tag: &[u8; 4], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in tag.iter().chain(data.iter()) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    out.extend_from_slice(&png_crc32(tag, data).to_be_bytes());
}

pub(crate) fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let row_bytes = w * 4;
    let mut raw = Vec::with_capacity(h * (1 + row_bytes));
    for y in 0..h {
        raw.push(0u8);
        let start = y * row_bytes;
        raw.extend_from_slice(&rgba[start..start + row_bytes]);
    }

    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in &raw {
        s1 = (s1 + u32::from(b)) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    let adler = (s2 << 16) | s1;

    let mut idat = Vec::with_capacity(2 + raw.len() + ((raw.len() / 65535) + 1) * 5 + 4);
    idat.push(0x78);
    idat.push(0x01);
    if raw.is_empty() {
        idat.push(0x01);
        idat.extend_from_slice(&0u16.to_le_bytes());
        idat.extend_from_slice(&(!0u16).to_le_bytes());
    } else {
        let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
        let last_idx = chunks.len() - 1;
        for (idx, chunk) in chunks.into_iter().enumerate() {
            idat.push(if idx == last_idx { 0x01 } else { 0x00 });
            let len = chunk.len() as u16;
            idat.extend_from_slice(&len.to_le_bytes());
            idat.extend_from_slice(&(!len).to_le_bytes());
            idat.extend_from_slice(chunk);
        }
    }
    idat.extend_from_slice(&adler.to_be_bytes());

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 6; // RGBA
    ihdr[10] = 0; // compression
    ihdr[11] = 0; // filter
    ihdr[12] = 0; // interlace

    let mut out = Vec::with_capacity(8 + 25 + 12 + idat.len() + 12);
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &idat);
    write_png_chunk(&mut out, b"IEND", &[]);
    out
}

fn get_or_build_pattern_tile(
    pattern: GlassBackgroundPattern,
    is_light: bool,
    grid_size: f32,
    scale: f32,
    svg_renderer: SvgRenderer,
) -> Option<(Arc<RenderImage>, f32)> {
    let scale = scale.max(1.0);
    let (pitch_px, tile_cells, _, tile_logical) = pattern_tile_metrics(grid_size, scale);
    let key = PatternTileKey {
        pattern,
        is_light,
        pitch_px,
        tile_cells,
        scale_hundredths: (scale * 100.0).round() as u16,
    };
    let cache = PATTERN_TILE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(img) = guard.get(&key)
    {
        return Some((img.clone(), tile_logical));
    }

    let (tile_px, rgba) = rasterize_pattern_tile_rgba(pattern, is_light, grid_size, scale);
    let png = encode_rgba_png(tile_px, tile_px, &rgba);
    let img = Image::from_bytes(ImageFormat::Png, png)
        .to_image_data(svg_renderer)
        .ok()?;

    if let Ok(mut guard) = cache.lock() {
        if guard.len() >= MAX_CACHED_PATTERN_TILES {
            guard.clear();
        }
        guard.insert(key, img.clone());
    }
    Some((img, tile_logical))
}

/// Renders a seamless procedural dotted or squared overlay sized to the container bounds.
pub fn glass_background_pattern_layer(style: &GlassStyle) -> impl IntoElement {
    let pattern = style.pattern;
    let is_light = style.is_light();
    let grid_size = style.pattern_grid_size;
    let alpha = style.pattern_color().a.clamp(0.0, 1.0);

    div()
        .absolute()
        .inset_0()
        .opacity(alpha)
        .child(
            canvas(
                move |_, _, _| {},
                move |rect, _, window, cx| {
                    if pattern == GlassBackgroundPattern::None || alpha <= 0.0 {
                        return;
                    }
                    let width = f32::from(rect.size.width);
                    let height = f32::from(rect.size.height);
                    if width <= 0.0 || height <= 0.0 {
                        return;
                    }

                    let scale = window.scale_factor().max(1.0);
                    let Some((tile, tile_logical)) = get_or_build_pattern_tile(
                        pattern,
                        is_light,
                        grid_size,
                        scale,
                        cx.svg_renderer(),
                    ) else {
                        return;
                    };
                    let cols = (width / tile_logical).ceil().max(1.0) as usize;
                    let rows = (height / tile_logical).ceil().max(1.0) as usize;
                    let origin_x = f32::from(rect.left());
                    let origin_y = f32::from(rect.top());

                    for row in 0..rows {
                        let y = origin_y + row as f32 * tile_logical;
                        for col in 0..cols {
                            let x = origin_x + col as f32 * tile_logical;
                            let tile_bounds = Bounds::new(
                                point(px(x), px(y)),
                                size(px(tile_logical), px(tile_logical)),
                            );
                            let _ = window.paint_image(
                                rect,
                                tile_bounds,
                                px(0.0).into(),
                                tile.clone(),
                                0,
                                false,
                            );
                        }
                    }
                },
            )
            .size_full(),
        )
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

/// Builds frameless non-activating GPUI `WindowOptions` for floating Acrylic overlay popups.
pub fn glass_overlay_window_options(_title: impl Into<String>, size_logical: Size<Pixels>) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds(
            point(px(200.0), px(150.0)),
            size_logical,
        ))),
        titlebar: None,
        focus: false,
        show: false,
        kind: WindowKind::PopUp,
        is_movable: false,
        app_owns_titlebar_drag: false,
        is_resizable: false,
        is_minimizable: false,
        window_min_size: Some(size(px(1.0), px(1.0))),
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    }
}

/// Derives an overlay `GlassStyle` sharing the note's tint/material at slightly lower opacity
/// and without a procedural background pattern so floating controls remain crisp.
pub fn overlay_glass_style(style: &GlassStyle) -> GlassStyle {
    let mut ov = *style;
    ov.pattern = GlassBackgroundPattern::None;
    ov.opacity = (style.opacity * 0.88).clamp(0.28, 0.82);
    ov
}

/// Translucent glass surface container for floating Acrylic overlay windows.
pub fn glass_overlay_surface_container(style: &GlassStyle) -> Div {
    let ov = overlay_glass_style(style);
    div()
        .relative()
        .size_full()
        .flex()
        .items_center()
        .bg(ov.fill_color())
        .rounded(px(ov.corner_radius))
        .overflow_hidden()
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
    use super::{
        GLASS_PATTERN_PITCH, GlassBackgroundPattern, encode_rgba_png, overlay_glass_style,
        pattern_tile_metrics, rasterize_pattern_tile_rgba,
    };
    use crate::style::{GlassStyle, GlassTintPreset};

    #[inline]
    fn chunk_crc32(chunk: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in chunk {
            crc ^= u32::from(b);
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        !crc
    }

    #[test]
    fn test_pattern_tile_metrics_uniform_across_scales_and_grid_sizes() {
        for grid_size in [8.0_f32, 12.0, GLASS_PATTERN_PITCH, 32.0, 64.0] {
            for scale in [1.0_f32, 1.25, 1.5, 2.0] {
                let (pitch_px, tile_cells, tile_px, tile_logical) =
                    pattern_tile_metrics(grid_size, scale);
                assert_eq!(pitch_px, (grid_size * scale).round() as u32);
                assert!((2..=16).contains(&tile_cells));
                assert_eq!(tile_px, pitch_px * tile_cells);
                assert!((tile_logical * scale - tile_px as f32).abs() < 1e-3);
            }
        }
        let (_, default_cells, _, _) = pattern_tile_metrics(GLASS_PATTERN_PITCH, 1.0);
        assert_eq!(default_cells, 8);
    }

    #[test]
    fn test_rasterize_dotted_and_squared_tiles_crisp_and_fringe_free() {
        for grid_size in [8.0_f32, GLASS_PATTERN_PITCH, 32.0, 64.0] {
            let (pitch_px, _, tile_px, _) = pattern_tile_metrics(grid_size, 1.0);
            let (dotted_size, dotted) =
                rasterize_pattern_tile_rgba(GlassBackgroundPattern::Dotted, false, grid_size, 1.0);
            assert_eq!(dotted_size, tile_px);
            assert_eq!(dotted.len(), (tile_px as usize) * (tile_px as usize) * 4);
            for px in dotted.chunks_exact(4) {
                assert_eq!((px[0], px[1], px[2]), (232, 240, 255));
            }
            let dot_center =
                ((pitch_px / 2) as usize * (tile_px as usize) + (pitch_px / 2) as usize) * 4;
            assert!(dotted[dot_center + 3] > 200);
            assert_eq!(dotted[3], 0);

            let (sq_size, squared) =
                rasterize_pattern_tile_rgba(GlassBackgroundPattern::Squared, true, grid_size, 1.0);
            assert_eq!(sq_size, tile_px);
            for px in squared.chunks_exact(4) {
                assert_eq!((px[0], px[1], px[2]), (20, 28, 44));
            }
            let line_px = ((pitch_px / 2) as usize * (tile_px as usize)) * 4;
            assert_eq!(squared[line_px + 3], 255);
            assert_eq!(squared[3], 0);
        }
    }

    #[test]
    fn test_encode_rgba_png_valid_structure_and_dimensions() {
        let rgba = vec![
            10, 20, 30, 255, 40, 50, 60, 0, // row 0
            70, 80, 90, 128, 100, 110, 120, 255, // row 1
        ];
        let png = encode_rgba_png(2, 2, &rgba);
        assert_eq!(&png[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

        // IHDR chunk starts at offset 8
        assert_eq!(u32::from_be_bytes(png[8..12].try_into().unwrap()), 13);
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 2);
        assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()), 2);
        assert_eq!(png[24], 8);
        assert_eq!(png[25], 6);
        let ihdr_crc = u32::from_be_bytes(png[29..33].try_into().unwrap());
        assert_eq!(ihdr_crc, chunk_crc32(&png[12..29]));

        // Walk remaining chunks to verify IDAT + IEND and every CRC
        let mut pos = 33;
        let mut saw_idat = false;
        let mut saw_iend = false;
        while pos + 12 <= png.len() {
            let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
            let tag = &png[pos + 4..pos + 8];
            let data_end = pos + 8 + len;
            let crc = u32::from_be_bytes(png[data_end..data_end + 4].try_into().unwrap());
            assert_eq!(crc, chunk_crc32(&png[pos + 4..data_end]));
            if tag == b"IDAT" {
                saw_idat = true;
            } else if tag == b"IEND" {
                saw_iend = true;
            }
            pos = data_end + 4;
        }
        assert!(saw_idat && saw_iend && pos == png.len());
    }

    #[test]
    fn test_overlay_glass_style_preserves_tint_strips_pattern_and_lowers_opacity() {
        let base = GlassStyle::new(GlassTintPreset::Dark, 0.60, false)
            .with_custom_tint_rgb(Some([32, 96, 168]))
            .with_pattern(GlassBackgroundPattern::Dotted);
        let ov = overlay_glass_style(&base);
        assert_eq!(ov.pattern, GlassBackgroundPattern::None);
        assert_eq!(ov.custom_tint_rgb, Some([32, 96, 168]));
        assert_eq!(ov.is_light(), base.is_light());
        assert!((ov.opacity - (0.60 * 0.88)).abs() < 1e-4);

        let low = GlassStyle::new(GlassTintPreset::Light, 0.10, true);
        assert!((overlay_glass_style(&low).opacity - 0.28).abs() < 1e-4);

        let high = GlassStyle::new(GlassTintPreset::Light, 1.0, true);
        assert!((overlay_glass_style(&high).opacity - 0.82).abs() < 1e-4);
    }
}
