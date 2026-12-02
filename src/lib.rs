pub mod components;
pub mod dwm;
pub mod fonts;
pub mod hotkey_hook;
pub mod style;
pub mod window;

pub use components::*;
pub use dwm::{
    batch_move_windows_px, begin_window_move_drag, bring_hwnd_to_front,
    capture_blurred_region_image, capture_blurred_work_area_image, center_on_primary_work_area_px,
    clamp_popup_pos_to_monitor_px, clamp_rect_to_work_area, compute_overlay_rect_in_work_area,
    configure_frameless_window, configure_no_activate_overlay_window, configure_popup_window,
    configure_settings_window, configure_tray_only_window, extract_hwnd, find_own_window_by_title,
    flush_dwm, focus_window, get_cursor_monitor_work_area_px, get_cursor_pos_px,
    get_foreground_hwnd, get_monitor_full_rect_for_hwnd, get_monitor_work_area_for_hwnd,
    get_primary_monitor_work_area_px, get_window_frame_overhead_px, get_window_pos_px,
    get_window_rect_px, hide_popup_window,
    hide_window, is_pos_on_any_monitor, is_win_key_pressed, is_window_foreground,
    is_window_visible, is_windows_light_theme, needs_caption_suppression,
    position_popup_window_px, position_window_px_no_activate, prepare_window_cloaked_at_px,
    primary_monitor_center_pos_px, resize_window_px, resolve_window_pos_in_work_area,
    set_window_always_on_top, set_window_border_color, set_window_cloaked,
    set_window_pos_px_checked, show_overlay_window_px_no_activate, show_window_at_px,
    show_window_to_front, stack_windows_z_order, sync_window_blur, trim_process_working_set,
    wake_cloaked_window,
};
pub use fonts::{
    discover_installed_fonts, editor_font, register_glass_fonts, ui_font, SystemFontOption,
    DEFAULT_EDITOR_FONT, UI_FONT_FAMILY,
};
pub use hotkey_hook::{
    is_side_aware_hook_active, read_modifier_side_state, unregister_raw_keyboard_input,
    ModifierRequirement, ModifierSideState, SideAwareHotkeyHook, SideAwareHotkeySpec,
};
pub use style::{
    is_light_rgb, rgb_u8, rgba_u8, with_alpha, BackgroundMode, GlassBackgroundPattern, GlassPalette,
    GlassStyle, GlassTintPreset, GlassWindowBackdrop, DEFAULT_GLASS_CORNER_RADIUS,
    DEFAULT_GLASS_PATTERN_GRID_SIZE, DEFAULT_GLASS_PATTERN_OPACITY, MAX_GLASS_PATTERN_GRID_SIZE,
    MAX_GLASS_PATTERN_OPACITY, MIN_GLASS_PATTERN_GRID_SIZE, MIN_GLASS_PATTERN_OPACITY,
};
pub use window::{
    glass_background_pattern_layer, glass_overlay_surface_container, glass_overlay_window_options,
    glass_surface_container, glass_window_options, overlay_glass_style, GLASS_PATTERN_PITCH,
};
