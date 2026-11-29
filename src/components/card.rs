use crate::fonts::ui_font;
use crate::style::{GlassPalette, with_alpha};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use std::ops::Range;
use std::rc::Rc;

/// Translucent glass section card with optional header title and hairline border.
#[derive(IntoElement)]
pub struct GlassCard {
    palette: GlassPalette,
    title: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl GlassCard {
    pub fn new(palette: GlassPalette) -> Self {
        Self {
            palette,
            title: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl ParentElement for GlassCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GlassCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        div()
            .w_full()
            .flex()
            .flex_col()
            .px(px(14.0))
            .py(px(12.0))
            .rounded(px(12.0))
            .bg(p.card_fill)
            .border_1()
            .border_color(p.card_stroke)
            .when_some(self.title, |el, title| {
                el.child(
                    div()
                        .pb(px(6.0))
                        .font(ui_font(true))
                        .text_size(px(12.5))
                        .text_color(p.secondary_text)
                        .child(title),
                )
            })
            .children(self.children)
    }
}

/// Clickable glass card for the zoomed-out grid overview.
#[derive(IntoElement)]
pub struct GlassGridCard {
    id: ElementId,
    palette: GlassPalette,
    width: f32,
    height: f32,
    selected: bool,
    children: Vec<AnyElement>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl GlassGridCard {
    pub fn new(
        id: impl Into<ElementId>,
        palette: GlassPalette,
        width: f32,
        height: f32,
    ) -> Self {
        Self {
            id: id.into(),
            palette,
            width,
            height,
            selected: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for GlassGridCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GlassGridCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let fill = if self.selected {
            p.control_hover_fill
        } else {
            p.card_fill
        };
        let border = if self.selected {
            p.accent_fill
        } else {
            p.card_stroke
        };
        let hover_border = if self.selected {
            p.accent_fill
        } else {
            with_alpha(p.accent_fill, 0.72)
        };
        let on_click = self.on_click;

        div()
            .id(self.id)
            .w(px(self.width))
            .h(px(self.height))
            .flex()
            .flex_col()
            .px(px(12.0))
            .py(px(10.0))
            .rounded(px(11.0))
            .bg(fill)
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .cursor_pointer()
            .hover(move |s| s.bg(p.control_hover_fill).border_color(hover_border))
            .when_some(on_click, |el, handler| {
                el.on_click(move |ev, window, cx| handler(ev, window, cx))
            })
            .children(self.children)
    }
}

/// Full-width hoverable glass list row with primary label and optional right-aligned metadata.
#[derive(IntoElement)]
pub struct GlassListRow {
    id: ElementId,
    palette: GlassPalette,
    label: SharedString,
    secondary_right: Option<SharedString>,
    active: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl GlassListRow {
    pub fn new(
        id: impl Into<ElementId>,
        palette: GlassPalette,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            palette,
            label: label.into(),
            secondary_right: None,
            active: false,
            on_click: None,
        }
    }

    pub fn secondary_right(mut self, text: impl Into<SharedString>) -> Self {
        self.secondary_right = Some(text.into());
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlassListRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let on_click = self.on_click;
        let bg = if self.active {
            p.control_hover_fill
        } else {
            p.control_fill
        };
        let border = if self.active {
            with_alpha(p.accent_fill, 0.72)
        } else {
            p.card_stroke
        };

        div()
            .id(self.id)
            .w_full()
            .h(px(30.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .justify_between()
            .rounded(px(8.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(p.control_hover_fill).border_color(p.accent_fill))
            .when_some(on_click, |el, handler| {
                el.on_click(move |ev, window, cx| handler(ev, window, cx))
            })
            .child(
                div()
                    .font(ui_font(self.active))
                    .text_size(px(12.0))
                    .text_color(p.primary_text)
                    .child(self.label),
            )
            .when_some(self.secondary_right, |el, meta| {
                el.child(
                    div()
                        .font(ui_font(false))
                        .text_size(px(11.0))
                        .text_color(if self.active {
                            p.accent_text
                        } else {
                            p.muted_text
                        })
                        .child(meta),
                )
            })
    }
}

/// Translucent status pill with a 6px colored indicator dot.
#[derive(IntoElement)]
pub struct GlassStatusPill {
    palette: GlassPalette,
    dot_color: gpui::Hsla,
    text: SharedString,
}

impl GlassStatusPill {
    pub fn new(
        palette: GlassPalette,
        dot_color: gpui::Hsla,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            palette,
            dot_color,
            text: text.into(),
        }
    }
}

impl RenderOnce for GlassStatusPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        div()
            .w_full()
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(8.0))
            .bg(p.control_fill)
            .border_1()
            .border_color(p.card_stroke)
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(div().size(px(6.4)).rounded(px(3.2)).bg(self.dot_color).flex_shrink_0())
            .child(
                div()
                    .font(ui_font(false))
                    .text_size(px(11.5))
                    .text_color(p.primary_text)
                    .child(self.text),
            )
    }
}

/// Floating translucent toast pill scaled by `alpha`.
#[derive(IntoElement)]
pub struct GlassToastPill {
    palette: GlassPalette,
    text: SharedString,
    alpha: f32,
}

impl GlassToastPill {
    pub fn new(palette: GlassPalette, text: impl Into<SharedString>, alpha: f32) -> Self {
        Self {
            palette,
            text: text.into(),
            alpha: alpha.clamp(0.0, 1.0),
        }
    }
}

impl RenderOnce for GlassToastPill {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let alpha = self.alpha;
        div()
            .px(px(12.0))
            .py(px(5.0))
            .rounded(px(12.0))
            .bg(p.overlay_fill(alpha))
            .border_1()
            .border_color(with_alpha(p.overlay_stroke, alpha))
            .shadow_sm()
            .font(ui_font(false))
            .text_size(px(11.5))
            .text_color(with_alpha(p.primary_text, alpha))
            .child(self.text)
    }
}

/// Computes the slice of pagination indices to display when `count` exceeds `max_visible`.
pub fn visible_dot_window(count: usize, active_index: usize, max_visible: usize) -> Range<usize> {
    if count <= max_visible || max_visible == 0 {
        return 0..count;
    }
    let clamped_active = active_index.min(count.saturating_sub(1));
    let half = max_visible / 2;
    let start = clamped_active
        .saturating_sub(half)
        .min(count - max_visible);
    start..(start + max_visible)
}

/// Horizontal pill/dot pagination indicators.
#[derive(IntoElement)]
pub struct GlassPaginationDots {
    id: ElementId,
    palette: GlassPalette,
    count: usize,
    active_index: usize,
    alpha: f32,
    on_select: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl GlassPaginationDots {
    pub fn new(
        id: impl Into<ElementId>,
        palette: GlassPalette,
        count: usize,
        active_index: usize,
        alpha: f32,
    ) -> Self {
        Self {
            id: id.into(),
            palette,
            count,
            active_index,
            alpha: alpha.clamp(0.0, 1.0),
            on_select: None,
        }
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlassPaginationDots {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let alpha = self.alpha;
        let interactive = alpha > 0.04;
        let range = visible_dot_window(self.count, self.active_index, 11);
        let base_id = self.id;
        let on_select = self.on_select;

        div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .children(range.map(|idx| {
                let is_active = idx == self.active_index;
                let dot_w = if is_active { 16.0 } else { 6.0 };
                let color = with_alpha(
                    if is_active {
                        p.accent_fill
                    } else {
                        with_alpha(p.muted_text, 0.75)
                    },
                    alpha,
                );
                let hover_color = with_alpha(p.primary_text, alpha);
                let on_select = on_select.clone();

                div()
                    .id(SharedString::from(format!("{base_id:?}_dot_{idx}")))
                    .w(px(dot_w + 4.0))
                    .h(px(14.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(interactive, |el| {
                        el.cursor_pointer().when_some(on_select, |el, handler| {
                            el.on_click(move |_, window, cx| handler(idx, window, cx))
                        })
                    })
                    .child(
                        div()
                            .w(px(dot_w))
                            .h(px(6.0))
                            .rounded(px(3.0))
                            .bg(color)
                            .when(interactive && !is_active, |el| {
                                el.hover(move |s| s.bg(hover_color))
                            }),
                    )
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::visible_dot_window;

    #[test]
    fn test_visible_dot_window() {
        assert_eq!(visible_dot_window(5, 2, 11), 0..5);
        assert_eq!(visible_dot_window(20, 0, 11), 0..11);
        assert_eq!(visible_dot_window(20, 10, 11), 5..16);
        assert_eq!(visible_dot_window(20, 19, 11), 9..20);
    }
}
