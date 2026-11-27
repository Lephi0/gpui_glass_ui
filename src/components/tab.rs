use crate::components::icon::{GlassIcon, GlassIconKind};
use crate::fonts::ui_font;
use crate::style::GlassPalette;
use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

#[derive(Clone)]
pub struct GlassTabItem<T: Copy + PartialEq + 'static> {
    pub value: T,
    pub label: SharedString,
    pub icon: Option<GlassIconKind>,
}

impl<T: Copy + PartialEq + 'static> GlassTabItem<T> {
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

/// Recessed glass pill tab bar with optional icons beside each tab label.
#[derive(IntoElement)]
pub struct GlassTabBar<T: Copy + PartialEq + 'static> {
    id: ElementId,
    tabs: Vec<GlassTabItem<T>>,
    active: T,
    palette: GlassPalette,
    on_change: Option<Rc<dyn Fn(T, &mut Window, &mut App)>>,
}

impl<T: Copy + PartialEq + 'static> GlassTabBar<T> {
    pub fn new(
        id: impl Into<ElementId>,
        tabs: Vec<GlassTabItem<T>>,
        active: T,
        palette: GlassPalette,
    ) -> Self {
        Self {
            id: id.into(),
            tabs,
            active,
            palette,
            on_change: None,
        }
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl<T: Copy + PartialEq + 'static> RenderOnce for GlassTabBar<T> {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let active = self.active;
        let on_change = self.on_change;
        let base_id = self.id;

        div()
            .id(base_id.clone())
            .w_full()
            .h(px(34.0))
            .p(px(3.0))
            .flex()
            .items_center()
            .gap(px(3.0))
            .rounded(px(10.0))
            .bg(p.segment_track_fill)
            .border_1()
            .border_color(p.divider)
            .children(self.tabs.into_iter().enumerate().map(|(idx, item)| {
                let is_active = item.value == active;
                let text_color = if is_active {
                    p.primary_text
                } else {
                    p.secondary_text
                };
                let val = item.value;
                let on_change = on_change.clone();

                div()
                    .id(SharedString::from(format!("{base_id:?}_tab_{idx}")))
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .when(is_active, |el| {
                        el.bg(p.segment_active_fill)
                            .border_1()
                            .border_color(p.card_stroke)
                    })
                    .when(!is_active, |el| {
                        el.hover(move |s| s.bg(p.control_hover_fill).text_color(p.primary_text))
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
                        el.child(GlassIcon::new(icon, text_color).size(px(13.0)))
                    })
                    .child(item.label)
            }))
    }
}

/// Recessed segmented pill selector with accent-filled active pill.
#[derive(IntoElement)]
pub struct GlassSegmentedControl<T: Copy + PartialEq + 'static> {
    id: ElementId,
    options: Vec<(T, SharedString)>,
    current: Option<T>,
    palette: GlassPalette,
    on_select: Option<Rc<dyn Fn(T, &mut Window, &mut App)>>,
}

impl<T: Copy + PartialEq + 'static> GlassSegmentedControl<T> {
    pub fn new(
        id: impl Into<ElementId>,
        options: Vec<(T, impl Into<SharedString>)>,
        current: Option<T>,
        palette: GlassPalette,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().map(|(v, l)| (v, l.into())).collect(),
            current,
            palette,
            on_select: None,
        }
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl<T: Copy + PartialEq + 'static> RenderOnce for GlassSegmentedControl<T> {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let current = self.current;
        let on_select = self.on_select;
        let base_id = self.id;

        div()
            .id(base_id.clone())
            .w_full()
            .h(px(30.0))
            .p(px(2.5))
            .flex()
            .items_center()
            .gap(px(2.5))
            .rounded(px(8.0))
            .bg(p.segment_track_fill)
            .border_1()
            .border_color(p.divider)
            .children(self.options.into_iter().enumerate().map(|(idx, (val, label))| {
                let is_selected = current == Some(val);
                let text_color = if is_selected {
                    p.accent_text_on_fill
                } else {
                    p.secondary_text
                };
                let on_select = on_select.clone();

                div()
                    .id(SharedString::from(format!("{base_id:?}_tab_{idx}")))
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .when(is_selected, |el| el.bg(p.accent_fill))
                    .when(!is_selected, |el| {
                        el.hover(move |s| s.bg(p.control_hover_fill).text_color(p.primary_text))
                    })
                    .font(ui_font(is_selected))
                    .text_size(px(12.0))
                    .text_color(text_color)
                    .when_some(on_select, |el, handler| {
                        el.on_click(move |_, window, cx| {
                            if current != Some(val) {
                                handler(val, window, cx);
                            }
                        })
                    })
                    .child(label)
            }))
    }
}
