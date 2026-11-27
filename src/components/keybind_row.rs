use crate::components::button::GlassButton;
use crate::components::text_input::GlassTextInput;
use crate::fonts::ui_font;
use crate::style::GlassPalette;
use gpui::{
    App, ElementId, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeybindRowAction {
    Apply(String),
    ToggleRecord,
    Reset,
}

/// Reusable shortcut-editing row combining a `GlassTextInput` and `GlassButton`s.
#[derive(IntoElement)]
pub struct GlassKeybindRow {
    id: ElementId,
    palette: GlassPalette,
    label: SharedString,
    subtitle: Option<SharedString>,
    input: Entity<GlassTextInput>,
    current_value: String,
    is_recording: bool,
    default_val: SharedString,
    on_action: Option<Rc<dyn Fn(KeybindRowAction, &mut Window, &mut App)>>,
}

impl GlassKeybindRow {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<ElementId>,
        palette: GlassPalette,
        label: impl Into<SharedString>,
        input: Entity<GlassTextInput>,
        current_value: impl Into<String>,
        is_recording: bool,
        default_val: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            palette,
            label: label.into(),
            subtitle: None,
            input,
            current_value: current_value.into(),
            is_recording,
            default_val: default_val.into(),
            on_action: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn on_action(
        mut self,
        handler: impl Fn(KeybindRowAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for GlassKeybindRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let base_id = self.id;
        let on_action = self.on_action;
        let input_entity = self.input.clone();
        let is_default = self
            .current_value
            .trim()
            .eq_ignore_ascii_case(self.default_val.as_ref());

        let apply_btn = {
            let input_for_apply = input_entity.clone();
            let on_action = on_action.clone();
            GlassButton::new((base_id.clone(), "apply"), "Apply", p)
                .small()
                .on_click(move |_, window, cx| {
                    let val = input_for_apply.read(cx).text().trim().to_string();
                    if let Some(ref cb) = on_action {
                        cb(KeybindRowAction::Apply(val), window, cx);
                    }
                })
        };

        let rec_btn = {
            let on_action = on_action.clone();
            let btn = if self.is_recording {
                GlassButton::new((base_id.clone(), "rec"), "Press... (Esc)", p)
                    .danger()
                    .small()
            } else {
                GlassButton::new((base_id.clone(), "rec"), "Record", p).small()
            };
            btn.on_click(move |_, window, cx| {
                if let Some(ref cb) = on_action {
                    cb(KeybindRowAction::ToggleRecord, window, cx);
                }
            })
        };

        let reset_btn = (!is_default).then(|| {
            let on_action = on_action.clone();
            GlassButton::new((base_id.clone(), "reset"), "Reset", p)
                .small()
                .on_click(move |_, window, cx| {
                    if let Some(ref cb) = on_action {
                        cb(KeybindRowAction::Reset, window, cx);
                    }
                })
        });

        let _ = cx;

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(
                        div()
                            .font(ui_font(false))
                            .text_size(px(12.5))
                            .text_color(p.primary_text)
                            .child(self.label),
                    )
                    .when_some(self.subtitle, |el, sub| {
                        el.child(
                            div()
                                .font(ui_font(false))
                                .text_size(px(10.5))
                                .text_color(p.muted_text)
                                .child(sub),
                        )
                    }),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(div().flex_1().min_w(px(96.0)).child(self.input))
                    .child(apply_btn)
                    .child(rec_btn)
                    .when_some(reset_btn, |el, btn| el.child(btn)),
            )
    }
}
