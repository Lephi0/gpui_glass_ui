use crate::dwm::sync_window_blur;
use gpui::{Background, Hsla, Rgba, linear_color_stop, linear_gradient};

/// Matches Windows 11 `DWMWCP_ROUND` window corner curvature so the GPUI glass fill aligns cleanly with DWM Acrylic.
pub const DEFAULT_GLASS_CORNER_RADIUS: f32 = 9.0;
pub const DEFAULT_GLASS_PATTERN_OPACITY: f32 = 0.30;
pub const MIN_GLASS_PATTERN_OPACITY: f32 = 0.05;
pub const MAX_GLASS_PATTERN_OPACITY: f32 = 1.0;
pub const DEFAULT_GLASS_PATTERN_GRID_SIZE: f32 = 20.0;
pub const MIN_GLASS_PATTERN_GRID_SIZE: f32 = 8.0;
pub const MAX_GLASS_PATTERN_GRID_SIZE: f32 = 64.0;

#[inline]
pub fn rgb_u8(r: u8, g: u8, b: u8) -> Hsla {
    rgba_u8(r, g, b, 255)
}

#[inline]
pub fn rgba_u8(r: u8, g: u8, b: u8, a: u8) -> Hsla {
    Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: f32::from(a) / 255.0,
    }
    .into()
}

#[inline]
pub fn with_alpha(mut color: Hsla, alpha_scale: f32) -> Hsla {
    color.a = (color.a * alpha_scale.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    color
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BackgroundMode {
    #[default]
    FrostedGlass,
    Transparent,
}

impl BackgroundMode {
    pub fn label(self) -> &'static str {
        match self {
            BackgroundMode::FrostedGlass => "Frosted Glass",
            BackgroundMode::Transparent => "Transparent Mode",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            BackgroundMode::FrostedGlass => BackgroundMode::Transparent,
            BackgroundMode::Transparent => BackgroundMode::FrostedGlass,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GlassTintPreset {
    #[cfg_attr(
        feature = "serde",
        serde(alias = "MidnightDark", alias = "CharcoalSlate", alias = "OceanBlue")
    )]
    Dark,
    #[cfg_attr(feature = "serde", serde(alias = "FrostLight", alias = "Light"))]
    Light,
    #[default]
    #[cfg_attr(feature = "serde", serde(alias = "FollowWindows", alias = "Auto"))]
    System,
}

impl GlassTintPreset {
    pub fn label(self) -> &'static str {
        match self {
            GlassTintPreset::Dark => "Dark",
            GlassTintPreset::Light => "Light",
            GlassTintPreset::System => "Follow System",
        }
    }

    pub fn is_light_theme(self, windows_is_light: bool) -> bool {
        match self {
            GlassTintPreset::Dark => false,
            GlassTintPreset::Light => true,
            GlassTintPreset::System => windows_is_light,
        }
    }

    pub fn base_rgb(self, windows_is_light: bool) -> [u8; 3] {
        if self.is_light_theme(windows_is_light) {
            [240, 244, 250]
        } else {
            [20, 22, 28]
        }
    }
}

/// Returns `true` if the given sRGB color has a relative luminance bright enough for dark foreground text.
#[inline]
pub fn is_light_rgb(rgb: [u8; 3]) -> bool {
    let r = f32::from(rgb[0]) / 255.0;
    let g = f32::from(rgb[1]) / 255.0;
    let b = f32::from(rgb[2]) / 255.0;
    0.2126 * r + 0.7152 * g + 0.0722 * b >= 0.52
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GlassBackgroundPattern {
    #[default]
    None,
    Dotted,
    Squared,
}

impl GlassBackgroundPattern {
    pub fn label(self) -> &'static str {
        match self {
            GlassBackgroundPattern::None => "Plain",
            GlassBackgroundPattern::Dotted => "Dotted",
            GlassBackgroundPattern::Squared => "Squared",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassStyle {
    pub tint_preset: GlassTintPreset,
    pub custom_tint_rgb: Option<[u8; 3]>,
    pub opacity: f32,
    pub windows_is_light: bool,
    pub corner_radius: f32,
    pub pattern: GlassBackgroundPattern,
    pub pattern_opacity: f32,
    pub pattern_grid_size: f32,
}

impl Default for GlassStyle {
    fn default() -> Self {
        Self::new(GlassTintPreset::System, 0.52, false)
    }
}

impl GlassStyle {
    pub fn new(tint_preset: GlassTintPreset, opacity: f32, windows_is_light: bool) -> Self {
        Self {
            tint_preset,
            custom_tint_rgb: None,
            opacity: opacity.clamp(0.05, 1.0),
            windows_is_light,
            corner_radius: DEFAULT_GLASS_CORNER_RADIUS,
            pattern: GlassBackgroundPattern::None,
            pattern_opacity: DEFAULT_GLASS_PATTERN_OPACITY,
            pattern_grid_size: DEFAULT_GLASS_PATTERN_GRID_SIZE,
        }
    }

    pub fn with_corner_radius(mut self, corner_radius: f32) -> Self {
        self.corner_radius = corner_radius;
        self
    }

    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.05, 1.0);
        self
    }

    pub fn with_custom_tint_rgb(mut self, custom_tint_rgb: Option<[u8; 3]>) -> Self {
        self.custom_tint_rgb = custom_tint_rgb;
        self
    }

    pub fn with_pattern(mut self, pattern: GlassBackgroundPattern) -> Self {
        self.pattern = pattern;
        self
    }

    pub fn with_pattern_opacity(mut self, pattern_opacity: f32) -> Self {
        self.pattern_opacity =
            pattern_opacity.clamp(MIN_GLASS_PATTERN_OPACITY, MAX_GLASS_PATTERN_OPACITY);
        self
    }

    pub fn with_pattern_grid_size(mut self, pattern_grid_size: f32) -> Self {
        self.pattern_grid_size =
            pattern_grid_size.clamp(MIN_GLASS_PATTERN_GRID_SIZE, MAX_GLASS_PATTERN_GRID_SIZE);
        self
    }

    pub fn is_light(&self) -> bool {
        if let Some(rgb) = self.custom_tint_rgb {
            is_light_rgb(rgb)
        } else {
            self.tint_preset.is_light_theme(self.windows_is_light)
        }
    }

    pub fn tint_rgb(&self) -> [u8; 3] {
        self.custom_tint_rgb
            .unwrap_or_else(|| self.tint_preset.base_rgb(self.windows_is_light))
    }

    pub fn fill_color(&self) -> Hsla {
        self.fill_color_with_alpha(1.0)
    }

    pub fn fill_color_with_alpha(&self, alpha_scale: f32) -> Hsla {
        let [r, g, b] = self.tint_rgb();
        let base_alpha = self.opacity.clamp(0.05, 1.0);
        let alpha = (base_alpha * alpha_scale.clamp(0.0, 1.0) * 255.0).round() as u8;
        rgba_u8(r, g, b, alpha)
    }

    pub fn pattern_color(&self) -> Hsla {
        let op_scale = 0.65 + 0.35 * self.opacity.clamp(0.05, 1.0);
        let user_opacity = self
            .pattern_opacity
            .clamp(MIN_GLASS_PATTERN_OPACITY, MAX_GLASS_PATTERN_OPACITY);
        let (r, g, b) = if self.is_light() {
            (20, 28, 44)
        } else {
            (232, 240, 255)
        };
        let max_alpha = match self.pattern {
            GlassBackgroundPattern::Dotted => {
                if self.is_light() {
                    165.0
                } else {
                    145.0
                }
            }
            GlassBackgroundPattern::Squared => {
                if self.is_light() {
                    95.0
                } else {
                    82.0
                }
            }
            GlassBackgroundPattern::None => 0.0,
        };
        let alpha = (max_alpha * user_opacity * op_scale)
            .round()
            .clamp(0.0, 255.0) as u8;
        rgba_u8(r, g, b, alpha)
    }

    pub fn palette(&self) -> GlassPalette {
        let base = GlassPalette::for_theme(self.is_light());
        if let Some(rgb) = self.custom_tint_rgb {
            base.with_custom_tint(rgb)
        } else {
            base
        }
    }
}

fn blend_rgb(base: [u8; 3], tint: [u8; 3], tint_weight: f32) -> [u8; 3] {
    let w = tint_weight.clamp(0.0, 1.0);
    let inv = 1.0 - w;
    [
        (f32::from(base[0]) * inv + f32::from(tint[0]) * w).round() as u8,
        (f32::from(base[1]) * inv + f32::from(tint[1]) * w).round() as u8,
        (f32::from(base[2]) * inv + f32::from(tint[2]) * w).round() as u8,
    ]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassPalette {
    pub is_light: bool,
    pub primary_text: Hsla,
    pub secondary_text: Hsla,
    pub muted_text: Hsla,
    pub accent_text: Hsla,
    pub divider: Hsla,
    pub item_hover_fill: Hsla,
    pub item_hover_text: Hsla,
    pub item_hover_secondary_text: Hsla,
    pub danger_text: Hsla,
    pub danger_hover_fill: Hsla,
    pub card_fill: Hsla,
    pub card_stroke: Hsla,
    pub control_fill: Hsla,
    pub control_hover_fill: Hsla,
    pub control_stroke: Hsla,
    pub icon_button_hover_fill: Hsla,
    pub icon_button_pressed_fill: Hsla,
    pub input_fill: Hsla,
    pub accent_fill: Hsla,
    pub accent_hover_fill: Hsla,
    pub accent_text_on_fill: Hsla,
    pub selection_fill: Hsla,
    pub success_text: Hsla,
    pub segment_track_fill: Hsla,
    pub segment_active_fill: Hsla,
    pub toggle_off_fill: Hsla,
    pub toggle_knob_fill: Hsla,
    pub code_bg: Hsla,
    pub syntax_muted: Hsla,
    pub link_text: Hsla,
    pub math_badge_fill: Hsla,
    pub math_badge_text: Hsla,
    pub overlay_bg_top: Hsla,
    pub overlay_bg_bottom: Hsla,
    pub overlay_stroke: Hsla,
    pub toast_bg: Hsla,
}

impl GlassPalette {
    pub fn accent_rgb(&self) -> [u8; 3] {
        if self.is_light {
            [36, 108, 232]
        } else {
            [66, 136, 248]
        }
    }

    pub fn overlay_fill(&self, alpha_scale: f32) -> Background {
        linear_gradient(
            180.0,
            linear_color_stop(with_alpha(self.overlay_bg_top, alpha_scale), 0.0),
            linear_color_stop(with_alpha(self.overlay_bg_bottom, alpha_scale), 1.0),
        )
    }

    pub fn with_custom_tint(mut self, rgb: [u8; 3]) -> Self {
        let (base_top, base_bottom, base_toast, a_top, a_bottom, a_toast) = if self.is_light {
            ([250, 252, 255], [238, 244, 252], [244, 248, 255], 204, 186, 196)
        } else {
            ([30, 35, 48], [16, 20, 30], [20, 24, 34], 200, 182, 192)
        };
        let top = blend_rgb(base_top, rgb, 0.45);
        let bot = blend_rgb(base_bottom, rgb, 0.45);
        let toast = blend_rgb(base_toast, rgb, 0.45);
        self.overlay_bg_top = rgba_u8(top[0], top[1], top[2], a_top);
        self.overlay_bg_bottom = rgba_u8(bot[0], bot[1], bot[2], a_bottom);
        self.toast_bg = rgba_u8(toast[0], toast[1], toast[2], a_toast);
        self
    }

    pub fn for_theme(is_light: bool) -> Self {
        if is_light {
            Self {
                is_light: true,
                primary_text: rgb_u8(20, 24, 34),
                secondary_text: rgb_u8(68, 78, 98),
                muted_text: rgb_u8(98, 108, 128),
                accent_text: rgb_u8(218, 58, 48),
                divider: rgba_u8(20, 30, 50, 16),
                item_hover_fill: rgba_u8(42, 112, 232, 210),
                item_hover_text: rgb_u8(250, 252, 255),
                item_hover_secondary_text: rgba_u8(235, 242, 255, 225),
                danger_text: rgb_u8(208, 42, 42),
                danger_hover_fill: rgba_u8(220, 52, 52, 215),
                card_fill: rgba_u8(255, 255, 255, 58),
                card_stroke: rgba_u8(20, 32, 56, 16),
                control_fill: rgba_u8(24, 36, 58, 13),
                control_hover_fill: rgba_u8(24, 36, 58, 24),
                control_stroke: rgba_u8(20, 32, 56, 22),
                icon_button_hover_fill: rgba_u8(18, 28, 46, 52),
                icon_button_pressed_fill: rgba_u8(18, 28, 46, 78),
                input_fill: rgba_u8(255, 255, 255, 115),
                accent_fill: rgb_u8(36, 108, 232),
                accent_hover_fill: rgb_u8(28, 94, 214),
                accent_text_on_fill: rgb_u8(252, 253, 255),
                selection_fill: rgba_u8(42, 112, 232, 90),
                success_text: rgb_u8(22, 134, 74),
                segment_track_fill: rgba_u8(18, 28, 48, 14),
                segment_active_fill: rgba_u8(255, 255, 255, 128),
                toggle_off_fill: rgba_u8(24, 36, 58, 38),
                toggle_knob_fill: rgb_u8(252, 253, 255),
                code_bg: rgba_u8(20, 32, 56, 18),
                syntax_muted: rgba_u8(90, 104, 128, 190),
                link_text: rgb_u8(26, 98, 216),
                math_badge_fill: rgba_u8(36, 108, 232, 26),
                math_badge_text: rgb_u8(24, 88, 198),
                overlay_bg_top: rgba_u8(250, 252, 255, 204),
                overlay_bg_bottom: rgba_u8(238, 244, 252, 186),
                overlay_stroke: rgba_u8(20, 32, 56, 34),
                toast_bg: rgba_u8(244, 248, 255, 196),
            }
        } else {
            Self {
                is_light: false,
                primary_text: rgb_u8(250, 252, 255),
                secondary_text: rgba_u8(228, 236, 250, 215),
                muted_text: rgba_u8(186, 198, 222, 195),
                accent_text: rgb_u8(255, 108, 96),
                divider: rgba_u8(210, 220, 240, 12),
                item_hover_fill: rgba_u8(64, 132, 244, 185),
                item_hover_text: rgb_u8(250, 252, 255),
                item_hover_secondary_text: rgba_u8(235, 242, 255, 225),
                danger_text: rgb_u8(255, 108, 108),
                danger_hover_fill: rgba_u8(228, 62, 62, 195),
                card_fill: rgba_u8(10, 12, 18, 44),
                card_stroke: rgba_u8(210, 220, 240, 11),
                control_fill: rgba_u8(255, 255, 255, 10),
                control_hover_fill: rgba_u8(255, 255, 255, 18),
                control_stroke: rgba_u8(210, 220, 240, 14),
                icon_button_hover_fill: rgba_u8(0, 0, 0, 102),
                icon_button_pressed_fill: rgba_u8(0, 0, 0, 140),
                input_fill: rgba_u8(8, 10, 16, 92),
                accent_fill: rgb_u8(66, 136, 248),
                accent_hover_fill: rgb_u8(86, 150, 252),
                accent_text_on_fill: rgb_u8(252, 253, 255),
                selection_fill: rgba_u8(66, 136, 248, 135),
                success_text: rgb_u8(112, 224, 156),
                segment_track_fill: rgba_u8(6, 8, 14, 72),
                segment_active_fill: rgba_u8(210, 222, 245, 16),
                toggle_off_fill: rgba_u8(255, 255, 255, 26),
                toggle_knob_fill: rgb_u8(252, 253, 255),
                code_bg: rgba_u8(255, 255, 255, 18),
                syntax_muted: rgba_u8(150, 164, 192, 165),
                link_text: rgb_u8(112, 176, 255),
                math_badge_fill: rgba_u8(66, 136, 248, 38),
                math_badge_text: rgb_u8(154, 202, 255),
                overlay_bg_top: rgba_u8(30, 35, 48, 200),
                overlay_bg_bottom: rgba_u8(16, 20, 30, 182),
                overlay_stroke: rgba_u8(220, 232, 255, 28),
                toast_bg: rgba_u8(20, 24, 34, 192),
            }
        }
    }
}

/// Tracks and deduplicates Windows DWM Acrylic backdrop synchronization for an individual native window.
#[derive(Debug, Default, Clone, Copy)]
pub struct GlassWindowBackdrop {
    last_hwnd: Option<isize>,
    last_mode: Option<BackgroundMode>,
    last_is_light: Option<bool>,
}

impl GlassWindowBackdrop {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn invalidate(&mut self) {
        self.last_mode = None;
        self.last_is_light = None;
    }

    pub fn reset(&mut self) {
        self.last_hwnd = None;
        self.last_mode = None;
        self.last_is_light = None;
    }

    pub fn sync(&mut self, hwnd: Option<isize>, mode: BackgroundMode, is_light: bool) {
        let Some(raw) = hwnd else {
            return;
        };
        let style_dirty = crate::dwm::needs_caption_suppression(Some(raw));
        if style_dirty
            || self.last_hwnd != Some(raw)
            || self.last_mode != Some(mode)
            || self.last_is_light != Some(is_light)
        {
            sync_window_blur(Some(raw), mode, is_light);
            self.last_hwnd = Some(raw);
            self.last_mode = Some(mode);
            self.last_is_light = Some(is_light);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glass_style_opacity_clamping_and_fill() {
        let low = GlassStyle::new(GlassTintPreset::Dark, 0.0, false);
        assert_eq!(low.opacity, 0.05);
        assert_eq!(low.fill_color(), rgba_u8(20, 22, 28, 13));

        let high = low.with_opacity(2.5);
        assert_eq!(high.opacity, 1.0);
        assert_eq!(high.fill_color(), rgba_u8(20, 22, 28, 255));
    }

    #[test]
    fn test_is_light_rgb_and_custom_tint() {
        assert!(!is_light_rgb([20, 22, 28]));
        assert!(!is_light_rgb([15, 23, 38]));
        assert!(is_light_rgb([240, 244, 250]));
        assert!(is_light_rgb([248, 243, 232]));

        let style = GlassStyle::new(GlassTintPreset::Dark, 0.75, false)
            .with_custom_tint_rgb(Some([248, 243, 232]));
        assert_eq!(style.tint_rgb(), [248, 243, 232]);
        assert!(style.is_light());
        assert_eq!(style.fill_color(), rgba_u8(248, 243, 232, 191));

        let dark_custom = GlassStyle::new(GlassTintPreset::Light, 1.0, true)
            .with_custom_tint_rgb(Some([15, 23, 38]));
        assert_eq!(dark_custom.tint_rgb(), [15, 23, 38]);
        assert!(!dark_custom.is_light());
        assert_eq!(dark_custom.fill_color(), rgba_u8(15, 23, 38, 255));
    }

    #[test]
    fn test_glass_background_pattern_color() {
        let plain = GlassStyle::new(GlassTintPreset::Dark, 0.5, false);
        assert_eq!(plain.pattern, GlassBackgroundPattern::None);
        assert_eq!(plain.pattern_opacity, DEFAULT_GLASS_PATTERN_OPACITY);
        assert_eq!(plain.pattern_grid_size, DEFAULT_GLASS_PATTERN_GRID_SIZE);
        assert_eq!(plain.pattern_color().a, 0.0);

        let clamped_low = plain
            .with_pattern_opacity(0.0)
            .with_pattern_grid_size(2.0);
        assert_eq!(clamped_low.pattern_opacity, MIN_GLASS_PATTERN_OPACITY);
        assert_eq!(clamped_low.pattern_grid_size, MIN_GLASS_PATTERN_GRID_SIZE);

        let clamped_high = plain
            .with_pattern_opacity(2.5)
            .with_pattern_grid_size(120.0);
        assert_eq!(clamped_high.pattern_opacity, MAX_GLASS_PATTERN_OPACITY);
        assert_eq!(clamped_high.pattern_grid_size, MAX_GLASS_PATTERN_GRID_SIZE);

        for is_light in [false, true] {
            let base = GlassStyle::new(GlassTintPreset::Dark, 0.5, false)
                .with_custom_tint_rgb(if is_light { Some([240, 244, 250]) } else { None });
            for pattern in [GlassBackgroundPattern::Dotted, GlassBackgroundPattern::Squared] {
                let low_a = base
                    .with_pattern(pattern)
                    .with_pattern_opacity(MIN_GLASS_PATTERN_OPACITY)
                    .pattern_color()
                    .a;
                let def_a = base
                    .with_pattern(pattern)
                    .with_pattern_opacity(DEFAULT_GLASS_PATTERN_OPACITY)
                    .pattern_color()
                    .a;
                let high_a = base
                    .with_pattern(pattern)
                    .with_pattern_opacity(MAX_GLASS_PATTERN_OPACITY)
                    .pattern_color()
                    .a;
                assert!(low_a > 0.0);
                assert!(def_a > low_a);
                assert!(high_a > def_a);
            }
        }
    }

    #[test]
    fn test_glass_style_theme_resolution() {
        assert!(!GlassStyle::new(GlassTintPreset::Dark, 0.5, true).is_light());
        assert!(GlassStyle::new(GlassTintPreset::Light, 0.5, false).is_light());
        assert!(!GlassStyle::new(GlassTintPreset::System, 0.5, false).is_light());

        let sys_light = GlassStyle::new(GlassTintPreset::System, 0.5, true);
        assert!(sys_light.is_light());
        assert_eq!(sys_light.fill_color(), rgba_u8(240, 244, 250, 128));
    }

    #[test]
    fn test_glass_palette_light_vs_dark() {
        let light = GlassPalette::for_theme(true);
        let dark = GlassPalette::for_theme(false);

        assert!(light.is_light);
        assert!(!dark.is_light);
        assert_ne!(light.primary_text, dark.primary_text);
        assert_ne!(light.secondary_text, dark.secondary_text);
        assert_ne!(light.muted_text, dark.muted_text);
        assert_ne!(light.danger_text, dark.danger_text);
        assert_ne!(light.divider, dark.divider);
        assert_ne!(light.card_fill, dark.card_fill);
        assert_ne!(light.card_stroke, dark.card_stroke);
        assert_ne!(light.control_fill, dark.control_fill);
        assert_ne!(light.input_fill, dark.input_fill);
        assert_ne!(light.segment_track_fill, dark.segment_track_fill);
        assert_ne!(light.segment_active_fill, dark.segment_active_fill);
        assert_ne!(light.selection_fill, dark.selection_fill);
        assert_ne!(light.success_text, dark.success_text);
        assert_ne!(light.code_bg, dark.code_bg);
        assert_ne!(light.syntax_muted, dark.syntax_muted);
        assert_ne!(light.link_text, dark.link_text);
        assert_ne!(light.math_badge_fill, dark.math_badge_fill);
        assert_ne!(light.math_badge_text, dark.math_badge_text);
        assert_ne!(light.icon_button_hover_fill, dark.icon_button_hover_fill);
        assert_ne!(light.icon_button_pressed_fill, dark.icon_button_pressed_fill);
        assert_ne!(light.overlay_bg_top, dark.overlay_bg_top);
        assert_ne!(light.overlay_bg_bottom, dark.overlay_bg_bottom);
        assert_ne!(light.overlay_stroke, dark.overlay_stroke);
        assert!(light.icon_button_pressed_fill.a > light.icon_button_hover_fill.a);
        assert!(dark.icon_button_pressed_fill.a > dark.icon_button_hover_fill.a);
        for c in [
            light.overlay_bg_top,
            light.overlay_bg_bottom,
            light.toast_bg,
            dark.overlay_bg_top,
            dark.overlay_bg_bottom,
            dark.toast_bg,
        ] {
            assert!((0.65..=0.85).contains(&c.a), "unexpected overlay alpha: {}", c.a);
        }
    }

    #[test]
    fn test_glass_style_custom_tint_palette_harmonization() {
        let base_dark = GlassStyle::new(GlassTintPreset::Dark, 0.56, false);
        let tinted_dark = base_dark.with_custom_tint_rgb(Some([32, 96, 168]));
        let base_p = base_dark.palette();
        let tinted_p = tinted_dark.palette();
        assert_ne!(base_p.overlay_bg_top, tinted_p.overlay_bg_top);
        assert_ne!(base_p.overlay_bg_bottom, tinted_p.overlay_bg_bottom);
        assert_ne!(base_p.toast_bg, tinted_p.toast_bg);
        assert!((base_p.overlay_bg_top.a - tinted_p.overlay_bg_top.a).abs() < 1e-4);
        assert!((base_p.overlay_bg_bottom.a - tinted_p.overlay_bg_bottom.a).abs() < 1e-4);
    }

    #[test]
    fn test_glass_style_fill_color_with_alpha() {
        let style = GlassStyle::new(GlassTintPreset::Dark, 0.5, false);

        assert_eq!(style.fill_color_with_alpha(0.0), rgba_u8(20, 22, 28, 0));
        assert_eq!(style.fill_color_with_alpha(1.0), style.fill_color());
        assert_eq!(style.fill_color_with_alpha(0.5), rgba_u8(20, 22, 28, 64));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_serde_aliases_and_roundtrip() {
        let dark: GlassTintPreset = serde_json::from_str(r#""MidnightDark""#).unwrap();
        assert_eq!(dark, GlassTintPreset::Dark);
        let dark2: GlassTintPreset = serde_json::from_str(r#""CharcoalSlate""#).unwrap();
        assert_eq!(dark2, GlassTintPreset::Dark);
        let dark3: GlassTintPreset = serde_json::from_str(r#""OceanBlue""#).unwrap();
        assert_eq!(dark3, GlassTintPreset::Dark);

        let light: GlassTintPreset = serde_json::from_str(r#""FrostLight""#).unwrap();
        assert_eq!(light, GlassTintPreset::Light);

        let sys: GlassTintPreset = serde_json::from_str(r#""FollowWindows""#).unwrap();
        assert_eq!(sys, GlassTintPreset::System);
        let sys2: GlassTintPreset = serde_json::from_str(r#""Auto""#).unwrap();
        assert_eq!(sys2, GlassTintPreset::System);

        let bg_json = serde_json::to_string(&BackgroundMode::Transparent).unwrap();
        let bg: BackgroundMode = serde_json::from_str(&bg_json).unwrap();
        assert_eq!(bg, BackgroundMode::Transparent);

        for pattern in [
            GlassBackgroundPattern::None,
            GlassBackgroundPattern::Dotted,
            GlassBackgroundPattern::Squared,
        ] {
            let json = serde_json::to_string(&pattern).unwrap();
            let parsed: GlassBackgroundPattern = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed, pattern);
        }
    }
}
