//! What is true for the whole program, whatever window is open: the devices, the filters, the presets and the sound.

use std::{path::PathBuf, time::Duration};

use audio::{Cable, Device, Engine, Levels, Route, State};
use dsp::{Filter, Preset, Problem, Slot, Store, built_in};
use gpui_kit::*;
use win::{i18n::tr, naming};

use crate::{Choice, Settings, Updates};

/// Between two looks at the devices and the state of the sound.
const LOOK: Duration = Duration::from_secs(2);
/// A slider moves many times before it stops.
const SAVE_AFTER: Duration = Duration::from_millis(600);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    /// The cable gets the sound.
    Works,
    Starting,
    NoMicrophone,
    NoCable,
    /// The microphone or the cable does not answer. It is tried again all the time.
    Waits(String),
    Demo,
}

pub enum ModelEvent {
    /// Other filters, or another preset: what shows single numbers has to read them again.
    Replaced,
    /// A preset was asked for while the filters have changes that would be lost.
    AsksFor(String),
    /// Something did not work, in words.
    Failed(String),
}

pub struct Model {
    /// `None`: nothing is read or written, and no device is used.
    folder: Option<PathBuf>,
    engine: Option<Engine>,
    settings: Settings,
    pub microphones: Vec<Device>,
    pub speakers: Vec<Device>,
    pub cable: Option<Cable>,
    /// Those of the user, by name.
    pub presets: Vec<Preset>,
    choice: Choice,
    pub is_muted: bool,
    pub is_bypassed: bool,
    pub is_listening: bool,
    pub is_renaming: bool,
    /// A preset that waits for the answer of the user, for a window that opens after the question.
    pub asked: Option<String>,
    pub updates: Entity<Updates>,
    has_looked: bool,
    state: State,
    saving: Option<Task<()>>,
    _look: Option<Task<()>>,
}

impl EventEmitter<ModelEvent> for Model {}

/// The names of the presets of the program, in the language of the user.
pub fn preset_name(name: &str) -> String {
    let english = match name {
        "Comme OBS" => "Like OBS",
        "Comme OBS v2" => "Like OBS v2",
        "Naturel" => "Natural",
        "Appel" => "Call",
        "Pièce bruyante" => "Noisy room",
        "Sans traitement" => "No processing",
        _ => return name.to_owned(),
    };
    tr(name, english).to_owned()
}

/// Of the presets of the program, as `preset_name` takes them.
pub fn built_in_names() -> Vec<String> {
    built_in().into_iter().map(|preset| preset.name).collect()
}

type Devices = (Vec<Device>, Vec<Device>, Option<Cable>);

fn look() -> Devices {
    let microphones = audio::microphones().unwrap_or_else(|error| {
        log::warn!("no list of microphones: {error}");
        vec![]
    });
    (
        microphones,
        audio::speakers().unwrap_or_default(),
        audio::cable().unwrap_or_default(),
    )
}

impl Model {
    /// `version`: of the running program. `None` for tests: updates are never looked for.
    pub fn new(folder: PathBuf, version: Option<&'static str>, cx: &mut Context<Self>) -> Self {
        let settings = Settings::load(&folder);
        let engine = Engine::start()
            .inspect_err(|error| log::error!("no sound: {error}"))
            .ok();
        let mut model = Self::with(settings, engine, version, cx);
        model.presets = Store::new(folder.join("presets")).list();
        model.folder = Some(folder);
        model._look = Some(cx.spawn(async move |this, cx| {
            loop {
                // Windows takes its time for the list.
                let devices = cx.background_executor().spawn(async { look() }).await;
                if this.update(cx, |this, cx| this.take_devices(devices, cx)).is_err() {
                    return;
                }
                cx.background_executor().timer(LOOK).await;
            }
        }));
        model
    }

    fn with(settings: Settings, engine: Option<Engine>, version: Option<&'static str>, cx: &mut Context<Self>) -> Self {
        let is_automatic = !settings.no_automatic_updates;
        Self {
            updates: cx.new(|_| Updates::new(version, is_automatic)),
            folder: None,
            engine,
            settings,
            microphones: vec![],
            speakers: vec![],
            cable: None,
            presets: vec![],
            choice: Choice::default(),
            is_muted: false,
            is_bypassed: false,
            is_listening: false,
            is_renaming: false,
            asked: None,
            has_looked: false,
            state: State::Off,
            saving: None,
            _look: None,
        }
    }

    /// Made-up devices and presets, for pictures and tests.
    pub fn demo(cx: &mut Context<Self>) -> Self {
        let device = |id: &str, name: &str, hardware: &str| Device {
            id: id.to_owned(),
            name: name.to_owned(),
            hardware: hardware.to_owned(),
        };
        let mut model = Self::with(Settings::default(), None, None, cx);
        model.microphones = vec![
            device("a", "Microphone (Studio One)", "Studio One"),
            device("b", "Microphone (Webcam)", "Webcam"),
        ];
        model.speakers = vec![device("c", "Casque (Studio One)", "Studio One")];
        model.cable = Some(Cable {
            input: device("d", "CABLE Input (VB-Audio Virtual Cable)", "VB-Audio Virtual Cable"),
            output: device(
                "e",
                "Rusty - Studio One (VB-Audio Virtual Cable)",
                "VB-Audio Virtual Cable",
            ),
        });
        model.presets = ["Ma voix", "Soirée jeux"]
            .map(|name| Preset {
                name: name.to_owned(),
                filters: Choice::default().filters,
            })
            .to_vec();
        model.settings.microphone = Some("a".into());
        model
    }

    fn take_devices(&mut self, (microphones, speakers, cable): Devices, cx: &mut Context<Self>) {
        let state = self.engine.as_ref().map(Engine::state).unwrap_or_default();
        let is_first = !std::mem::replace(&mut self.has_looked, true);
        let has_changed = is_first
            || self.microphones != microphones
            || self.speakers != speakers
            || self.cable != cable
            || self.state != state;
        if !has_changed {
            return;
        }
        (self.microphones, self.speakers, self.cable) = (microphones, speakers, cable);
        self.state = state;
        if self.settings.microphone.is_none()
            && let Some(first) = self.microphones.first()
        {
            self.settings.microphone = Some(first.id.clone());
        }
        if is_first {
            self.take_choice(cx);
        }
        self.route();
        cx.notify();
    }

    fn route(&self) {
        let Some(engine) = &self.engine else { return };
        // It stays chosen while it is unplugged: the engine waits for it.
        engine.set_route(Route {
            microphone: self.settings.microphone.clone(),
            cable: self.cable.as_ref().map(|cable| cable.input.id.clone()),
            headphones: self
                .headphones()
                .filter(|_| self.is_listening)
                .map(|device| device.id.clone()),
        });
    }

    pub fn condition(&self) -> Condition {
        if self.folder.is_none() {
            return Condition::Demo;
        }
        if !self.has_looked {
            return Condition::Starting;
        }
        if self.microphone().is_none() {
            return Condition::NoMicrophone;
        }
        if self.cable.is_none() {
            return Condition::NoCable;
        }
        match &self.state {
            State::Running => Condition::Works,
            State::Off => Condition::Starting,
            State::Waiting(reason) => Condition::Waits(reason.clone()),
        }
    }

    pub fn levels(&self) -> Levels {
        match &self.engine {
            Some(engine) => engine.take_levels(),
            None => Levels::default(),
        }
    }

    pub fn microphone(&self) -> Option<&Device> {
        let id = self.settings.microphone.as_ref()?;
        self.microphones.iter().find(|device| device.id == *id)
    }

    pub fn set_microphone(&mut self, id: String, cx: &mut Context<Self>) {
        self.keep_choice();
        self.settings.microphone = Some(id);
        self.take_choice(cx);
        self.route();
        self.save(cx);
    }

    /// Where the user listens: the chosen device, or the first one.
    pub fn headphones(&self) -> Option<&Device> {
        let chosen = self.settings.headphones.as_ref();
        chosen
            .and_then(|id| self.speakers.iter().find(|device| device.id == *id))
            .or(self.speakers.first())
    }

    pub fn set_headphones(&mut self, id: String, cx: &mut Context<Self>) {
        self.settings.headphones = Some(id);
        self.route();
        self.save(cx);
    }

    pub fn set_listening(&mut self, on: bool, cx: &mut Context<Self>) {
        self.is_listening = on;
        self.route();
        cx.notify();
    }

    pub fn set_muted(&mut self, on: bool, cx: &mut Context<Self>) {
        self.is_muted = on;
        if let Some(engine) = &self.engine {
            engine.set_muted(on);
        }
        cx.notify();
    }

    pub fn set_bypassed(&mut self, on: bool, cx: &mut Context<Self>) {
        self.is_bypassed = on;
        if let Some(engine) = &self.engine {
            engine.set_bypassed(on);
        }
        cx.notify();
    }

    // The filters.

    pub fn filters(&self) -> &[Slot] {
        &self.choice.filters
    }

    /// Changes one filter in its place.
    pub fn set_filter(&mut self, index: usize, filter: Filter, cx: &mut Context<Self>) {
        if let Some(slot) = self.choice.filters.get_mut(index)
            && slot.filter != filter
        {
            slot.filter = filter;
            self.filters_changed(cx);
        }
    }

    /// Adds, removes, moves or turns filters on and off.
    pub fn edit_filters(&mut self, edit: impl FnOnce(&mut Vec<Slot>), cx: &mut Context<Self>) {
        edit(&mut self.choice.filters);
        self.filters_changed(cx);
        cx.emit(ModelEvent::Replaced);
    }

    fn filters_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(engine) = &self.engine {
            engine.set_filters(&self.choice.filters);
        }
        self.save(cx);
    }

    /// The filters of the chosen microphone.
    fn take_choice(&mut self, cx: &mut Context<Self>) {
        let kept = self.settings.microphone.as_ref();
        self.choice = kept
            .and_then(|id| self.settings.choices.get(id))
            .cloned()
            .unwrap_or_default();
        self.filters_changed(cx);
        cx.emit(ModelEvent::Replaced);
    }

    fn keep_choice(&mut self) {
        // Before the first look, this is not yet the choice of the user.
        if self.has_looked
            && let Some(id) = self.settings.microphone.clone()
        {
            self.settings.choices.insert(id, self.choice.clone());
        }
    }

    // The presets.

    pub fn preset(&self) -> &str {
        &self.choice.preset
    }

    fn find(&self, name: &str) -> Option<Preset> {
        built_in()
            .into_iter()
            .chain(self.presets.iter().cloned())
            .find(|preset| preset.name == name)
    }

    pub fn is_built_in(&self) -> bool {
        built_in().iter().any(|preset| preset.name == self.choice.preset)
    }

    /// The filters are not those of the preset any more. True too when somebody deleted the file of the preset.
    pub fn has_changes(&self) -> bool {
        self.find(&self.choice.preset)
            .is_none_or(|preset| preset.filters != self.choice.filters)
    }

    /// Asks first when changes would be lost.
    pub fn ask_for_preset(&mut self, name: String, cx: &mut Context<Self>) {
        if self.has_changes() && !(name == self.choice.preset && self.find(&name).is_none()) {
            self.asked = Some(name.clone());
            cx.emit(ModelEvent::AsksFor(name));
        } else {
            self.use_preset(&name, cx);
        }
    }

    pub fn use_preset(&mut self, name: &str, cx: &mut Context<Self>) {
        self.asked = None;
        let Some(preset) = self.find(name) else { return };
        self.choice = Choice {
            preset: preset.name,
            filters: preset.filters,
        };
        self.filters_changed(cx);
        cx.emit(ModelEvent::Replaced);
    }

    fn store(&self) -> Option<Store> {
        self.folder.as_ref().map(|folder| Store::new(folder.join("presets")))
    }

    /// Runs with the presets on the disk, and reads them again.
    fn change_presets<T>(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&Store) -> Result<T, Problem>,
    ) -> Option<T> {
        let store = self.store()?;
        let result = change(&store);
        self.presets = store.list();
        cx.notify();
        result
            .inspect_err(|problem| cx.emit(ModelEvent::Failed(in_words(problem))))
            .ok()
    }

    fn current(&self, name: String) -> Preset {
        Preset {
            name,
            filters: self.choice.filters.clone(),
        }
    }

    /// The changes go into the preset. Not for those of the program: they need another name.
    pub fn save_preset(&mut self, cx: &mut Context<Self>) {
        let preset = self.current(self.choice.preset.clone());
        self.change_presets(cx, |store| store.save(&preset));
    }

    pub fn save_preset_as(&mut self, name: String, cx: &mut Context<Self>) {
        let preset = self.current(name.trim().to_owned());
        if self.change_presets(cx, |store| store.add(&preset)).is_some() {
            self.choice.preset = preset.name;
            self.save(cx);
        }
    }

    pub fn duplicate_preset(&mut self, cx: &mut Context<Self>) {
        let name = self.free_name();
        self.save_preset_as(name, cx);
    }

    /// For a copy of the preset.
    pub fn free_name(&self) -> String {
        let name = preset_name(&self.choice.preset);
        self.store()
            .map_or_else(|| format!("{name} 2"), |store| store.free_name(&name))
    }

    pub fn rename_preset(&mut self, name: String, cx: &mut Context<Self>) {
        let (old, name) = (self.choice.preset.clone(), name.trim().to_owned());
        if self.change_presets(cx, |store| store.rename(&old, &name)).is_some() {
            for choice in self.settings.choices.values_mut().filter(|choice| choice.preset == old) {
                choice.preset.clone_from(&name);
            }
            self.choice.preset = name;
            self.save(cx);
        }
    }

    pub fn delete_preset(&mut self, cx: &mut Context<Self>) {
        let name = self.choice.preset.clone();
        if self.change_presets(cx, |store| store.delete(&name)).is_some() {
            let first = built_in().swap_remove(0).name;
            self.use_preset(&first, cx);
        }
    }

    pub fn import_preset(&mut self, file: PathBuf, cx: &mut Context<Self>) {
        if let Some(name) = self.change_presets(cx, |store| store.import(&file)) {
            self.ask_for_preset(name, cx);
        }
    }

    pub fn export_preset(&mut self, file: PathBuf, cx: &mut Context<Self>) {
        let preset = self.current(preset_name(&self.choice.preset));
        self.change_presets(cx, |_| Store::export(&preset, &file));
    }

    // The name of the cable.

    /// What to select in other programs, as Windows shows it: the name, and the maker in brackets.
    pub fn output_name(&self) -> Option<(String, String)> {
        let shown = &self.cable.as_ref()?.output.name;
        let (name, maker) = shown.rsplit_once(" (").unwrap_or((shown, ""));
        if name.is_empty() {
            return None;
        }
        let maker = if maker.is_empty() {
            String::new()
        } else {
            format!("({maker}")
        };
        Some((name.to_owned(), maker))
    }

    /// "Rusty - Studio One", unless the cable has this name already.
    pub fn wanted_name(&self) -> Option<String> {
        let wanted = format!("Rusty - {}", self.microphone()?.hardware);
        let has_it = self.cable.as_ref()?.output.name.starts_with(&format!("{wanted} ("));
        (!has_it).then_some(wanted)
    }

    /// Windows asks the user for the rights of an administrator.
    pub fn rename_cable(&mut self, cx: &mut Context<Self>) {
        let (Some(name), Some(cable)) = (self.wanted_name(), self.cable.clone()) else {
            return;
        };
        if self.is_renaming || self.folder.is_none() {
            return;
        }
        self.is_renaming = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let renamed = cx
                .background_executor()
                .spawn(async move { naming::run_as_administrator(&["--name-cable", &cable.output.id, &name]) })
                .await;
            let devices = cx.background_executor().spawn(async { look() }).await;
            _ = this.update(cx, |this, cx| {
                this.is_renaming = false;
                this.take_devices(devices, cx);
                if let Err(error) = renamed {
                    log::error!("the cable keeps its name: {error}");
                    let text = tr(
                        "Windows n'a pas renommé le micro virtuel.",
                        "Windows did not rename the virtual microphone.",
                    );
                    cx.emit(ModelEvent::Failed(text.to_owned()));
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The small window stays in its corner when the large one is closed.
    pub fn is_floating(&self) -> bool {
        !self.settings.no_floating_panel
    }

    pub fn set_floating(&mut self, on: bool, cx: &mut Context<Self>) {
        self.settings.no_floating_panel = !on;
        self.save(cx);
    }

    pub fn set_automatic_updates(&mut self, on: bool, cx: &mut Context<Self>) {
        self.settings.no_automatic_updates = !on;
        self.updates.update(cx, |updates, cx| {
            updates.is_automatic = on;
            if on {
                updates.check(false, cx);
            }
        });
        self.save(cx);
    }

    // The settings on the disk.

    fn save(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.folder.is_none() || !self.has_looked {
            return;
        }
        self.saving = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_AFTER).await;
            _ = this.update(cx, |this, _| this.save_now());
        }));
    }

    /// Also at the end of the program.
    pub fn save_now(&mut self) {
        self.keep_choice();
        if self.saving.take().is_some()
            && let Some(folder) = &self.folder
            && let Err(error) = self.settings.save(folder)
        {
            log::error!("the settings are not saved: {error}");
        }
    }
}

fn in_words(problem: &Problem) -> String {
    match problem {
        Problem::Name => tr(
            "Ce nom est vide ou trop long (60 caractères au plus).",
            "This name is empty or too long (60 characters at most).",
        )
        .to_owned(),
        Problem::Taken => tr("Un preset a déjà ce nom.", "A preset has this name already.").to_owned(),
        Problem::Content => tr("Ce fichier n'est pas un preset.", "This file is no preset.").to_owned(),
        Problem::File(error) => format!("{} {error}", tr("Fichier inaccessible :", "The file cannot be used:")),
    }
}
