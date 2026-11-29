use crate::components::text_input::GlassTextInput;
use crate::fonts::ui_font;
use crate::style::{GlassPalette, rgba_u8};
use gpui::{
    App, AppContext as _, Bounds, Context, CursorStyle, Element, ElementId, Entity, FocusHandle,
    GlobalElementId, HitboxBehavior, InteractiveElement, IntoElement, LayoutId, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, SharedString, Style, Styled,
    Window, div, fill, point, prelude::FluentBuilder as _, px, relative, size,
};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

/// Formats a slider's numeric value (without unit suffix) for display and inline editing.
pub fn format_slider_number(value: f32, step: f32) -> String {
    if step >= 1.0 {
        let rounded = value.round();
        let normalized = if rounded == 0.0 { 0.0 } else { rounded };
        format!("{normalized:.0}")
    } else if step >= 0.1 {
        let s = format!("{value:.1}");
        if s == "-0.0" { "0.0".to_string() } else { s }
    } else {
        let s = format!("{value:.2}");
        if s == "-0.00" { "0.00".to_string() } else { s }
    }
}

/// Filters typed or pasted text for a numeric slider input, preventing invalid characters or extra decimals.
pub fn sanitize_numeric_insert(
    existing: &str,
    replace_range: Range<usize>,
    inserted: &str,
    allow_negative: bool,
    allow_decimal: bool,
) -> String {
    let prefix = &existing[..replace_range.start];
    let rest = &existing[replace_range.end..];
    let mut has_minus = prefix.contains('-') || rest.contains('-');
    let mut has_dot = prefix.contains('.') || rest.contains('.');
    let mut out = String::with_capacity(inserted.len());
    let mut saw_digit = prefix.bytes().any(|b| b.is_ascii_digit());

    for ch in inserted.chars() {
        if ch.is_ascii_digit() {
            out.push(ch);
            saw_digit = true;
        } else if ch == '.' {
            if allow_decimal && !has_dot {
                out.push('.');
                has_dot = true;
            } else if !allow_decimal && saw_digit {
                // Stop before fractional digits if user pasted e.g. "640.5 px" into an integer slider.
                break;
            }
        } else if ch == '-' && allow_negative && !has_minus && out.is_empty() && replace_range.start == 0 {
            out.push('-');
            has_minus = true;
        }
    }

    out
}

/// Parses a user-entered slider string into a clamped numeric value.
pub fn parse_slider_input(
    raw: &str,
    suffix: &str,
    min: f32,
    max: f32,
    step: f32,
) -> Option<f32> {
    let mut s = raw.trim();
    let unit = suffix.trim();
    if !unit.is_empty() && s.len() >= unit.len() {
        let split_at = s.len() - unit.len();
        if s.is_char_boundary(split_at) && s[split_at..].eq_ignore_ascii_case(unit) {
            s = s[..split_at].trim();
        }
    }
    if s.is_empty() {
        return None;
    }
    let mut val = s.parse::<f32>().ok()?;
    if !val.is_finite() {
        return None;
    }
    if step >= 1.0 {
        val = val.round();
        if val == 0.0 {
            val = 0.0;
        }
    }
    Some(val.clamp(min, max))
}

struct SliderEditConfig {
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    suffix: SharedString,
    on_change: Option<Rc<dyn Fn(f32, &mut Window, &mut App)>>,
}

struct SliderValueEditState {
    editing: bool,
    row_focus_handle: FocusHandle,
    input: Entity<GlassTextInput>,
    config: Rc<RefCell<SliderEditConfig>>,
}

impl SliderValueEditState {
    fn new(palette: GlassPalette, cx: &mut Context<Self>) -> Self {
        let config = Rc::new(RefCell::new(SliderEditConfig {
            value: 0.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            suffix: SharedString::default(),
            on_change: None,
        }));

        let weak = cx.entity().downgrade();
        let cfg_filter = Rc::clone(&config);
        let weak_submit = weak.clone();
        let weak_escape = weak.clone();
        let weak_blur = weak;

        let input = cx.new(|cx| {
            GlassTextInput::new("", "", palette, cx)
                .borderless(true)
                .font_size(11.5)
                .text_filter(move |existing, range, inserted| {
                    let (min, step) = {
                        let cfg = cfg_filter.borrow();
                        (cfg.min, cfg.step)
                    };
                    sanitize_numeric_insert(existing, range, inserted, min < 0.0, step < 1.0)
                })
                .on_submit(move |raw, window, cx| {
                    let _ = weak_submit.update(cx, |st, cx| st.commit_raw(raw, true, window, cx));
                })
                .on_escape(move |window, cx| {
                    weak_escape
                        .update(cx, |st, cx| {
                            if st.editing {
                                st.cancel(window, cx);
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false)
                })
                .on_blur(move |raw, window, cx| {
                    let _ = weak_blur.update(cx, |st, cx| st.commit_raw(raw, false, window, cx));
                })
        });

        Self {
            editing: false,
            row_focus_handle: cx.focus_handle(),
            input,
            config,
        }
    }

    fn start_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let formatted = {
            let cfg = self.config.borrow();
            format_slider_number(cfg.value, cfg.step)
        };
        self.editing = true;
        self.input.update(cx, |inp, cx| {
            inp.set_text(formatted, cx);
            inp.focus_and_select_all(window, cx);
        });
        cx.notify();
    }

    fn commit_from_input(
        &mut self,
        restore_row_focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editing {
            return;
        }
        let raw = self.input.read(cx).text().to_string();
        self.commit_raw(&raw, restore_row_focus, window, cx);
    }

    fn commit_raw(
        &mut self,
        raw: &str,
        restore_row_focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editing {
            return;
        }
        self.editing = false;
        let (prev, min, max, step, suffix, on_change) = {
            let cfg = self.config.borrow();
            (
                cfg.value,
                cfg.min,
                cfg.max,
                cfg.step,
                cfg.suffix.clone(),
                cfg.on_change.clone(),
            )
        };
        if restore_row_focus {
            window.focus(&self.row_focus_handle, cx);
        }
        if let Some(next) = parse_slider_input(raw, suffix.as_ref(), min, max, step)
            && (next - prev).abs() > 1e-4
            && let Some(handler) = on_change
        {
            handler(next, window, cx);
        }
        cx.notify();
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editing {
            return;
        }
        self.editing = false;
        window.focus(&self.row_focus_handle, cx);
        cx.notify();
    }
}

/// Stacked slider row with label left, click-to-edit value pill right, and an interactive draggable slider bar underneath.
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let editor_state = window.use_keyed_state(
            (self.id.clone(), "value_editor"),
            cx,
            |_, cx| SliderValueEditState::new(p, cx),
        );

        let (editing, row_focus_handle, input_entity) = {
            let st = editor_state.read(cx);
            {
                let mut cfg = st.config.borrow_mut();
                cfg.value = self.value;
                cfg.min = self.min;
                cfg.max = self.max;
                cfg.step = self.step;
                cfg.suffix = self.suffix.clone();
                cfg.on_change = self.on_change.clone();
            }
            (st.editing, st.row_focus_handle.clone(), st.input.clone())
        };
        input_entity.update(cx, |inp, cx| inp.set_palette(p, cx));

        let formatted_num = format_slider_number(self.value, self.step);
        let value_text = format!("{formatted_num}{}", self.suffix);

        let pill: gpui::AnyElement = if editing {
            let max_digits = format_slider_number(self.max, self.step)
                .len()
                .max(format_slider_number(self.min, self.step).len())
                .max(3);
            let input_w = (max_digits as f32 * 7.5 + 10.0).clamp(32.0, 62.0);
            let unit_trimmed = self.suffix.as_ref().trim();
            let editor_for_out = editor_state.clone();

            div()
                .id((self.id.clone(), "value_edit_pill"))
                .h(px(22.0))
                .px(px(6.0))
                .rounded(px(6.0))
                .bg(p.input_fill)
                .border_1()
                .border_color(p.accent_fill)
                .flex()
                .items_center()
                .gap(px(2.0))
                .on_mouse_down_out(move |_, window, cx| {
                    editor_for_out.update(cx, |st, cx| st.commit_from_input(false, window, cx));
                })
                .child(
                    div()
                        .w(px(input_w))
                        .h_full()
                        .flex()
                        .items_center()
                        .child(input_entity),
                )
                .when(!unit_trimmed.is_empty(), |el| {
                    el.child(
                        div()
                            .font(ui_font(false))
                            .text_size(px(11.0))
                            .text_color(p.muted_text)
                            .child(self.suffix.clone()),
                    )
                })
                .into_any_element()
        } else {
            let editor_for_click = editor_state.clone();
            div()
                .id((self.id.clone(), "value_pill"))
                .h(px(22.0))
                .px(px(7.0))
                .rounded(px(6.0))
                .bg(p.control_fill)
                .border_1()
                .border_color(p.card_stroke)
                .flex()
                .items_center()
                .cursor(CursorStyle::IBeam)
                .hover(move |s| s.bg(p.control_hover_fill).border_color(p.accent_fill))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    editor_for_click.update(cx, |st, cx| st.start_editing(window, cx));
                })
                .child(
                    div()
                        .font(ui_font(false))
                        .text_size(px(11.5))
                        .text_color(p.secondary_text)
                        .child(value_text),
                )
                .into_any_element()
        };

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .track_focus(&row_focus_handle)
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
                    .child(pill),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_slider_number() {
        assert_eq!(format_slider_number(15.0, 1.0), "15");
        assert_eq!(format_slider_number(15.4, 1.0), "15");
        assert_eq!(format_slider_number(-0.0, 1.0), "0");
        assert_eq!(format_slider_number(0.55, 0.1), "0.6");
        assert_eq!(format_slider_number(0.25, 0.05), "0.25");
    }

    #[test]
    fn test_sanitize_numeric_insert() {
        assert_eq!(sanitize_numeric_insert("", 0..0, "18", false, false), "18");
        assert_eq!(
            sanitize_numeric_insert("", 0..0, "640 px", false, false),
            "640"
        );
        assert_eq!(
            sanitize_numeric_insert("", 0..0, "640.5 px", false, false),
            "640"
        );
        assert_eq!(
            sanitize_numeric_insert("12", 2..2, ".", false, false),
            ""
        );
        assert_eq!(
            sanitize_numeric_insert("12", 2..2, ".5", false, true),
            ".5"
        );
        assert_eq!(
            sanitize_numeric_insert("1.2", 3..3, ".5", false, true),
            "5"
        );
        assert_eq!(
            sanitize_numeric_insert("", 0..0, "-12abc", true, false),
            "-12"
        );
        assert_eq!(
            sanitize_numeric_insert("1", 1..1, "-2", true, false),
            "2"
        );
    }

    #[test]
    fn test_parse_slider_input() {
        assert_eq!(parse_slider_input("18", " px", 10.0, 32.0, 1.0), Some(18.0));
        assert_eq!(
            parse_slider_input("  22 px ", " px", 10.0, 32.0, 1.0),
            Some(22.0)
        );
        assert_eq!(
            parse_slider_input("645", " px", 360.0, 1200.0, 10.0),
            Some(645.0)
        );
        assert_eq!(parse_slider_input("2", " px", 10.0, 32.0, 1.0), Some(10.0));
        assert_eq!(parse_slider_input("99", " px", 10.0, 32.0, 1.0), Some(32.0));
        assert_eq!(parse_slider_input("75%", "%", 10.0, 100.0, 1.0), Some(75.0));
        assert_eq!(parse_slider_input("", " px", 10.0, 32.0, 1.0), None);
        assert_eq!(parse_slider_input("abc", " px", 10.0, 32.0, 1.0), None);
    }
}
