use crate::components::icon::{GlassIcon, GlassIconKind};
use crate::fonts::ui_font;
use crate::style::{GlassPalette, with_alpha};
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _,
    px, transparent_black,
};
use std::rc::Rc;

pub const DEFAULT_GLASS_SIDEBAR_WIDTH: f32 = 176.0;
pub const MIN_GLASS_SIDEBAR_WIDTH: f32 = 112.0;

#[derive(Clone)]
pub struct GlassSidebarItem<T: Copy + PartialEq + 'static> {
    pub value: T,
    pub label: SharedString,
    pub icon: Option<GlassIconKind>,
}

impl<T: Copy + PartialEq + 'static> GlassSidebarItem<T> {
    pub fn new(value: T, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            icon: None,
        }
    }

    pub fn with_icon(mut self, icon: GlassIconKind) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Recessed vertical sidebar navigation rail with optional header, icons, active indicator, and footer.
#[derive(IntoElement)]
pub struct GlassSidebar<T: Copy + PartialEq + 'static> {
    id: ElementId,
    items: Vec<GlassSidebarItem<T>>,
    active: T,
    palette: GlassPalette,
    width: f32,
    header: Option<SharedString>,
    footer: Option<AnyElement>,
    on_change: Option<Rc<dyn Fn(T, &mut Window, &mut App)>>,
}

impl<T: Copy + PartialEq + 'static> GlassSidebar<T> {
    pub fn new(
        id: impl Into<ElementId>,
        items: Vec<GlassSidebarItem<T>>,
        active: T,
        palette: GlassPalette,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            active,
            palette,
            width: DEFAULT_GLASS_SIDEBAR_WIDTH,
            header: None,
            footer: None,
            on_change: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(MIN_GLASS_SIDEBAR_WIDTH);
        self
    }

    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl<T: Copy + PartialEq + 'static> RenderOnce for GlassSidebar<T> {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let active = self.active;
        let on_change = self.on_change;
        let base_id = self.id;
        let sidebar_bg = if p.is_light {
            p.segment_track_fill
        } else {
            with_alpha(p.segment_track_fill, 0.65)
        };

        div()
            .id(base_id.clone())
            .w(px(self.width))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .px(px(10.0))
            .py(px(12.0))
            .bg(sidebar_bg)
            .border_r_1()
            .border_color(p.divider)
            .when_some(self.header, |el, header| {
                el.child(
                    div()
                        .px(px(10.0))
                        .pb(px(8.0))
                        .font(ui_font(true))
                        .text_size(px(11.0))
                        .text_color(p.muted_text)
                        .child(header),
                )
            })
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .children(self.items.into_iter().enumerate().map(|(idx, item)| {
                        let is_active = item.value == active;
                        let icon_color = if is_active {
                            p.accent_fill
                        } else {
                            p.secondary_text
                        };
                        let text_color = if is_active {
                            p.primary_text
                        } else {
                            p.secondary_text
                        };
                        let val = item.value;
                        let on_change = on_change.clone();

                        div()
                            .id(SharedString::from(format!("{base_id:?}_item_{idx}")))
                            .relative()
                            .w_full()
                            .h(px(34.0))
                            .px(px(10.0))
                            .flex()
                            .items_center()
                            .gap(px(9.0))
                            .rounded(px(8.0))
                            .border_1()
                            .cursor_pointer()
                            .when(is_active, |el| {
                                el.bg(p.segment_active_fill)
                                    .border_color(p.card_stroke)
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(0.0))
                                            .top(px(8.0))
                                            .w(px(3.0))
                                            .h(px(16.0))
                                            .rounded(px(1.5))
                                            .bg(p.accent_fill),
                                    )
                            })
                            .when(!is_active, |el| {
                                el.border_color(transparent_black()).hover(move |s| {
                                    s.bg(p.control_hover_fill).text_color(p.primary_text)
                                })
                            })
                            .font(ui_font(is_active))
                            .text_size(px(12.5))
                            .text_color(text_color)
                            .when_some(on_change, |el, handler| {
                                el.on_click(move |_, window, cx| {
                                    if val != active {
                                        handler(val, window, cx);
                                    }
                                })
                            })
                            .when_some(item.icon, |el, icon| {
                                el.child(GlassIcon::new(icon, icon_color).size(px(14.0)))
                            })
                            .child(item.label)
                    })),
            )
            .when_some(self.footer, |el, footer| {
                el.child(div().flex_1()).child(footer)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum DummyTab {
        One,
        Two,
    }

    #[test]
    fn test_glass_sidebar_item_construction() {
        let plain = GlassSidebarItem::new(DummyTab::One, "One");
        assert!(plain.icon.is_none());
        assert_eq!(plain.label.as_ref(), "One");

        let with_icon =
            GlassSidebarItem::new(DummyTab::Two, "Two").with_icon(GlassIconKind::Sliders);
        assert_eq!(with_icon.icon, Some(GlassIconKind::Sliders));
        assert_eq!(with_icon.label.as_ref(), "Two");
    }

    #[test]
    fn test_glass_sidebar_width_clamping() {
        let palette = GlassPalette::for_theme(false);
        let items = vec![GlassSidebarItem::new(DummyTab::One, "One")];

        let default_sb = GlassSidebar::new("sb_default", items.clone(), DummyTab::One, palette);
        assert_eq!(default_sb.width, DEFAULT_GLASS_SIDEBAR_WIDTH);

        let clamped_sb =
            GlassSidebar::new("sb_small", items.clone(), DummyTab::One, palette).width(40.0);
        assert_eq!(clamped_sb.width, MIN_GLASS_SIDEBAR_WIDTH);

        let wide_sb = GlassSidebar::new("sb_wide", items, DummyTab::One, palette).width(220.0);
        assert_eq!(wide_sb.width, 220.0);
    }
}
