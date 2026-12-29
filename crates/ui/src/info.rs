//! A small "i" beside a word, which explains it under the mouse.

use gpui_kit::{
    component::{Sizable as _, tooltip::Tooltip},
    prelude::*,
    *,
};

use crate::{icons, theme};

pub(crate) fn info(id: impl Into<ElementId>, text: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .text_color(theme::faint())
        .hover(|style| style.text_color(theme::accent()))
        .child(icons::info().xsmall())
        // Long texts go over several lines.
        .tooltip(move |window, cx| {
            Tooltip::element(move |_, _| div().max_w(px(300.)).py(px(4.)).child(text)).build(window, cx)
        })
}
