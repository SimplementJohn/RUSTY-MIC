//! The small window that the icon near the clock opens.

use gpui_kit::{
    component::{
        Icon, Sizable as _,
        button::{Button, ButtonVariants as _},
        menu::DropdownMenu as _,
    },
    prelude::*,
    *,
};
use win::i18n::tr;

use crate::{
    Model,
    curve::Curve,
    icons, info, preset_name, theme,
    updates::State,
    view::{in_words, mute_tile, preset_menu},
};

pub struct Panel {
    model: Entity<Model>,
    curve: Entity<Curve>,
    _events: [Subscription; 3],
}

pub enum PanelEvent {
    /// The main window is wanted.
    WantsWindow,
    /// The user clicked elsewhere.
    Left,
    /// The user sent it away.
    Hides,
}

impl EventEmitter<PanelEvent> for Panel {}

impl Panel {
    pub const SIZE: Size<Pixels> = size(px(330.), px(264.));

    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut was_active = false;
        let watch = cx.observe_window_activation(window, move |_, window, cx| {
            if window.is_window_active() {
                was_active = true;
            } else if was_active {
                cx.emit(PanelEvent::Left);
            }
        });
        let updates = model.read(cx).updates.clone();
        Self {
            curve: cx.new(|cx| Curve::new(model.clone(), true, cx)),
            _events: [
                cx.observe(&model, |_, _, cx| cx.notify()),
                cx.observe(&updates, |_, _, cx| cx.notify()),
                watch,
            ],
            model,
        }
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let (colour, state) = in_words(model);
        let preset = model.preset().to_owned();
        let has_changes = model.has_changes();
        let output = model.output_name();
        let this = self.model.clone();
        let updates = model.updates.clone();
        let read = updates.read(cx);
        // It takes the place of the name: whoever sees only this window would else stay on the old version.
        let ready = matches!(read.strip(), Some(State::Ready(_)))
            .then(|| read.in_words())
            .flatten();
        let has_update = ready.is_some();
        let tool = |id: &'static str, icon: Icon, tip: &'static str| {
            Button::new(id)
                .ghost()
                .small()
                .icon(icon)
                .tooltip(tip)
                .accessibility_label(tip)
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_between()
            .p(px(12.))
            .bg(theme::card())
            .text_color(theme::text())
            .font_family(theme::FONT)
            .text_size(px(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(div().size(px(9.)).flex_none().rounded_full().bg(colour))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(state),
                    )
                    .child(
                        tool("open", icons::enlarge(), tr("Ouvrir les réglages", "Open the settings"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::WantsWindow))),
                    )
                    .child(
                        tool(
                            "hide",
                            icons::close(),
                            tr("Masquer : les filtres continuent", "Hide: the filters go on"),
                        )
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Hides))),
                    ),
            )
            .child(self.curve.clone())
            .child(
                Button::new("preset")
                    .w_full()
                    .icon(icons::preset(&preset))
                    .label(if has_changes {
                        format!("{} •", preset_name(&preset))
                    } else {
                        preset_name(&preset)
                    })
                    .dropdown_caret(true)
                    .dropdown_menu(move |menu, _, cx| preset_menu(&this, menu, cx).max_h(px(170.))),
            )
            .child(mute_tile(model).w_full().on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |model, cx| model.set_muted(!model.is_muted, cx));
            })))
            .children(ready.map(|text| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .child(div().flex_1().min_w_0().truncate().child(text))
                    .child(
                        Button::new("update")
                            .primary()
                            .xsmall()
                            .label(tr("Redémarrer", "Restart"))
                            .on_click(move |_, _, cx| updates.update(cx, |updates, cx| updates.go_on(cx))),
                    )
            }))
            .children(output.filter(|_| !has_update).map(|(name, _)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .child(
                        div()
                            .flex_none()
                            .text_color(theme::faint())
                            .child(tr("À sélectionner :", "To select:")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::accent())
                            .child(name),
                    )
                    .child(info(
                        "about-output",
                        tr(
                            "Choisissez ce micro dans Discord, Teams, OBS… à la place du vôtre.",
                            "Choose this microphone in Discord, Teams, OBS… instead of yours.",
                        ),
                    ))
            }))
    }
}
