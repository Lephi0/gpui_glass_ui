use crate::components::icon::{GlassIcon, GlassIconKind};
use crate::fonts::ui_font;
use crate::style::GlassPalette;
use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, WindowControlArea, div,
    prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

pub const GLASS_TITLEBAR_HEIGHT: f32 = 46.0;

#[derive(IntoElement)]
pub struct GlassTitlebar {
    title: SharedString,
    palette: GlassPalette,
    badge: Option<GlassIconKind>,
    on_close: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl GlassTitlebar {
    pub fn new(title: impl Into<SharedString>, palette: GlassPalette) -> Self {
        Self {
            title: title.into(),
            palette,
            badge: None,
            on_close: None,
        }
    }

    pub fn with_badge(mut self, badge: GlassIconKind) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlassTitlebar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let on_close = self.on_close;

        div()
            .w_full()
            .h(px(GLASS_TITLEBAR_HEIGHT))
            .flex()
            .items_center()
            .justify_between()
            .px(px(16.0))
            .border_b_1()
            .border_color(p.divider)
            .child(
                div()
                    .id("glass_titlebar_drag")
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .window_control_area(WindowControlArea::Drag)
                    .when_some(self.badge, |el, badge| {
                        el.child(GlassIcon::new(badge, p.primary_text).size(px(22.0)))
                    })
                    .child(
                        div()
                            .font(ui_font(false))
                            .text_size(px(14.5))
                            .text_color(p.primary_text)
                            .child(self.title),
                    ),
            )
            .child(
                div()
                    .id("glass_titlebar_close")
                    .size(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.danger_hover_fill))
                    .when_some(on_close, |el, handler| {
                        el.on_click(move |ev, window, cx| handler(ev, window, cx))
                    })
                    .child(GlassIcon::new(GlassIconKind::Close, p.secondary_text).size(px(14.0))),
            )
    }
}
