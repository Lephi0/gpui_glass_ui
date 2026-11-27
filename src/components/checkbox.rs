use crate::components::button::make_glass_tooltip;
use crate::components::icon::{GlassIcon, GlassIconKind};
use crate::fonts::ui_font;
use crate::style::{GlassPalette, rgba_u8, with_alpha};
use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

/// Reusable glass checkbox component (also supports compact inline mode for Markdown task checklists).
#[derive(IntoElement)]
pub struct GlassCheckbox {
    id: ElementId,
    checked: bool,
    palette: GlassPalette,
    label: Option<SharedString>,
    subtitle: Option<SharedString>,
    compact: bool,
    tooltip: Option<SharedString>,
    on_toggle: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
}

impl GlassCheckbox {
    pub fn new(id: impl Into<ElementId>, checked: bool, palette: GlassPalette) -> Self {
        Self {
            id: id.into(),
            checked,
            palette,
            label: None,
            subtitle: None,
            compact: false,
            tooltip: None,
            on_toggle: None,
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

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlassCheckbox {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let checked = self.checked;
        let next = !checked;
        let box_sz = if self.compact { 14.0 } else { 17.0 };
        let radius = if self.compact { 4.0 } else { 5.0 };

        let box_bg = if checked {
            if self.compact {
                with_alpha(p.success_text, 0.90)
            } else {
                p.accent_fill
            }
        } else {
            p.control_fill
        };
        let box_border = if checked {
            if self.compact {
                p.success_text
            } else {
                p.accent_fill
            }
        } else {
            p.control_stroke
        };
        let hover_border = if self.compact {
            if checked { p.success_text } else { p.accent_text }
        } else {
            p.accent_fill
        };

        let checkbox_box = div()
            .size(px(box_sz))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .rounded(px(radius))
            .bg(box_bg)
            .border_1()
            .border_color(box_border)
            .when(checked, |el| {
                el.child(
                    GlassIcon::new(GlassIconKind::Check, p.accent_text_on_fill)
                        .size(px(box_sz - 4.0)),
                )
            });

        let on_toggle = self.on_toggle;
        let tooltip = self.tooltip;

        if self.label.is_none() && self.subtitle.is_none() {
            return div()
                .id(self.id)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .rounded(px(radius))
                .hover(move |s| s.border_color(hover_border))
                .when_some(tooltip, |el, tip| el.tooltip(make_glass_tooltip(tip, p)))
                .when_some(on_toggle, |el, handler| {
                    el.on_click(move |_, window, cx| handler(next, window, cx))
                })
                .child(checkbox_box)
                .into_any_element();
        }

        let row_h = if self.subtitle.is_some() { 40.0 } else { 30.0 };
        div()
            .id(self.id)
            .w_full()
            .min_h(px(row_h))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .px(px(2.0))
            .py(px(3.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .hover(move |s| s.bg(with_alpha(p.control_hover_fill, 0.6)))
            .when_some(tooltip, |el, tip| el.tooltip(make_glass_tooltip(tip, p)))
            .when_some(on_toggle, |el, handler| {
                el.on_click(move |_, window, cx| handler(next, window, cx))
            })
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
                                .text_size(px(13.0))
                                .text_color(p.primary_text)
                                .child(lbl),
                        )
                    })
                    .when_some(self.subtitle, |el, sub| {
                        el.child(
                            div()
                                .font(ui_font(false))
                                .text_size(px(11.0))
                                .text_color(p.muted_text)
                                .child(sub),
                        )
                    }),
            )
            .child(checkbox_box)
            .into_any_element()
    }
}

/// Full-width setting row with title, optional subtitle, and a glass pill toggle switch.
#[derive(IntoElement)]
pub struct GlassToggleRow {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    checked: bool,
    palette: GlassPalette,
    on_toggle: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
}

impl GlassToggleRow {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        checked: bool,
        palette: GlassPalette,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            checked,
            palette,
            on_toggle: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlassToggleRow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let checked = self.checked;
        let next = !checked;
        let row_h = if self.subtitle.is_some() { 38.0 } else { 28.0 };

        let track_bg = if checked {
            p.accent_fill
        } else {
            p.toggle_off_fill
        };
        let track_hover = if checked {
            p.accent_hover_fill
        } else {
            p.toggle_off_fill
        };

        let knob_shadow = rgba_u8(0, 0, 0, 38);

        let switch = div()
            .w(px(36.0))
            .h(px(20.0))
            .flex_shrink_0()
            .rounded(px(10.0))
            .bg(track_bg)
            .hover(move |s| s.bg(track_hover))
            .px(px(3.0))
            .flex()
            .items_center()
            .when(checked, |el| el.justify_end())
            .when(!checked, |el| el.justify_start())
            .child(
                div()
                    .size(px(14.0))
                    .rounded(px(7.0))
                    .bg(p.toggle_knob_fill)
                    .border_1()
                    .border_color(knob_shadow),
            );

        let on_toggle = self.on_toggle;

        div()
            .id(self.id)
            .w_full()
            .min_h(px(row_h))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .py(px(2.0))
            .cursor_pointer()
            .when_some(on_toggle, |el, handler| {
                el.on_click(move |_, window, cx| handler(next, window, cx))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.5))
                    .child(
                        div()
                            .font(ui_font(false))
                            .text_size(px(13.0))
                            .text_color(p.primary_text)
                            .child(self.title),
                    )
                    .when_some(self.subtitle, |el, sub| {
                        el.child(
                            div()
                                .font(ui_font(false))
                                .text_size(px(11.0))
                                .text_color(p.muted_text)
                                .child(sub),
                        )
                    }),
            )
            .child(switch)
    }
}
