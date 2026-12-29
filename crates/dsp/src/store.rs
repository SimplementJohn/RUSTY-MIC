//! The presets of the user: one JSON file each, in one folder.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{Preset, built_in};

/// Far more than any preset has. A file from somebody else may be anything.
const MAX_BYTES: u64 = 256 * 1024;
const MAX_FILTERS: usize = 32;
const MAX_NAME: usize = 60;

#[derive(Debug, thiserror::Error)]
pub enum Problem {
    #[error("the name is empty or too long")]
    Name,
    #[error("a preset has this name already")]
    Taken,
    #[error("this file is no preset")]
    Content,
    #[error(transparent)]
    File(#[from] io::Error),
}

pub struct Store {
    folder: PathBuf,
}

impl Store {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// By name. A file that cannot be read is left out, and left alone.
    pub fn list(&self) -> Vec<Preset> {
        let mut presets: Vec<Preset> = self.files().into_iter().map(|(_, preset)| preset).collect();
        presets.sort_by_key(|preset| preset.name.to_lowercase());
        presets
    }

    fn files(&self) -> Vec<(PathBuf, Preset)> {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return vec![];
        };
        entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
            .filter_map(|path| read(&path).ok().map(|preset| (path, preset)))
            .collect()
    }

    fn find(&self, name: &str) -> Option<PathBuf> {
        let is_it = |preset: &Preset| same(&preset.name, name);
        self.files()
            .into_iter()
            .find_map(|(path, preset)| is_it(&preset).then_some(path))
    }

    /// Takes the place of the preset of the user with this name, if there is one.
    pub fn save(&self, preset: &Preset) -> Result<(), Problem> {
        let name = checked(&preset.name)?;
        let path = self.find(&name).unwrap_or_else(|| self.free_path(&name));
        let preset = Preset {
            name,
            filters: preset.filters.clone(),
        };
        write(&path, &preset)
    }

    /// A new preset. Never over another one.
    pub fn add(&self, preset: &Preset) -> Result<(), Problem> {
        if self.find(preset.name.trim()).is_some() {
            return Err(Problem::Taken);
        }
        self.save(preset)
    }

    pub fn rename(&self, from: &str, to: &str) -> Result<(), Problem> {
        let to = checked(to)?;
        let old = self.find(from).ok_or(io::Error::from(io::ErrorKind::NotFound))?;
        if self.find(&to).is_some_and(|other| other != old) {
            return Err(Problem::Taken);
        }
        let mut preset = read(&old)?;
        preset.name = to;
        // The name of the file is only for people who look in the folder.
        write(&old, &preset)
    }

    pub fn delete(&self, name: &str) -> Result<(), Problem> {
        if let Some(path) = self.find(name) {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    /// Adds the preset of a file, with another name if its own is taken. Gives the name it has now.
    pub fn import(&self, file: &Path) -> Result<String, Problem> {
        let mut preset = read(file)?;
        preset.name = self.free_name(&preset.name);
        self.add(&preset)?;
        Ok(preset.name)
    }

    pub fn export(preset: &Preset, file: &Path) -> Result<(), Problem> {
        write(file, preset)
    }

    /// `name`, or `name 2` and so on.
    pub fn free_name(&self, name: &str) -> String {
        let name = name.trim();
        let taken: Vec<String> = self.list().into_iter().map(|preset| preset.name).collect();
        let is_free = |name: &str| !taken.iter().any(|other| same(other, name)) && !is_built_in(name);
        if is_free(name) {
            return name.to_owned();
        }
        // Room for the number.
        let short: String = name.chars().take(MAX_NAME - 6).collect();
        (2..)
            .map(|number| format!("{} {number}", short.trim_end()))
            .find(|name| is_free(name))
            .unwrap_or_default()
    }

    fn free_path(&self, name: &str) -> PathBuf {
        // Letters and numbers only: no name of a device, no other folder.
        let stem: String = name
            .chars()
            .map(|letter| if letter.is_alphanumeric() { letter } else { '-' })
            .collect();
        (1..)
            .map(|number| self.folder.join(format!("{stem}-{number}.json")))
            .find(|path| !path.exists())
            .unwrap_or_default()
    }
}

fn same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

fn is_built_in(name: &str) -> bool {
    built_in().iter().any(|preset| same(&preset.name, name))
}

fn checked(name: &str) -> Result<String, Problem> {
    let name = name.trim();
    let is_good = !name.is_empty() && name.chars().count() <= MAX_NAME && !name.chars().any(char::is_control);
    if !is_good {
        return Err(Problem::Name);
    }
    if is_built_in(name) {
        return Err(Problem::Taken);
    }
    Ok(name.to_owned())
}

fn read(path: &Path) -> Result<Preset, Problem> {
    if fs::metadata(path)?.len() > MAX_BYTES {
        return Err(Problem::Content);
    }
    let mut preset: Preset = serde_json::from_slice(&fs::read(path)?).map_err(|_| Problem::Content)?;
    if preset.filters.len() > MAX_FILTERS || preset.name.trim().is_empty() {
        return Err(Problem::Content);
    }
    for slot in &mut preset.filters {
        slot.filter = slot.filter.within_bounds();
    }
    Ok(preset)
}

/// Complete or not at all.
fn write(path: &Path, preset: &Preset) -> Result<(), Problem> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let text = serde_json::to_vec_pretty(preset).map_err(io::Error::from)?;
    let beside = path.with_extension("new");
    let written = fs::write(&beside, text).and_then(|()| fs::rename(&beside, path));
    if written.is_err() {
        _ = fs::remove_file(&beside);
    }
    Ok(written?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (tempfile::TempDir, Store) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("presets"));
        (folder, store)
    }

    fn mine(name: &str) -> Preset {
        let mut preset = built_in()[0].clone();
        preset.name = name.to_owned();
        preset.filters[1].filter.set(0, 4.5);
        preset.filters[2].on = false;
        preset
    }

    #[test]
    fn a_preset_comes_back_as_it_was() {
        let (_folder, store) = store();
        assert_eq!(store.list(), []);
        for mut preset in built_in() {
            preset.name += " (moi)";
            store.save(&preset).unwrap();
            assert!(store.list().contains(&preset));
        }
        let mut changed = mine("Naturel (moi)");
        store.save(&changed).unwrap();
        assert_eq!(store.list().len(), built_in().len());
        assert!(store.list().contains(&changed));
        changed.name = "Naturel (MOI)".into();
        assert!(matches!(store.add(&changed), Err(Problem::Taken)));
    }

    #[test]
    fn names_that_are_no_file_names_work() {
        let (folder, store) = store();
        for name in ["CON", "..\\..\\voix", "a/b", "a?b", "été 🎤", "a-b"] {
            store.add(&mine(name)).unwrap();
        }
        assert_eq!(store.list().len(), 6);
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
        for name in ["", "  ", "a\nb", &"a".repeat(61)] {
            assert!(matches!(store.add(&mine(name)), Err(Problem::Name)));
        }
        assert!(matches!(store.save(&mine("comme obs")), Err(Problem::Taken)));
    }

    #[test]
    fn renaming_never_replaces_another_one() {
        let (_folder, store) = store();
        store.add(&mine("Un")).unwrap();
        store.add(&mine("Deux")).unwrap();
        assert!(matches!(store.rename("Un", "deux"), Err(Problem::Taken)));
        store.rename("Un", "UN").unwrap();
        store.rename("UN", "Trois").unwrap();
        store.delete("Deux").unwrap();
        assert_eq!(store.list(), [mine("Trois")]);
    }

    #[test]
    fn a_broken_file_is_left_alone() {
        let (_folder, store) = store();
        store.add(&mine("Bon")).unwrap();
        let broken = store.folder.join("Mauvais-1.json");
        fs::write(&broken, "{\"name\": \"Mauv").unwrap();
        assert_eq!(store.list(), [mine("Bon")]);
        store.add(&mine("Mauvais")).unwrap();
        assert_eq!(fs::read_to_string(&broken).unwrap(), "{\"name\": \"Mauv");
        assert!(matches!(store.import(&broken), Err(Problem::Content)));
    }

    #[test]
    fn an_imported_preset_gets_a_free_name_and_sane_numbers() {
        let (folder, store) = store();
        let file = folder.path().join("shared.json");
        Store::export(&mine("Voix"), &file).unwrap();
        assert_eq!(store.import(&file).unwrap(), "Voix");
        assert_eq!(store.import(&file).unwrap(), "Voix 2");
        let text = r#"{"name":"Fort","filters":[{"on":true,"kind":"limiter","threshold":900,"release":-4}]}"#;
        fs::write(&file, text).unwrap();
        store.import(&file).unwrap();
        let strong = store.list().into_iter().find(|preset| preset.name == "Fort").unwrap();
        assert_eq!(strong.filters[0].filter.get(0), Some(0.));
        assert_eq!(strong.filters[0].filter.get(1), Some(1.));
    }
}
