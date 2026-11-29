use crate::fonts::ui_font;
use crate::style::GlassPalette;
use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, FocusHandle, Focusable, GlobalElementId, InteractiveElement,
    IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, ParentElement, Pixels, Point, Render, ShapedLine, SharedString,
    Style, Styled, Subscription, TextRun, UTF16Selection, UnderlineStyle, Window, div, fill,
    point, prelude::FluentBuilder as _, px, relative, size,
};
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;

/// Reusable single-line glass text input view supporting full editing, clipboard, selection, and IME.
pub struct GlassTextInput {
    focus_handle: FocusHandle,
    content: String,
    placeholder: SharedString,
    palette: Rc<Cell<GlassPalette>>,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
    borderless: bool,
    font_size: f32,
    select_all_on_focus: bool,
    on_change: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>,
    on_submit: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>,
    on_escape: Option<Rc<dyn Fn(&mut Window, &mut App) -> bool>>,
    on_focus: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    on_blur: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>,
    text_filter: Option<Rc<dyn Fn(&str, Range<usize>, &str) -> String>>,
    focus_subscribed: bool,
    focus_subscriptions: Vec<Subscription>,
}

impl GlassTextInput {
    pub fn new(
        placeholder: impl Into<SharedString>,
        initial_text: impl Into<String>,
        palette: GlassPalette,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = initial_text.into();
        let len = text.len();
        Self {
            focus_handle: cx.focus_handle(),
            content: text,
            placeholder: placeholder.into(),
            palette: Rc::new(Cell::new(palette)),
            selected_range: len..len,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            is_selecting: false,
            borderless: false,
            font_size: 12.5,
            select_all_on_focus: false,
            on_change: None,
            on_submit: None,
            on_escape: None,
            on_focus: None,
            on_blur: None,
            text_filter: None,
            focus_subscribed: false,
            focus_subscriptions: Vec::new(),
        }
    }

    pub fn borderless(mut self, borderless: bool) -> Self {
        self.borderless = borderless;
        self
    }

    pub fn font_size(mut self, font_size: f32) -> Self {
        self.font_size = font_size.max(8.0);
        self
    }

    pub fn select_all_on_focus(mut self, select_all_on_focus: bool) -> Self {
        self.select_all_on_focus = select_all_on_focus;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    pub fn on_submit(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    pub fn on_escape(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_escape = Some(Rc::new(handler));
        self
    }

    pub fn on_focus(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_focus = Some(Rc::new(handler));
        self
    }

    pub fn on_blur(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_blur = Some(Rc::new(handler));
        self
    }

    pub fn text_filter(
        mut self,
        filter: impl Fn(&str, Range<usize>, &str) -> String + 'static,
    ) -> Self {
        self.text_filter = Some(Rc::new(filter));
        self
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }

    pub fn select_all(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    pub fn focus_and_select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        self.select_all(window, cx);
    }

    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        let next = text.into();
        if self.content != next {
            self.content = next;
            let len = self.content.len();
            self.selected_range = len..len;
            self.selection_reversed = false;
            self.marked_range = None;
            cx.notify();
        }
    }

    pub fn set_palette(&mut self, palette: GlassPalette, cx: &mut Context<Self>) {
        if self.palette.get() != palette {
            self.palette.set(palette);
            cx.notify();
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let clamped = offset.min(self.content.len());
        self.selected_range = clamped..clamped;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let clamped = offset.min(self.content.len());
        if self.selection_reversed {
            self.selected_range.start = clamped;
        } else {
            self.selected_range.end = clamped;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        line.closest_index_for_x(position.x - bounds.left())
    }

    fn emit_change(&self, window: &mut Window, cx: &mut App) {
        if let Some(ref cb) = self.on_change {
            cb(&self.content, window, cx);
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_focused = self.focus_handle.is_focused(window);
        window.focus(&self.focus_handle, cx);
        if !was_focused && self.select_all_on_focus && !self.content.is_empty() {
            self.is_selecting = false;
            self.select_all(window, cx);
            return;
        }
        self.is_selecting = true;
        if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        } else {
            self.move_to(self.index_for_mouse_position(event.position), window, cx);
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _cx: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        let ctrl = ks.modifiers.control || ks.modifiers.platform;
        let shift = ks.modifiers.shift;
        let key = ks.key.as_str();

        if ctrl && !ks.modifiers.alt {
            match key {
                "a" => {
                    self.move_to(0, window, cx);
                    self.select_to(self.content.len(), window, cx);
                    cx.stop_propagation();
                    return;
                }
                "c" => {
                    if !self.selected_range.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            self.content[self.selected_range.clone()].to_string(),
                        ));
                    }
                    cx.stop_propagation();
                    return;
                }
                "x" => {
                    if !self.selected_range.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            self.content[self.selected_range.clone()].to_string(),
                        ));
                        self.replace_text_in_range(None, "", window, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        let single = text.replace(['\r', '\n'], " ");
                        self.replace_text_in_range(None, &single, window, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }

        if !ctrl && !ks.modifiers.alt {
            match key {
                "left" => {
                    if shift {
                        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
                    } else if self.selected_range.is_empty() {
                        self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
                    } else {
                        self.move_to(self.selected_range.start, window, cx);
                    }
                    cx.stop_propagation();
                }
                "right" => {
                    if shift {
                        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
                    } else if self.selected_range.is_empty() {
                        self.move_to(self.next_boundary(self.cursor_offset()), window, cx);
                    } else {
                        self.move_to(self.selected_range.end, window, cx);
                    }
                    cx.stop_propagation();
                }
                "home" => {
                    if shift {
                        self.select_to(0, window, cx);
                    } else {
                        self.move_to(0, window, cx);
                    }
                    cx.stop_propagation();
                }
                "end" => {
                    let end = self.content.len();
                    if shift {
                        self.select_to(end, window, cx);
                    } else {
                        self.move_to(end, window, cx);
                    }
                    cx.stop_propagation();
                }
                "backspace" => {
                    if self.selected_range.is_empty() {
                        let prev = self.previous_boundary(self.cursor_offset());
                        if self.cursor_offset() != prev {
                            self.select_to(prev, window, cx);
                            self.replace_text_in_range(None, "", window, cx);
                        }
                    } else {
                        self.replace_text_in_range(None, "", window, cx);
                    }
                    cx.stop_propagation();
                }
                "delete" => {
                    if self.selected_range.is_empty() {
                        let next = self.next_boundary(self.cursor_offset());
                        if self.cursor_offset() != next {
                            self.select_to(next, window, cx);
                            self.replace_text_in_range(None, "", window, cx);
                        }
                    } else {
                        self.replace_text_in_range(None, "", window, cx);
                    }
                    cx.stop_propagation();
                }
                "enter" => {
                    if let Some(ref cb) = self.on_submit {
                        cb(&self.content, window, cx);
                        cx.stop_propagation();
                    }
                }
                "escape" => {
                    if let Some(ref cb) = self.on_escape
                        && cb(window, cx)
                    {
                        cx.stop_propagation();
                    }
                }
                _ => {}
            }
        }
    }
}

impl Focusable for GlassTextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for GlassTextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let mut clean = new_text.replace(['\r', '\n'], "");
        if let Some(ref filter) = self.text_filter {
            clean = filter(&self.content, range.clone(), &clean);
        }
        if clean.is_empty() && range.is_empty() {
            if self.marked_range.is_some() {
                self.marked_range = None;
                window.notify_text_input_changed(&self.focus_handle);
                cx.notify();
            }
            return;
        }
        self.content =
            self.content[0..range.start].to_owned() + &clean + &self.content[range.end..];
        let next_pos = range.start + clean.len();
        self.selected_range = next_pos..next_pos;
        self.selection_reversed = false;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        self.emit_change(window, cx);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let mut clean = new_text.replace(['\r', '\n'], "");
        if let Some(ref filter) = self.text_filter {
            clean = filter(&self.content, range.clone(), &clean);
        }
        if clean.is_empty() && range.is_empty() {
            if self.marked_range.is_some() {
                self.marked_range = None;
                window.notify_text_input_changed(&self.focus_handle);
                cx.notify();
            }
            return;
        }
        self.content =
            self.content[0..range.start].to_owned() + &clean + &self.content[range.end..];
        self.marked_range = (!clean.is_empty()).then_some(range.start..range.start + clean.len());
        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_len_utf16 = clean.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + sel.start.min(inserted_len_utf16)
                        ..insertion_start_utf16 + sel.end.min(inserted_len_utf16)),
                )
            })
            .unwrap_or_else(|| range.start + clean.len()..range.start + clean.len());
        self.selection_reversed = false;
        window.notify_text_input_changed(&self.focus_handle);
        self.emit_change(window, cx);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let last_layout = self.last_layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(
                bounds.left() + last_layout.x_for_index(range.start),
                bounds.top(),
            ),
            point(
                bounds.left() + last_layout.x_for_index(range.end),
                bounds.bottom(),
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line_point = self.last_bounds?.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;
        let utf8_index = last_layout.closest_index_for_x(line_point.x);
        Some(self.offset_to_utf16(utf8_index))
    }
}

impl Render for GlassTextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focus_subscribed && (self.on_focus.is_some() || self.on_blur.is_some()) {
            self.focus_subscribed = true;
            if let Some(on_focus) = self.on_focus.clone() {
                self.focus_subscriptions
                    .push(cx.on_focus(&self.focus_handle, window, move |_, window, cx| {
                        on_focus(window, cx);
                    }));
            }
            if let Some(on_blur) = self.on_blur.clone() {
                self.focus_subscriptions
                    .push(cx.on_blur(&self.focus_handle, window, move |this, window, cx| {
                        on_blur(&this.content, window, cx);
                    }));
            }
        }

        let p = self.palette.get();
        let focused = self.focus_handle.is_focused(window);

        div()
            .w_full()
            .flex()
            .items_center()
            .overflow_hidden()
            .when(self.borderless, |el| el.h_full())
            .when(!self.borderless, |el| {
                el.h(px(28.0))
                    .px(px(8.0))
                    .rounded(px(7.0))
                    .bg(p.input_fill)
                    .border_1()
                    .border_color(if focused {
                        p.accent_fill
                    } else {
                        p.control_stroke
                    })
            })
            .cursor(CursorStyle::IBeam)
            .track_focus(&self.focus_handle)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_key_down(cx.listener(Self::on_key_down))
            .child(GlassTextInputElement {
                input: cx.entity().clone(),
            })
    }
}

struct GlassTextInputElement {
    input: Entity<GlassTextInput>,
}

struct PrepaintState {
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl Element for GlassTextInputElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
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
        let font_size = self.input.read(cx).font_size;
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = px((font_size + 4.5).ceil()).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let p = input.palette.get();
        let content: SharedString = input.content.clone().into();
        let selected_range = input.selected_range.clone();
        let cursor = input.cursor_offset();
        let focused = input.focus_handle.is_focused(window);
        let font = ui_font(false);
        let font_size = px(input.font_size);

        let (display_text, text_color) = if content.is_empty() {
            (input.placeholder.clone(), p.muted_text)
        } else {
            (content, p.primary_text)
        };

        let run = TextRun {
            len: display_text.len(),
            font,
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs: Vec<TextRun> = if let Some(marked_range) = input.marked_range.as_ref() {
            vec![
                TextRun {
                    len: marked_range.start,
                    ..run.clone()
                },
                TextRun {
                    len: marked_range.end - marked_range.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: display_text.len().saturating_sub(marked_range.end),
                    ..run
                },
            ]
            .into_iter()
            .filter(|r| r.len > 0)
            .collect()
        } else if display_text.is_empty() {
            Vec::new()
        } else {
            vec![run]
        };

        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let cursor_pos = if input.content.is_empty() {
            px(0.0)
        } else {
            line.x_for_index(cursor)
        };

        let (selection, cursor_quad) = if !focused {
            (None, None)
        } else if selected_range.is_empty() {
            (
                None,
                Some(fill(
                    Bounds::new(
                        point(bounds.left() + cursor_pos, bounds.top()),
                        size(px(1.5), bounds.size.height),
                    ),
                    p.accent_fill,
                )),
            )
        } else {
            (
                Some(fill(
                    Bounds::from_corners(
                        point(
                            bounds.left() + line.x_for_index(selected_range.start),
                            bounds.top(),
                        ),
                        point(
                            bounds.left() + line.x_for_index(selected_range.end),
                            bounds.bottom(),
                        ),
                    ),
                    p.selection_fill,
                )),
                None,
            )
        };

        PrepaintState {
            line: Some(line),
            cursor: cursor_quad,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        if let Some(selection) = prepaint.selection.take() {
            window.paint_quad(selection);
        }
        let line = prepaint.line.take().unwrap();
        let _ = line.paint(
            bounds.origin,
            bounds.size.height,
            gpui::TextAlign::Left,
            None,
            window,
            cx,
        );
        if let Some(cursor) = prepaint.cursor.take() {
            window.paint_quad(cursor);
        }
        self.input.update(cx, |input, _| {
            input.last_layout = Some(line);
            input.last_bounds = Some(bounds);
        });
    }
}
