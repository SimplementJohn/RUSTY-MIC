//! A large button that is on or off: its name, its state in words, a colour and a switch. Nobody has to guess.

use gpui_kit::{
    component::{Icon, Sizable as _, button::Button},
    prelude::*,
    *,
};

use crate::theme;

pub struct Tile {
    pub id: &'static str,
    pub icon: Icon,
    pub name: &'static str,
    pub state: String,
    /// Of the state.
    pub colour: Rgba,
    pub is_on: bool,
}

impl Tile {
    pub fn button(self) -> Button {
        let tint = |share: f32| Rgba {
            a: share,
            ..self.colour
        };
        Button::new(self.id)
            .h(px(54.))
            .min_w_0()
            .px(px(10.))
            .bg(tint(0.12))
            .border_color(tint(0.55))
            .accessibility_label(format!("{} : {}", self.name, self.state))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .w_full()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(32.))
                            .rounded_full()
                            .bg(tint(0.22))
                            .text_color(self.colour)
                            .child(self.icon.small()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .items_start()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .line_height(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text())
                                    .child(self.name),
                            )
                            .child(
                                div()
                                    .max_w_full()
                                    .text_size(px(12.))
                                    .line_height(px(16.))
                                    .text_color(self.colour)
                                    .truncate()
                                    .child(self.state),
                            ),
                    )
                    .child(switch(self.is_on, self.colour)),
            )
    }
}

/// Only drawn: the whole tile takes the click.
fn switch(is_on: bool, colour: Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .w(px(34.))
        .h(px(18.))
        .p(px(2.))
        .rounded_full()
        .bg(if is_on { colour } else { theme::control_hover() })
        .when(is_on, |this| this.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(theme::text()))
}
