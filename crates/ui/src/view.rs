//! The main window.

use dsp::built_in;
use gpui_kit::{
    component::{
        Disableable as _, IconName, Selectable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        menu::{DropdownMenu as _, PopupMenu, PopupMenuItem},
        notification::Notification,
    },
    prelude::*,
    *,
};
use win::i18n::tr;

use crate::{
    Condition, Model, ModelEvent, UpdateEvent, UpdateState, Updates,
    controls::Controls,
    curve::Curve,
    dialogs,
    filters::{FilterList, Selected},
    icons, preset_name, theme,
    tile::Tile,
};

/// The page of VB-CABLE. Its author asks that programs which need it name where it comes from.
pub const CABLE_PAGE: &str = "https://vb-audio.com/Cable/";

pub struct MainView {
    model: Entity<Model>,
    filters: Entity<FilterList>,
    controls: Entity<Controls>,
    curve: Entity<Curve>,
    _events: [Subscription; 5],
}

/// Of the condition: its colour and its words.
pub(crate) fn in_words(model: &Model) -> (Rgba, String) {
    let words = |french: &str, english: &str| tr(french, english).to_owned();
    match model.condition() {
        Condition::Works if model.is_muted => (theme::danger(), words("Micro coupé", "Muted")),
        Condition::Works if model.is_bypassed => (theme::warning(), words("Sans filtre", "Without filters")),
        Condition::Works | Condition::Demo => (
            theme::good(),
            words("Le micro est filtré", "The microphone is filtered"),
        ),
        Condition::Starting => (theme::warning(), words("Démarrage…", "Starting…")),
        Condition::NoMicrophone => (
            theme::danger(),
            words("Micro introuvable : branchez-le", "No microphone: plug it in"),
        ),
        Condition::NoCable => (theme::danger(), words("Micro virtuel absent", "No virtual microphone")),
        Condition::Waits(_) => (
            theme::warning(),
            words(
                "Appareil occupé ou débranché, nouvel essai…",
                "Device busy or unplugged, trying again…",
            ),
        ),
    }
}

/// The presets of the program, then those of the user.
pub(crate) fn preset_menu(model: &Entity<Model>, mut menu: PopupMenu, cx: &mut App) -> PopupMenu {
    let (current, mine) = {
        let model = model.read(cx);
        let mine: Vec<String> = model.presets.iter().map(|preset| preset.name.clone()).collect();
        (model.preset().to_owned(), mine)
    };
    let ours = built_in().into_iter().map(|preset| preset.name).collect();
    for names in [ours, mine] {
        if names.is_empty() {
            continue;
        }
        if !menu.is_empty() {
            menu = menu.separator();
        }
        for name in names {
            let model = model.clone();
            let item = PopupMenuItem::new(preset_name(&name))
                .checked(name == current)
                .on_click(move |_, _, cx| model.update(cx, |model, cx| model.ask_for_preset(name.clone(), cx)));
            menu = menu.item(item);
        }
    }
    menu.scrollable(true).max_h(px(420.))
}

impl MainView {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filters = cx.new(|cx| FilterList::new(model.clone(), cx));
        let controls = cx.new(|cx| Controls::new(model.clone(), window, cx));
        let curve = cx.new(|cx| Curve::new(model.clone(), false, cx));
        let events = [
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.subscribe_in(&model, window, |this, _, event, window, cx| match event {
                ModelEvent::AsksFor(name) => this.ask_for_preset(name.clone(), window, cx),
                ModelEvent::Failed(text) => window.push_notification(Notification::error(text.clone()), cx),
                ModelEvent::Replaced => {}
            }),
            cx.subscribe_in(&filters, window, |this, _, Selected(index), window, cx| {
                this.controls
                    .update(cx, |controls, cx| controls.show(*index, window, cx));
            }),
        ];
        let updates = model.read(cx).updates.clone();
        let [observed, subscribed, chosen] = events;
        let events = [
            observed,
            subscribed,
            chosen,
            cx.observe(&updates, |_, _, cx| cx.notify()),
            cx.subscribe_in(&updates, window, |_, _, event, window, cx| {
                if let UpdateEvent::Says(text) = event {
                    window.push_notification(Notification::info(*text), cx);
                }
            }),
        ];
        let first = filters.read(cx).selected(cx);
        controls.update(cx, |controls, cx| controls.show(first, window, cx));
        if let Some(name) = model.read(cx).asked.clone() {
            // The question came from the panel, before this window. Its dialogs exist after the first frame.
            cx.on_next_frame(window, move |this, window, cx| {
                this.ask_for_preset(name.clone(), window, cx)
            });
        }
        Self {
            model,
            filters,
            controls,
            curve,
            _events: events,
        }
    }

    pub fn filter_list(&self) -> &Entity<FilterList> {
        &self.filters
    }

    fn ask_for_preset(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let current = preset_name(self.model.read(cx).preset());
        dialogs::ask(
            tr("Perdre les changements ?", "Lose the changes?"),
            format!(
                "{} « {current} » {}",
                tr("Les réglages de", "The settings of"),
                tr(
                    "ont changé et ne sont pas enregistrés.",
                    "have changed and are not saved."
                ),
            ),
            tr("Continuer sans enregistrer", "Go on without saving"),
            move |cx| model.update(cx, |model, cx| model.use_preset(&name, cx)),
            window,
            cx,
        );
    }

    /// Under the name it has, or as a new one: the presets of the program stay as they are.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.read(cx).is_built_in() {
            self.save_as(window, cx);
        } else {
            self.model.update(cx, |model, cx| model.save_preset(cx));
        }
    }

    fn save_as(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let first = self.model.read(cx).free_name();
        dialogs::ask_name(
            tr("Nom du preset", "Name of the preset"),
            tr("Enregistrer", "Save"),
            first,
            move |name, cx| model.update(cx, |model, cx| model.save_preset_as(name, cx)),
            window,
            cx,
        );
    }

    fn rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let first = self.model.read(cx).preset().to_owned();
        dialogs::ask_name(
            tr("Nouveau nom", "New name"),
            tr("Renommer", "Rename"),
            first,
            move |name, cx| model.update(cx, |model, cx| model.rename_preset(name, cx)),
            window,
            cx,
        );
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let name = self.model.read(cx).preset().to_owned();
        dialogs::ask(
            tr("Supprimer ce preset ?", "Delete this preset?"),
            format!("« {name} »"),
            tr("Supprimer", "Delete"),
            move |cx| model.update(cx, |model, cx| model.delete_preset(cx)),
            window,
            cx,
        );
    }

    fn import(&mut self, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = paths.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            _ = this.update(cx, |this, cx| {
                this.model.update(cx, |model, cx| model.import_preset(path, cx))
            });
        })
        .detach();
    }

    fn export(&mut self, cx: &mut Context<Self>) {
        let name = format!("{}.json", preset_name(self.model.read(cx).preset()));
        let folder = std::env::var_os("USERPROFILE")
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        let path = cx.prompt_for_new_path(&folder, Some(&name));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = path.await else { return };
            _ = this.update(cx, |this, cx| {
                this.model.update(cx, |model, cx| model.export_preset(path, cx))
            });
        })
        .detach();
    }

    fn devices(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let name = model.microphone().map_or_else(
            || tr("Choisir un micro", "Choose a microphone").to_owned(),
            |device| device.name.clone(),
        );
        let this = self.model.clone();
        let microphone = Button::new("microphone")
            .icon(IconName::Mic)
            .label(name)
            .dropdown_caret(true)
            .dropdown_menu(move |mut menu, _, cx| {
                let model = this.read(cx);
                let current = model.microphone().map(|device| device.id.clone());
                for device in &model.microphones {
                    let (this, id) = (this.clone(), device.id.clone());
                    let item = PopupMenuItem::new(device.name.clone())
                        .checked(current.as_ref() == Some(&device.id))
                        .on_click(move |_, _, cx| this.update(cx, |model, cx| model.set_microphone(id.clone(), cx)));
                    menu = menu.item(item);
                }
                menu
            });
        let output = model.output_name();
        div()
            .flex()
            .flex_1()
            .items_center()
            .gap(px(14.))
            .min_w_0()
            .child(labelled(tr("Votre micro", "Your microphone"), microphone))
            .children(output.map(|(name, maker)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .min_w_0()
                    .child(div().text_size(px(18.)).text_color(theme::accent()).child("→"))
                    .child(
                        div()
                            .min_w_0()
                            .px(px(14.))
                            .py(px(8.))
                            .rounded(px(8.))
                            .border_1()
                            .border_color(theme::accent())
                            .bg(theme::selected())
                            .child(div().text_size(px(12.)).truncate().child(tr(
                                "Micro à sélectionner dans Discord, Teams, OBS…",
                                "Microphone to select in Discord, Teams, OBS…",
                            )))
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap(px(8.))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(18.))
                                            .font_weight(FontWeight::BOLD)
                                            .truncate()
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(theme::faint())
                                            .truncate()
                                            .child(maker),
                                    ),
                            ),
                    )
            }))
    }

    fn preset_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let (has_changes, is_built_in) = (model.has_changes(), model.is_built_in());
        let current = model.preset().to_owned();
        let mine = model.presets.iter().map(|preset| preset.name.clone());
        let names: Vec<String> = crate::built_in_names().into_iter().chain(mine).collect();
        let presets = names.into_iter().enumerate().map(|(index, name)| {
            let is_current = name == current;
            let shown = preset_name(&name);
            Button::new(("preset", index))
                .icon(icons::preset(&name))
                .label(if is_current && has_changes {
                    format!("{shown} •")
                } else {
                    shown
                })
                .selected(is_current)
                .when(is_current, |button| {
                    button.bg(theme::selected()).border_color(theme::accent())
                })
                .tooltip(if is_current && has_changes {
                    tr("Changements non enregistrés", "Changes that are not saved")
                } else {
                    about(&name)
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.model
                        .update(cx, |model, cx| model.ask_for_preset(name.clone(), cx));
                }))
        });
        let presets = div()
            .id("presets")
            .flex()
            .flex_1()
            .flex_wrap()
            .gap(px(6.))
            .min_w_0()
            .max_h(px(76.))
            .overflow_y_scroll()
            .children(presets.collect::<Vec<_>>());
        let view = cx.entity();
        let more = Button::new("more")
            .ghost()
            .icon(IconName::Ellipsis)
            .accessibility_label(tr("Gérer les presets", "Manage the presets"))
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                type Action = fn(&mut MainView, &mut Window, &mut Context<MainView>);
                let item = |text: &'static str, is_enabled: bool, action: Action| {
                    let view = view.clone();
                    PopupMenuItem::new(text)
                        .disabled(!is_enabled)
                        .on_click(move |_, window, cx| view.update(cx, |view, cx| action(view, window, cx)))
                };
                menu.item(item(tr("Enregistrer sous…", "Save as…"), true, Self::save_as))
                    .item(item(tr("Dupliquer", "Duplicate"), true, |view, _, cx| {
                        view.model.update(cx, |model, cx| model.duplicate_preset(cx));
                    }))
                    .item(item(tr("Renommer…", "Rename…"), !is_built_in, Self::rename))
                    .item(item(tr("Supprimer…", "Delete…"), !is_built_in, Self::delete))
                    .separator()
                    .item(item(tr("Importer…", "Import…"), true, |view, _, cx| {
                        view.import(cx)
                    }))
                    .item(item(tr("Exporter…", "Export…"), true, |view, _, cx| {
                        view.export(cx)
                    }))
            });
        div().flex().items_start().gap(px(12.)).child(presets).child(
            div()
                .flex()
                .flex_none()
                .gap(px(6.))
                // Only when there is something to save.
                .when(has_changes, |this| {
                    this.child(
                        Button::new("save")
                            .primary()
                            .label(tr("Enregistrer", "Save"))
                            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
                    )
                })
                .child(more),
        )
    }

    /// The new version. Nothing restarts without a click.
    fn update_strip(&self, cx: &mut Context<Self>) -> Option<Div> {
        let updates = self.model.read(cx).updates.clone();
        let read = updates.read(cx);
        let state = read.strip()?.clone();
        let mut text = read.in_words()?;
        if let UpdateState::Downloading {
            percent: Some(percent), ..
        } = state
        {
            text = format!("{text} : {percent} %");
        }
        let action = |id: &'static str, label: &'static str, run: fn(&mut Updates, &mut Context<Updates>)| {
            let updates = updates.clone();
            Button::new(id)
                .label(label)
                .on_click(move |_, _, cx| updates.update(cx, run))
        };
        let later = || action("update-later", tr("Plus tard", "Later"), Updates::postpone).ghost();
        let buttons = match state {
            UpdateState::Ready(_) => vec![
                action("update-news", tr("Nouveautés", "What's new"), |updates, _| {
                    updates.open_page()
                })
                .ghost(),
                later(),
                action("update-go", tr("Redémarrer", "Restart"), |updates, cx| {
                    updates.go_on(cx)
                })
                .primary()
                .tooltip(tr(
                    "Le micro se coupe environ deux secondes",
                    "The microphone stops for about two seconds",
                )),
            ],
            UpdateState::Available(_) => vec![
                later(),
                action("update-go", tr("Télécharger", "Download"), |updates, cx| {
                    updates.go_on(cx)
                })
                .primary(),
            ],
            _ => vec![],
        };
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(6.))
                .border_1()
                .border_color(theme::card_border())
                .bg(theme::card())
                .child(div().flex_1().min_w_0().truncate().child(text))
                .children(buttons),
        )
    }

    /// What is missing before other programs hear the filtered microphone.
    fn notice(&self, cx: &mut Context<Self>) -> Option<Div> {
        let model = self.model.read(cx);
        let strip = |text: String, button: Button| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .p(px(12.))
                .rounded(px(6.))
                .bg(theme::selected())
                .child(div().flex_1().min_w_0().child(text))
                .child(button)
        };
        if model.condition() == Condition::NoCable {
            let text = tr(
                "Il manque le micro virtuel : VB-CABLE, un donationware de VB-Audio (www.vb-cable.com). Installez-le en \
                 administrateur, puis redémarrez Windows.",
                "The virtual microphone is missing: VB-CABLE, a donationware by VB-Audio (www.vb-cable.com). Install it \
                 as administrator, then restart Windows.",
            );
            let button = Button::new("cable")
                .primary()
                .label(tr("Ouvrir la page", "Open the page"))
                .on_click(|_, _, _| win::window::open_url(CABLE_PAGE));
            return Some(strip(text.to_owned(), button));
        }
        let name = model.wanted_name()?;
        let text = format!(
            "{} « {name} » {}",
            tr(
                "Dernière étape : nommer le micro virtuel",
                "Last step: name the virtual microphone"
            ),
            tr(
                "pour le retrouver dans Discord, Teams ou OBS. Windows demandera votre accord.",
                "to find it in Discord, Teams or OBS. Windows will ask you first."
            )
        );
        let button = Button::new("rename-cable")
            .primary()
            .label(tr("Renommer", "Rename"))
            .loading(model.is_renaming)
            .on_click(cx.listener(|this, _, _, cx| this.model.update(cx, |model, cx| model.rename_cable(cx))));
        Some(strip(text, button))
    }

    fn state(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let (colour, state) = in_words(model);
        let detail = match model.condition() {
            Condition::Waits(reason) => Some(reason),
            _ => None,
        };
        div()
            .id("state")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(32.))
            .child(div().size(px(9.)).rounded_full().bg(colour))
            .child(state)
            .when_some(detail, |this, detail| {
                this.tooltip(move |window, cx| component::tooltip::Tooltip::new(detail.clone()).build(window, cx))
            })
    }

    fn foot(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let headphones = model.headphones().map(|device| device.name.clone());
        let this = self.model.clone();
        let choose = Button::new("headphones")
            .ghost()
            .icon(IconName::ChevronDown)
            .accessibility_label(tr("Choisir le casque", "Choose the headphones"))
            .disabled(headphones.is_none())
            .dropdown_menu_with_anchor(Anchor::BottomRight, move |mut menu, _, cx| {
                let model = this.read(cx);
                let current = model.headphones().map(|device| device.id.clone());
                for device in &model.speakers {
                    let (this, id) = (this.clone(), device.id.clone());
                    let item = PopupMenuItem::new(device.name.clone())
                        .checked(current.as_ref() == Some(&device.id))
                        .on_click(move |_, _, cx| this.update(cx, |model, cx| model.set_headphones(id.clone(), cx)));
                    menu = menu.item(item);
                }
                menu
            });
        let (is_bypassed, is_listening) = (model.is_bypassed, model.is_listening);
        let words = |french, english| tr(french, english).to_owned();
        let microphone = mute_tile(model).flex_1().on_click(cx.listener(|this, _, _, cx| {
            this.model.update(cx, |model, cx| model.set_muted(!model.is_muted, cx));
        }));
        let filters = Tile {
            id: "bypass",
            icon: icons::sliders(),
            name: tr("Filtres", "Filters"),
            state: if is_bypassed {
                words("Coupés : votre voix brute", "Off: your voice as it is")
            } else {
                words("Actifs", "On")
            },
            colour: if is_bypassed { theme::warning() } else { theme::good() },
            is_on: !is_bypassed,
        };
        let filters = filters
            .button()
            .flex_1()
            .tooltip(tr(
                "Pour comparer avec et sans les filtres",
                "To compare with and without the filters",
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.update(cx, |model, cx| model.set_bypassed(!is_bypassed, cx));
            }));
        let listen = Tile {
            id: "listen",
            icon: icons::headphones(),
            name: tr("M'écouter", "Listen to myself"),
            state: match &headphones {
                None => words("Aucun casque", "No headphones"),
                Some(name) if is_listening => name.clone(),
                Some(_) => words("Arrêté", "Off"),
            },
            colour: if is_listening { theme::accent() } else { theme::faint() },
            is_on: is_listening,
        };
        let listen = listen
            .button()
            .flex_1()
            .disabled(headphones.is_none())
            .tooltip(format!(
                "{} {}",
                tr(
                    "Au casque, sinon le micro s'entend lui-même :",
                    "With headphones, else the microphone hears itself:"
                ),
                headphones.unwrap_or_default()
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model
                    .update(cx, |model, cx| model.set_listening(!is_listening, cx));
            }));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .child(microphone)
            .child(filters)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(4.))
                    .child(listen)
                    .child(choose),
            )
    }
}

/// Of both windows.
pub(crate) fn mute_tile(model: &Model) -> Button {
    let is_muted = model.is_muted;
    let is_missing = model.condition() == Condition::NoMicrophone;
    Tile {
        id: "mute",
        icon: icons::microphone(is_muted),
        name: tr("Micro", "Microphone"),
        state: if is_muted {
            tr("Coupé : on ne vous entend pas", "Muted: nobody hears you").to_owned()
        } else if is_missing {
            tr("Débranché", "Unplugged").to_owned()
        } else {
            tr("Ouvert", "Open").to_owned()
        },
        colour: if is_muted {
            theme::danger()
        } else if is_missing {
            theme::faint()
        } else {
            theme::good()
        },
        is_on: !is_muted,
    }
    .button()
}

/// A word above something.
fn labelled(name: &'static str, child: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .min_w_0()
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme::faint())
                .truncate()
                .child(name),
        )
        .child(child)
}

/// What a preset is for.
fn about(name: &str) -> &'static str {
    match name {
        "Comme OBS v2" => tr(
            "Comme OBS, sans couper une voix douce",
            "Like OBS, without cutting a soft voice",
        ),
        "Comme OBS" => tr("Les réglages habituels d'OBS", "The usual settings of OBS"),
        "Naturel" => tr("Votre voix, à peine corrigée", "Your voice, hardly changed"),
        "Appel" => tr(
            "Voix claire pour Teams ou Discord",
            "A clear voice for Teams or Discord",
        ),
        "Streaming" => tr(
            "Voix forte et présente, pour le direct",
            "A loud voice up front, for going live",
        ),
        "Podcast" => tr("Voix chaude et régulière", "A warm and even voice"),
        "Pièce bruyante" => tr(
            "Coupe le plus de bruit : ventilateur, clavier, voisins",
            "Cuts the most noise: fan, keyboard, neighbours",
        ),
        "Sans traitement" => tr("Le micro tel quel", "The microphone as it is"),
        _ => tr("Votre preset", "Your preset"),
    }
}

fn card() -> Div {
    div()
        .rounded(px(8.))
        .border_1()
        .border_color(theme::card_border())
        .bg(theme::card())
}

impl Render for MainView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .bg(theme::ground())
            .text_color(theme::text())
            .font_family(theme::FONT)
            .text_size(px(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .child(self.devices(cx))
                    .child(self.state(cx)),
            )
            .children(self.update_strip(cx))
            .children(self.notice(cx))
            .child(card().flex_none().p(px(12.)).child(self.curve.clone()))
            .child(self.preset_bar(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap(px(12.))
                    .child(card().w(px(258.)).flex_none().p(px(10.)).child(self.filters.clone()))
                    .child(
                        card()
                            .id("settings")
                            .flex_1()
                            .min_w_0()
                            .p(px(18.))
                            .overflow_y_scroll()
                            .child(self.controls.clone()),
                    ),
            )
            .child(self.foot(cx))
    }
}
