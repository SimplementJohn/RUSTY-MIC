//! The small window that the icon near the clock opens.

use gpui_kit::{
    component::{
        button::{Button, ButtonVariants as _},
        menu::DropdownMenu as _,
    },
    prelude::*,
    *,
};
use win::i18n::tr;

use crate::{
    Model, icons,
    meter::Meters,
    preset_name, theme,
    view::{in_words, preset_menu},
};

pub struct Panel {
    model: Entity<Model>,
    meters: Entity<Meters>,
    _events: [Subscription; 2],
}

pub enum PanelEvent {
    /// The main window is wanted.
    WantsWindow,
    /// The user clicked elsewhere.
    Left,
}

impl EventEmitter<PanelEvent> for Panel {}

impl Panel {
    pub const SIZE: Size<Pixels> = size(px(330.), px(262.));

    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut was_active = false;
        let watch = cx.observe_window_activation(window, move |_, window, cx| {
            if window.is_window_active() {
                was_active = true;
            } else if was_active {
                cx.emit(PanelEvent::Left);
            }
        });
        Self {
            meters: cx.new(|cx| Meters::new(model.clone(), true, cx)),
            _events: [cx.observe(&model, |_, _, cx| cx.notify()), watch],
            model,
        }
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let (colour, state) = in_words(model);
        let name = model.microphone().map(|device| device.name.clone()).unwrap_or_default();
        let (is_muted, preset) = (model.is_muted, preset_name(model.preset()));
        let has_changes = model.has_changes();
        let output = model.output_name();
        let this = self.model.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_between()
            .p(px(16.))
            .border_1()
            .border_color(theme::card_border())
            .bg(theme::card())
            .text_color(theme::text())
            .font_family(theme::FONT)
            .text_size(px(14.))
            .child(
                div()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(div().size(px(9.)).flex_none().rounded_full().bg(colour))
                            .child(div().truncate().font_weight(FontWeight::SEMIBOLD).child(state)),
                    )
                    .child(div().truncate().text_color(theme::faint()).child(name)),
            )
            .children(output.map(|(name, _)| {
                div()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::faint())
                            .child(tr("À sélectionner dans vos applications", "To select in your programs")),
                    )
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::accent())
                            .child(name),
                    )
            }))
            .child(self.meters.clone())
            .child(
                Button::new("preset")
                    .w_full()
                    .label(if has_changes { format!("{preset} •") } else { preset })
                    .dropdown_caret(true)
                    .dropdown_menu(move |menu, _, cx| preset_menu(&this, menu, cx).max_h(px(150.))),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        Button::new("mute")
                            .flex_1()
                            .icon(icons::microphone(is_muted))
                            .label(if is_muted {
                                tr("Rétablir", "Unmute")
                            } else {
                                tr("Couper", "Mute")
                            })
                            .when(is_muted, |button| button.danger())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.model.update(cx, |model, cx| model.set_muted(!is_muted, cx));
                            })),
                    )
                    .child(
                        Button::new("open")
                            .flex_1()
                            .label(tr("Réglages", "Settings"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::WantsWindow))),
                    ),
            )
    }
}
