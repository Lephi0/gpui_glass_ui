use crate::components::icon::{GlassIcon, GlassIconKind};
use crate::components::text_input::GlassTextInput;
use crate::fonts::ui_font;
use crate::style::{GlassPalette, with_alpha};
use gpui::{
    Anchor, App, AppContext as _, Bounds, Context, ElementId, Entity, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Render,
    SharedString, StatefulInteractiveElement, Styled, Window, anchored, canvas, deferred, div,
    point, prelude::FluentBuilder as _, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// Option entry displayed inside a [`GlassDropdown`] menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlassDropdownOption {
    pub value: String,
    pub label: String,
    pub secondary: Option<String>,
}

impl GlassDropdownOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            secondary: None,
        }
    }

    pub fn secondary(mut self, text: impl Into<String>) -> Self {
        self.secondary = Some(text.into());
        self
    }
}

/// Filters dropdown options case-insensitively, ranking prefix matches on `label` first.
pub fn filter_dropdown_options<'a>(
    options: &'a [GlassDropdownOption],
    query: &str,
) -> Vec<&'a GlassDropdownOption> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return options.iter().collect();
    }
    let q = trimmed.to_ascii_lowercase();
    let mut prefix_matches = Vec::new();
    let mut other_matches = Vec::new();
    for opt in options {
        let label_lower = opt.label.to_ascii_lowercase();
        if label_lower.starts_with(&q) {
            prefix_matches.push(opt);
        } else if label_lower.contains(&q)
            || opt
                .secondary
                .as_deref()
                .is_some_and(|s| s.to_ascii_lowercase().contains(&q))
        {
            other_matches.push(opt);
        }
    }
    prefix_matches.extend(other_matches);
    prefix_matches
}

/// Reusable searchable glass input dropdown combining a `GlassTextInput` with a floating option menu.
pub struct GlassDropdown {
    id: ElementId,
    focus_handle: FocusHandle,
    input: Entity<GlassTextInput>,
    options: Vec<GlassDropdownOption>,
    selected_value: String,
    palette: GlassPalette,
    open: bool,
    filtering: bool,
    highlighted_index: usize,
    max_menu_height: f32,
    trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    on_select: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>,
}

impl GlassDropdown {
    pub fn new(
        id: impl Into<ElementId>,
        placeholder: impl Into<SharedString>,
        options: Vec<GlassDropdownOption>,
        selected_value: impl Into<String>,
        palette: GlassPalette,
        cx: &mut Context<Self>,
    ) -> Self {
        let selected_value = selected_value.into();
        let initial_label = options
            .iter()
            .find(|o| o.value.eq_ignore_ascii_case(&selected_value))
            .map(|o| o.label.clone())
            .unwrap_or_else(|| selected_value.clone());

        let weak = cx.entity().downgrade();
        let input = cx.new(|cx| {
            let weak_focus = weak.clone();
            let weak_change = weak.clone();
            let weak_submit = weak.clone();
            let weak_escape = weak;
            GlassTextInput::new(placeholder, initial_label, palette, cx)
                .borderless(true)
                .select_all_on_focus(true)
                .on_focus(move |_, cx| {
                    let _ = weak_focus.update(cx, |dd, cx| {
                        if !dd.open {
                            dd.open_menu(cx);
                        }
                    });
                })
                .on_change(move |_, _, cx| {
                    let _ = weak_change.update(cx, |dd, cx| {
                        dd.open = true;
                        dd.filtering = true;
                        dd.highlighted_index = 0;
                        cx.notify();
                    });
                })
                .on_submit(move |query, window, cx| {
                    let _ = weak_submit.update(cx, |dd, cx| {
                        if dd.open {
                            let chosen = {
                                let filtered = dd.filtered_options_for_query(query);
                                if filtered.is_empty() {
                                    None
                                } else {
                                    let idx = dd.highlighted_index.min(filtered.len() - 1);
                                    Some((filtered[idx].value.clone(), filtered[idx].label.clone()))
                                }
                            };
                            if let Some((val, lbl)) = chosen {
                                dd.select_option(val, lbl, window, cx);
                            }
                        } else {
                            dd.open_menu(cx);
                        }
                    });
                })
                .on_escape(move |window, cx| {
                    weak_escape
                        .update(cx, |dd, cx| {
                            if dd.open {
                                dd.close_and_restore(true, window, cx);
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false)
                })
        });

        Self {
            id: id.into(),
            focus_handle: cx.focus_handle(),
            input,
            options,
            selected_value,
            palette,
            open: false,
            filtering: false,
            highlighted_index: 0,
            max_menu_height: 210.0,
            trigger_bounds: Rc::new(Cell::new(None)),
            on_select: None,
        }
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn max_menu_height(mut self, height: f32) -> Self {
        self.max_menu_height = height.max(80.0);
        self
    }

    pub fn selected_value(&self) -> &str {
        &self.selected_value
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            self.filtering = false;
            self.restore_input_label(cx);
            cx.notify();
        }
    }

    pub fn set_selected(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let next = value.into();
        let changed = !self.selected_value.eq_ignore_ascii_case(&next);
        self.selected_value = next;
        if !self.open {
            self.restore_input_label(cx);
        }
        if changed {
            cx.notify();
        }
    }

    pub fn set_palette(&mut self, palette: GlassPalette, cx: &mut Context<Self>) {
        let changed = self.palette != palette;
        self.palette = palette;
        self.input.update(cx, |inp, cx| inp.set_palette(palette, cx));
        if changed {
            cx.notify();
        }
    }

    fn selected_label(&self) -> &str {
        self.options
            .iter()
            .find(|o| o.value.eq_ignore_ascii_case(&self.selected_value))
            .map(|o| o.label.as_str())
            .unwrap_or(&self.selected_value)
    }

    fn selected_option_index(&self) -> usize {
        self.options
            .iter()
            .position(|o| o.value.eq_ignore_ascii_case(&self.selected_value))
            .unwrap_or(0)
    }

    fn set_input_text_deferred(&self, text: String, cx: &mut App) {
        let input = self.input.clone();
        cx.defer(move |cx| {
            input.update(cx, |inp, cx| inp.set_text(text, cx));
        });
    }

    fn restore_input_label(&self, cx: &mut App) {
        let label = self.selected_label().to_string();
        self.set_input_text_deferred(label, cx);
    }

    fn open_menu(&mut self, cx: &mut Context<Self>) {
        self.open = true;
        self.filtering = false;
        self.highlighted_index = self.selected_option_index();
        cx.notify();
    }

    fn close_and_restore(
        &mut self,
        focus_wrapper: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open = false;
        self.filtering = false;
        self.restore_input_label(cx);
        if focus_wrapper {
            window.focus(&self.focus_handle, cx);
        }
        cx.notify();
    }

    fn filtered_options_for_query(&self, query: &str) -> Vec<&GlassDropdownOption> {
        if self.filtering {
            filter_dropdown_options(&self.options, query)
        } else {
            self.options.iter().collect()
        }
    }

    fn filtered_options(&self, cx: &App) -> Vec<&GlassDropdownOption> {
        if self.filtering {
            filter_dropdown_options(&self.options, self.input.read(cx).text())
        } else {
            self.options.iter().collect()
        }
    }

    fn select_option(
        &mut self,
        value: String,
        label: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_value = value.clone();
        self.open = false;
        self.filtering = false;
        self.set_input_text_deferred(label, cx);
        window.focus(&self.focus_handle, cx);
        if let Some(cb) = self.on_select.clone() {
            cb(&value, window, cx);
        }
        cx.notify();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        if ks.modifiers.control || ks.modifiers.alt || ks.modifiers.platform {
            return;
        }
        match ks.key.as_str() {
            "down" => {
                if !self.open {
                    self.open_menu(cx);
                } else {
                    let len = self.filtered_options(cx).len();
                    if len > 0 {
                        self.highlighted_index = (self.highlighted_index + 1) % len;
                    }
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "up" => {
                if !self.open {
                    self.open_menu(cx);
                } else {
                    let len = self.filtered_options(cx).len();
                    if len > 0 {
                        self.highlighted_index = if self.highlighted_index == 0 {
                            len - 1
                        } else {
                            self.highlighted_index - 1
                        };
                    }
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "escape" => {
                if self.open {
                    self.close_and_restore(true, window, cx);
                    cx.stop_propagation();
                }
            }
            _ => {}
        }
    }
}

impl Focusable for GlassDropdown {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for GlassDropdown {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let entity = cx.entity().clone();
        let input_focused = self.input.read(cx).is_focused(window);
        let active_border = self.open || input_focused;
        let tb_tracker = Rc::clone(&self.trigger_bounds);

        let menu_layer = self.open.then(|| {
            let filtered: Vec<(String, String, Option<String>)> = self
                .filtered_options(cx)
                .into_iter()
                .map(|o| (o.value.clone(), o.label.clone(), o.secondary.clone()))
                .collect();
            let highlighted_idx = if filtered.is_empty() {
                0
            } else {
                self.highlighted_index.min(filtered.len() - 1)
            };
            let menu_w = self
                .trigger_bounds
                .get()
                .map(|b| b.size.width)
                .unwrap_or_else(|| px(240.0));
            let trigger_bounds_for_out = self.trigger_bounds.get();
            let entity_for_out = entity.clone();

            let mut anchored_el = anchored()
                .anchor(Anchor::TopLeft)
                .offset(point(px(0.0), px(4.0)))
                .snap_to_window_with_margin(px(8.0));
            if let Some(tb) = self.trigger_bounds.get() {
                anchored_el = anchored_el.attach(tb, Anchor::BottomLeft);
            }

            let list_content: gpui::AnyElement = if filtered.is_empty() {
                div()
                    .w_full()
                    .px(px(10.0))
                    .py(px(8.0))
                    .font(ui_font(false))
                    .text_size(px(12.0))
                    .text_color(p.muted_text)
                    .child("No matching options")
                    .into_any_element()
            } else {
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(filtered.into_iter().enumerate().map(|(idx, (val, lbl, sec))| {
                        let is_selected = val.eq_ignore_ascii_case(&self.selected_value);
                        let is_highlighted = idx == highlighted_idx;
                        let bg = if is_highlighted {
                            p.control_hover_fill
                        } else if is_selected {
                            with_alpha(p.accent_fill, 0.14)
                        } else {
                            gpui::transparent_black()
                        };
                        let entity_row = entity.clone();

                        div()
                            .id((self.id.clone(), format!("opt_{idx}")))
                            .w_full()
                            .h(px(28.0))
                            .px(px(8.0))
                            .rounded(px(6.0))
                            .bg(bg)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.item_hover_fill).text_color(p.item_hover_text))
                            .on_mouse_down(MouseButton::Left, {
                                let lbl_click = lbl.clone();
                                move |_, window, cx| {
                                    cx.stop_propagation();
                                    entity_row.update(cx, |dd, cx| {
                                        dd.select_option(val.clone(), lbl_click.clone(), window, cx);
                                    });
                                }
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font(ui_font(is_selected))
                                    .text_size(px(12.0))
                                    .text_color(p.primary_text)
                                    .child(lbl),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .flex_shrink_0()
                                    .when_some(sec, |el, meta| {
                                        el.child(
                                            div()
                                                .font(ui_font(false))
                                                .text_size(px(10.5))
                                                .text_color(p.muted_text)
                                                .child(meta),
                                        )
                                    })
                                    .when(is_selected, |el| {
                                        el.child(
                                            GlassIcon::new(GlassIconKind::Check, p.accent_fill)
                                                .size(px(12.0)),
                                        )
                                    }),
                            )
                    }))
                    .into_any_element()
            };

            deferred(
                anchored_el.child(
                    div()
                        .id((self.id.clone(), "menu"))
                        .w(menu_w)
                        .p(px(4.0))
                        .rounded(px(9.0))
                        .bg(p.overlay_fill(1.0))
                        .border_1()
                        .border_color(p.overlay_stroke)
                        .shadow_md()
                        .occlude()
                        .on_mouse_down_out(move |ev, _, cx| {
                            if trigger_bounds_for_out
                                .is_some_and(|tb| tb.contains(&ev.position))
                            {
                                return;
                            }
                            entity_for_out.update(cx, |dd, cx| {
                                dd.close(cx);
                            });
                        })
                        .child(
                            div()
                                .id((self.id.clone(), "menu_scroll"))
                                .w_full()
                                .max_h(px(self.max_menu_height))
                                .overflow_y_scroll()
                                .child(list_content),
                        ),
                ),
            )
            .with_priority(10)
        });

        div()
            .id(self.id.clone())
            .w_full()
            .relative()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .child(
                div()
                    .w_full()
                    .h(px(30.0))
                    .pl(px(8.0))
                    .pr(px(4.0))
                    .rounded(px(7.0))
                    .bg(p.input_fill)
                    .border_1()
                    .border_color(if active_border {
                        p.accent_fill
                    } else {
                        p.control_stroke
                    })
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .relative()
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                tb_tracker.set(Some(bounds));
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .items_center()
                            .child(self.input.clone()),
                    )
                    .child(
                        div()
                            .id((self.id.clone(), "chevron"))
                            .size(px(22.0))
                            .flex_shrink_0()
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.control_hover_fill))
                            .on_mouse_down(MouseButton::Left, {
                                let entity = entity.clone();
                                move |_, window, cx| {
                                    cx.stop_propagation();
                                    entity.update(cx, |dd, cx| {
                                        if dd.open {
                                            dd.close_and_restore(true, window, cx);
                                        } else {
                                            dd.open_menu(cx);
                                            dd.input.update(cx, |inp, cx| {
                                                inp.focus_and_select_all(window, cx);
                                            });
                                        }
                                    });
                                }
                            })
                            .child(
                                GlassIcon::new(
                                    if self.open {
                                        GlassIconKind::ChevronUp
                                    } else {
                                        GlassIconKind::ChevronDown
                                    },
                                    p.secondary_text,
                                )
                                .size(px(12.0)),
                            ),
                    ),
            )
            .when_some(menu_layer, |el, layer| el.child(layer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_options() -> Vec<GlassDropdownOption> {
        vec![
            GlassDropdownOption::new("Courier New", "Courier New").secondary("Monospace"),
            GlassDropdownOption::new("Consolas", "Consolas").secondary("Monospace"),
            GlassDropdownOption::new("Cascadia Mono", "Cascadia Mono").secondary("Monospace"),
            GlassDropdownOption::new("Segoe UI", "Segoe UI").secondary("Proportional"),
        ]
    }

    #[test]
    fn test_filter_dropdown_options() {
        let opts = sample_options();
        assert_eq!(filter_dropdown_options(&opts, "").len(), 4);
        assert_eq!(filter_dropdown_options(&opts, "   ").len(), 4);

        let c_matches: Vec<&str> = filter_dropdown_options(&opts, "con")
            .into_iter()
            .map(|o| o.label.as_str())
            .collect();
        assert_eq!(c_matches, vec!["Consolas"]);

        let mono_matches: Vec<&str> = filter_dropdown_options(&opts, "mono")
            .into_iter()
            .map(|o| o.label.as_str())
            .collect();
        assert_eq!(
            mono_matches,
            vec!["Courier New", "Consolas", "Cascadia Mono"]
        );

        // Prefix match ("co") ranks Consolas & Courier New in order before secondary-only matches.
        let co_matches: Vec<&str> = filter_dropdown_options(&opts, "co")
            .into_iter()
            .map(|o| o.label.as_str())
            .collect();
        assert_eq!(co_matches, vec!["Courier New", "Consolas"]);

        assert!(filter_dropdown_options(&opts, "zzz").is_empty());
    }
}
