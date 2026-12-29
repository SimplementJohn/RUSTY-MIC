//! The questions of the main window.

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    component::{
        WindowExt as _,
        button::ButtonVariant,
        dialog::DialogButtonProps,
        input::{Input, InputState},
    },
    prelude::*,
    *,
};
use win::i18n::tr;

/// Asks for a name. `take` gets it as it was typed.
pub fn ask_name(
    title: &'static str,
    ok: &'static str,
    first: String,
    take: impl Fn(String, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let input = cx.new(|cx| InputState::new(window, cx).default_value(first));
    let (is_first, take) = (Cell::new(true), Rc::new(take));
    window.open_dialog(cx, move |dialog, window, cx| {
        if is_first.replace(false) {
            input.update(cx, |input, cx| {
                input.focus(window, cx);
                input.select_all(window, cx);
            });
        }
        let (typed, take) = (input.clone(), take.clone());
        dialog
            .title(title)
            .w(px(380.))
            .child(Input::new(&input))
            .button_props(
                DialogButtonProps::default()
                    .ok_text(ok)
                    .cancel_text(tr("Annuler", "Cancel"))
                    .show_cancel(true),
            )
            .on_ok(move |_, _, cx| {
                let name = typed.read(cx).value().to_string();
                take(name, cx);
                true
            })
    });
}

pub fn ask(
    title: impl Into<SharedString>,
    text: impl Into<SharedString>,
    ok: &'static str,
    done: impl Fn(&mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (title, text, done) = (title.into(), text.into(), Rc::new(done));
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let done = done.clone();
        dialog
            .title(title.clone())
            .description(text.clone())
            .show_cancel(true)
            .ok_text(ok)
            .ok_variant(ButtonVariant::Danger)
            .cancel_text(tr("Annuler", "Cancel"))
            .on_ok(move |_, _, cx| {
                done(cx);
                true
            })
    });
}
