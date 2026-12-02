use crate::components::icon::{GlassIcon, GlassIconKind};
use crate::fonts::ui_font;
use crate::style::{GlassPalette, with_alpha};
use gpui::{
    AnyView, App, AppContext as _, ClickEvent, Context, ElementId, InteractiveElement, IntoElement,
    ParentElement, Render, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassButtonVariant {
    #[default]
    Secondary,
    Primary,
    Danger,
    Ghost,
}

#[derive(IntoElement)]
pub struct GlassButton {
    id: ElementId,
    label: SharedString,
    palette: GlassPalette,
    variant: GlassButtonVariant,
    small: bool,
    disabled: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl GlassButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        palette: GlassPalette,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            palette,
            variant: GlassButtonVariant::Secondary,
            small: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn primary(mut self) -> Self {
        self.variant = GlassButtonVariant::Primary;
        self
    }

    pub fn danger(mut self) -> Self {
        self.variant = GlassButtonVariant::Danger;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.variant = GlassButtonVariant::Ghost;
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

impl RenderOnce for GlassButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let (bg, hover_bg, border, text_color, bold) = match self.variant {
            GlassButtonVariant::Secondary => (
                p.control_fill,
                p.control_hover_fill,
                p.control_stroke,
                p.primary_text,
                false,
            ),
            GlassButtonVariant::Primary => (
                p.accent_fill,
                p.accent_hover_fill,
                p.accent_fill,
                p.accent_text_on_fill,
                true,
            ),
            GlassButtonVariant::Danger => (
                p.danger_hover_fill,
                with_alpha(p.danger_hover_fill, 0.9),
                p.danger_hover_fill,
                p.item_hover_text,
                true,
            ),
            GlassButtonVariant::Ghost => (
                gpui::transparent_black(),
                p.control_hover_fill,
                gpui::transparent_black(),
                p.secondary_text,
                false,
            ),
        };

        let (px_pad, py_pad, font_sz) = if self.small {
            (px(9.0), px(4.0), px(11.5))
        } else {
            (px(11.0), px(5.0), px(12.0))
        };

        let disabled = self.disabled;
        let on_click = self.on_click;

        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .px(px_pad)
            .py(py_pad)
            .rounded(px(8.0))
            .bg(if disabled { with_alpha(bg, 0.5) } else { bg })
            .border_1()
            .border_color(if disabled {
                with_alpha(border, 0.4)
            } else {
                border
            })
            .font(ui_font(bold))
            .text_size(font_sz)
            .text_color(if disabled {
                with_alpha(text_color, 0.5)
            } else {
                text_color
            })
            .when(!disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .when_some(on_click, |el, handler| {
                        el.on_click(move |ev, window, cx| handler(ev, window, cx))
                    })
            })
            .child(self.label)
    }
}

struct GlassTooltipView {
    text: SharedString,
    palette: GlassPalette,
}

impl Render for GlassTooltipView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(6.0))
            .bg(self.palette.overlay_fill(1.0))
            .border_1()
            .border_color(self.palette.overlay_stroke)
            .shadow_sm()
            .font(ui_font(false))
            .text_size(px(11.0))
            .text_color(self.palette.primary_text)
            .child(self.text.clone())
    }
}

pub fn make_glass_tooltip(
    text: SharedString,
    palette: GlassPalette,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| {
        cx.new(|_| GlassTooltipView {
            text: text.clone(),
            palette,
        })
        .into()
    }
}

/// Backgroundless icon button that reveals a rounded fill on hover/press, scaled by `alpha`.
#[derive(IntoElement)]
pub struct GlassIconButton {
    id: ElementId,
    icon: GlassIconKind,
    palette: GlassPalette,
    size: f32,
    icon_size: f32,
    active: bool,
    danger: bool,
    alpha: f32,
    tooltip: Option<SharedString>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl GlassIconButton {
    pub fn new(
        id: impl Into<ElementId>,
        icon: GlassIconKind,
        palette: GlassPalette,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            palette,
            size: 30.0,
            icon_size: 16.0,
            active: false,
            danger: false,
            alpha: 1.0,
            tooltip: None,
            on_click: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn alpha(mut self, alpha: f32) -> Self {
        self.alpha = alpha.clamp(0.0, 1.0);
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        let t: SharedString = tooltip.into();
        if !t.is_empty() {
            self.tooltip = Some(t);
        }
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

impl RenderOnce for GlassIconButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let alpha = self.alpha;
        let p = self.palette;
        let interactive = alpha > 0.04;

        let icon_color = with_alpha(
            if self.danger {
                p.danger_text
            } else if self.active {
                p.accent_fill
            } else {
                p.secondary_text
            },
            alpha,
        );
        let hover_fill = if self.danger {
            with_alpha(p.danger_text, 0.18 * alpha)
        } else {
            with_alpha(p.icon_button_hover_fill, alpha)
        };
        let active_fill = if self.danger {
            with_alpha(p.danger_text, 0.28 * alpha)
        } else {
            with_alpha(p.icon_button_pressed_fill, alpha)
        };

        let on_click = self.on_click;
        let tooltip = self.tooltip;

        div()
            .id(self.id)
            .size(px(self.size))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .rounded(px(8.0))
            .when(interactive, |el| {
                el.cursor_pointer()
                    .hover(move |s| s.bg(hover_fill))
                    .active(move |s| s.bg(active_fill))
                    .when_some(on_click, |el, handler| {
                        el.on_click(move |ev, window, cx| handler(ev, window, cx))
                    })
                    .when(alpha > 0.5, |el| {
                        el.when_some(tooltip, |el, tip| el.tooltip(make_glass_tooltip(tip, p)))
                    })
            })
            .when(alpha > 0.01, |el| {
                el.child(GlassIcon::new(self.icon, icon_color).size(px(self.icon_size)))
            })
    }
}
