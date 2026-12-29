//! What the program remembers between two starts, as JSON beside the presets.

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use dsp::{Slot, built_in};
use serde::{Deserialize, Serialize};

/// Of one microphone: the preset it uses, and the filters as they are now. They may have changes that no preset has.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub preset: String,
    pub filters: Vec<Slot>,
}

impl Default for Choice {
    fn default() -> Self {
        let preset = built_in().swap_remove(0);
        Self {
            preset: preset.name,
            filters: preset.filters,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Ids of the devices.
    pub microphone: Option<String>,
    pub headphones: Option<String>,
    /// New versions are looked for only when the user asks.
    pub no_automatic_updates: bool,
    /// The small window does not stay in its corner.
    pub no_floating_panel: bool,
    /// By the id of the microphone.
    pub choices: BTreeMap<String, Choice>,
}

const FILE: &str = "settings.json";

impl Settings {
    /// The usual ones when there is no file yet. A file that cannot be read is set aside, never written over.
    pub fn load(folder: &Path) -> Self {
        let path = folder.join(FILE);
        let Ok(bytes) = fs::read(&path) else {
            return Self::default();
        };
        let mut settings: Self = match serde_json::from_slice(&bytes) {
            Ok(settings) => settings,
            Err(error) => {
                log::warn!("the settings cannot be read: {error}");
                _ = fs::rename(&path, folder.join("settings.unreadable.json"));
                return Self::default();
            }
        };
        for slot in settings.choices.values_mut().flat_map(|choice| &mut choice.filters) {
            slot.filter = slot.filter.within_bounds();
        }
        settings
    }

    /// Complete or not at all.
    pub fn save(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        let beside = folder.join("settings.new");
        fs::write(&beside, serde_json::to_vec_pretty(self)?)?;
        fs::rename(beside, folder.join(FILE))
    }

    /// `%APPDATA%\Rusty Mic`.
    pub fn folder() -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(|folder| PathBuf::from(folder).join("Rusty Mic"))
    }
}
