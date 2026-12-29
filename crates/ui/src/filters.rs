//! The list of the filters, in the order the sound passes them.

use dsp::{Kind, Slot};
use gpui_kit::{
    component::{
        Icon, IconName, Sizable as _,
        button::{Button, ButtonVariants as _},
        menu::{DropdownMenu as _, PopupMenuItem},
        switch::Switch,
    },
    prelude::*,
    *,
};
use win::i18n::tr;

use crate::{Model, ModelEvent, icons, theme};

pub struct FilterList {
    model: Entity<Model>,
    selected: usize,
    _replaced: Subscription,
}

/// The place of the chosen filter.
pub struct Selected(pub Option<usize>);

impl EventEmitter<Selected> for FilterList {}

impl FilterList {
    pub fn new(model: Entity<Model>, cx: &mut Context<Self>) -> Self {
        let replaced = cx.subscribe(&model, |this, _, event, cx| {
            if matches!(event, ModelEvent::Replaced) {
                this.select(this.selected, cx);
            }
        });
        Self {
            model,
            selected: 0,
            _replaced: replaced,
        }
    }

    pub fn selected(&self, cx: &App) -> Option<usize> {
        let count = self.model.read(cx).filters().len();
        count.checked_sub(1).map(|last| self.selected.min(last))
    }

    pub fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        self.selected = index;
        self.selected = self.selected(cx).unwrap_or(0);
        cx.emit(Selected(self.selected(cx)));
        cx.notify();
    }

    fn edit(&self, edit: impl FnOnce(&mut Vec<Slot>), cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| model.edit_filters(edit, cx));
    }

    pub fn add(&mut self, kind: Kind, cx: &mut Context<Self>) {
        let slot = Slot::new(kind.default_filter());
        let count = self.model.read(cx).filters().len();
        // Nothing should come after a limiter, unless the user puts it there.
        let ends_with_limiter = self
            .model
            .read(cx)
            .filters()
            .last()
            .is_some_and(|slot| slot.filter.kind() == Kind::Limiter);
        let place = if ends_with_limiter { count - 1 } else { count };
        self.edit(|slots| slots.insert(place, slot), cx);
        self.select(place, cx);
    }

    pub fn remove(&mut self, cx: &mut Context<Self>) {
        if let Some(index) = self.selected(cx) {
            self.edit(|slots| _ = slots.remove(index), cx);
        }
    }

    /// One place up or down.
    pub fn shift(&mut self, is_up: bool, cx: &mut Context<Self>) {
        let count = self.model.read(cx).filters().len();
        let Some(index) = self.selected(cx) else { return };
        let target = if is_up { index.checked_sub(1) } else { Some(index + 1) };
        if let Some(target) = target.filter(|target| *target < count) {
            self.edit(|slots| slots.swap(index, target), cx);
            self.select(target, cx);
        }
    }

    pub fn toggle(&mut self, index: usize, cx: &mut Context<Self>) {
        self.edit(|slots| slots[index].on = !slots[index].on, cx);
    }

    fn row(&self, index: usize, slot: Slot, is_selected: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let (french, english) = slot.filter.kind().name();
        div()
            .id(("filter", index))
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(36.))
            .px(px(6.))
            .rounded(px(5.))
            .cursor_pointer()
            .when(is_selected, |this| this.bg(theme::selected()))
            .when(!is_selected, |this| this.hover(|style| style.bg(theme::control())))
            .when(!slot.on, |this| this.text_color(theme::faint()))
            .child(
                Switch::new(("on", index))
                    .small()
                    .checked(slot.on)
                    .accessibility_label(tr(french, english))
                    .tooltip(if slot.on {
                        tr("Désactiver", "Turn off")
                    } else {
                        tr("Activer", "Turn on")
                    })
                    .on_click(cx.listener(move |this, _: &bool, _, cx| {
                        cx.stop_propagation();
                        this.toggle(index, cx);
                    })),
            )
            .child(tr(french, english))
            .on_click(cx.listener(move |this, _, _, cx| this.select(index, cx)))
    }
}

impl Render for FilterList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let slots = self.model.read(cx).filters().to_vec();
        let selected = self.selected(cx);
        let this = cx.weak_entity();
        let add = Button::new("add")
            .icon(IconName::Plus)
            .label(tr("Ajouter", "Add"))
            .tooltip(tr("Ajouter un filtre", "Add a filter"))
            .dropdown_menu(move |mut menu, _, _| {
                for kind in Kind::ALL {
                    let this = this.clone();
                    let (french, english) = kind.name();
                    let item = PopupMenuItem::new(tr(french, english))
                        .on_click(move |_, _, cx| _ = this.update(cx, |this, cx| this.add(kind, cx)));
                    menu = menu.item(item);
                }
                menu
            });
        let tool = |id: &'static str, icon: Icon, tip: &'static str| Button::new(id).ghost().icon(icon).tooltip(tip);
        div()
            .flex()
            .flex_col()
            .h_full()
            .child(
                div()
                    .id("filters")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .children(
                        slots
                            .iter()
                            .enumerate()
                            .map(|(index, slot)| self.row(index, *slot, selected == Some(index), cx)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(2.))
                    .pt(px(8.))
                    .child(add)
                    .child(div().flex_1())
                    .child(
                        tool("remove", icons::trash(), tr("Supprimer le filtre", "Remove the filter"))
                            .on_click(cx.listener(|this, _, _, cx| this.remove(cx))),
                    )
                    .child(
                        tool("up", IconName::ChevronUp.into(), tr("Monter", "Move up"))
                            .on_click(cx.listener(|this, _, _, cx| this.shift(true, cx))),
                    )
                    .child(
                        tool("down", IconName::ChevronDown.into(), tr("Descendre", "Move down"))
                            .on_click(cx.listener(|this, _, _, cx| this.shift(false, cx))),
                    ),
            )
    }
}
