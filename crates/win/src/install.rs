//! Installing the program for the current user, without administrator rights: its place, the Start menu, and its entry in
//! the settings of Windows.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use windows::{
    Win32::{
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
            CoUninitialize, IPersistFile,
        },
        UI::Shell::{
            FOLDERID_Desktop, FOLDERID_Programs, FOLDERID_UserProgramFiles, IShellLinkW, KF_FLAG_CREATE,
            SHCNE_UPDATEITEM, SHCNF_PATHW, SHChangeNotify, SHGetKnownFolderPath, ShellLink,
        },
    },
    core::{GUID, HSTRING, Interface},
};

use crate::{
    registry::{delete_key, delete_value, set_number, set_string, string},
    startup,
};

/// Also of its folder.
const NAME: &str = "Rusty Mic";
const EXE: &str = "rusty-mic.exe";
const PUBLISHER: &str = "SimplementJohn";
/// In the list of installed programs, and of those that start with Windows.
const KEY: &str = "RustyMic";
/// Only the icon near the clock, when Windows starts it.
const STARTUP: &str = "--tray";

/// Where everything goes. The tests have their own.
pub struct Installation {
    folder: PathBuf,
    start_menu: PathBuf,
    desktop: PathBuf,
    /// Under HKEY_CURRENT_USER.
    software: String,
}

/// The file that an update of the running program replaces.
pub fn updatable() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

impl Installation {
    /// `%LOCALAPPDATA%\Programs\Rusty Mic`, and the Start menu of the user.
    pub fn for_user() -> io::Result<Self> {
        Ok(Self {
            folder: known_folder(&FOLDERID_UserProgramFiles)?.join(NAME),
            start_menu: known_folder(&FOLDERID_Programs)?,
            desktop: known_folder(&FOLDERID_Desktop)?,
            software: "Software".into(),
        })
    }

    /// The installed program, whether it is there or not.
    pub fn program(&self) -> PathBuf {
        self.folder.join(EXE)
    }

    /// The running program is the installed one.
    pub fn is_running(&self) -> bool {
        let same = |a: PathBuf, b: PathBuf| Some(fs::canonicalize(a).ok()? == fs::canonicalize(b).ok()?);
        std::env::current_exe().is_ok_and(|current| same(current, self.program()) == Some(true))
    }

    /// Also over an older one, even while it runs. May take a while. If the program starts with Windows already, the
    /// installed one does from now on.
    pub fn install(&self, program: &Path, version: &str) -> io::Result<()> {
        // Not a copy of the file: the mark of a download would come along, and Windows would warn again.
        let bytes = fs::read(program)?;
        fs::create_dir_all(&self.folder)?;
        let target = self.program();
        // Windows can rename a running program, not write to it.
        let old = target.with_extension("old.exe");
        let replaces = target.exists();
        if replaces {
            _ = fs::remove_file(&old);
            fs::rename(&target, &old)?;
        }
        if let Err(error) = fs::write(&target, bytes) {
            _ = fs::remove_file(&target);
            if replaces {
                _ = fs::rename(&old, &target);
            }
            return Err(error);
        }
        // Stays only while it runs: then the next start deletes it.
        _ = fs::remove_file(&old);
        self.register(version)?;
        shortcut(&self.shortcut(), &target)?;
        if self.starts_with_windows() {
            self.start_with_windows(true)?;
        }
        for changed in [target, self.shortcut(), self.desktop_shortcut()] {
            draw_again(&changed);
        }
        Ok(())
    }

    /// Only when the user wants it. [`Self::uninstall`] removes it.
    pub fn add_to_desktop(&self) -> io::Result<()> {
        shortcut(&self.desktop_shortcut(), &self.program())
    }

    /// This program or a copy of it, installed or not.
    pub fn starts_with_windows(&self) -> bool {
        string(&self.startup(), KEY).is_some()
    }

    /// The installed program. Only when the user wants it.
    pub fn start_with_windows(&self, on: bool) -> io::Result<()> {
        if on {
            startup::set_program(&self.startup(), KEY, &self.program(), STARTUP)
        } else {
            delete_value(&self.startup(), KEY)
        }
    }

    /// The updates change the version. Writes only when needed, and only the installed program may ask for it.
    pub fn refresh(&self, version: &str) -> io::Result<()> {
        if string(&self.entry(), "DisplayVersion").as_deref() == Some(version) {
            return Ok(());
        }
        self.register(version)?;
        for changed in [self.program(), self.shortcut(), self.desktop_shortcut()] {
            draw_again(&changed);
        }
        Ok(())
    }

    /// Removes what [`Self::install`] wrote, and the start with Windows. The settings and the presets of the user stay.
    pub fn uninstall(&self) -> io::Result<()> {
        self.start_with_windows(false)?;
        for shortcut in [self.shortcut(), self.desktop_shortcut()] {
            match fs::remove_file(shortcut) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        self.remove_program()?;
        // Last, so that a failure can be tried again from the settings of Windows.
        delete_key(&self.entry())
    }

    /// A running program cannot delete itself, but it can leave its folder: Windows empties the other one.
    fn remove_program(&self) -> io::Result<()> {
        let program = self.program();
        if program.exists() {
            let gone = std::env::temp_dir().join(format!("rusty-mic-removed-{}.exe", std::process::id()));
            fs::rename(&program, gone).or_else(|_| fs::remove_file(&program))?;
        }
        for other in ["old.exe", "new.exe"] {
            _ = fs::remove_file(program.with_extension(other));
        }
        // Not empty: something of the user's is in it.
        _ = fs::remove_dir(&self.folder);
        Ok(())
    }

    fn shortcut(&self) -> PathBuf {
        self.start_menu.join(format!("{NAME}.lnk"))
    }

    fn desktop_shortcut(&self) -> PathBuf {
        self.desktop.join(format!("{NAME}.lnk"))
    }

    fn entry(&self) -> String {
        format!(r"{}\Microsoft\Windows\CurrentVersion\Uninstall\{KEY}", self.software)
    }

    fn startup(&self) -> String {
        format!(r"{}\Microsoft\Windows\CurrentVersion\Run", self.software)
    }

    fn register(&self, version: &str) -> io::Result<()> {
        let program = self.program().display().to_string();
        let quoted = format!("\"{program}\"");
        let entry = self.entry();
        set_string(&entry, "DisplayName", NAME)?;
        set_string(&entry, "DisplayVersion", version)?;
        set_string(&entry, "DisplayIcon", &program)?;
        set_string(&entry, "Publisher", PUBLISHER)?;
        set_string(&entry, "InstallLocation", &self.folder.display().to_string())?;
        set_string(&entry, "UninstallString", &format!("{quoted} --uninstall"))?;
        set_string(&entry, "QuietUninstallString", &format!("{quoted} --uninstall --quiet"))?;
        let page = env!("CARGO_PKG_REPOSITORY");
        set_string(&entry, "URLInfoAbout", page)?;
        set_string(&entry, "HelpLink", &format!("{page}/issues"))?;
        set_string(&entry, "URLUpdateInfo", &format!("{page}/releases"))?;
        // In kilobytes.
        let size = fs::metadata(self.program())?.len().div_ceil(1024);
        set_number(&entry, "EstimatedSize", u32::try_from(size).unwrap_or(u32::MAX))?;
        for value in ["NoModify", "NoRepair"] {
            set_number(&entry, value, 1)?;
        }
        Ok(())
    }
}

fn known_folder(id: &GUID) -> io::Result<PathBuf> {
    // SAFETY: the returned string is null-terminated and ours to free once copied.
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_CREATE, None)?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        Ok(text.map_err(io::Error::other)?.into())
    }
}

/// On a thread of its own, for the COM apartment.
fn shortcut(place: &Path, program: &Path) -> io::Result<()> {
    let (place, program) = (HSTRING::from(place), HSTRING::from(program));
    let write = move || -> windows::core::Result<()> {
        // SAFETY: balanced below, after the last COM object is gone. Every string outlives its call.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let written = (|| {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                link.SetPath(&program)?;
                link.cast::<IPersistFile>()?.Save(&place, true)
            })();
            CoUninitialize();
            written
        }
    };
    let written = std::thread::spawn(write).join();
    Ok(written.map_err(|_| io::Error::other("the shortcut thread stopped"))??)
}

/// Explorer keeps the pictures of files: a new version may have another logo.
fn draw_again(path: &Path) {
    let path = HSTRING::from(path);
    // SAFETY: the path ends with a NUL and lives longer than the call.
    unsafe { SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(path.as_ptr().cast()), None) };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing outside of a folder and a key of its own.
    struct Test {
        installation: Installation,
        folder: PathBuf,
    }

    impl Test {
        fn new(name: &str) -> Self {
            let own = format!("RustyMic-test-{}-{name}", std::process::id());
            let folder = std::env::temp_dir().join(&own);
            let (start_menu, desktop) = (folder.join("menu"), folder.join("desktop"));
            fs::create_dir_all(&start_menu).unwrap();
            fs::create_dir_all(&desktop).unwrap();
            Self {
                installation: Installation {
                    folder: folder.join("programs").join(NAME),
                    start_menu,
                    desktop,
                    software: format!(r"Software\{own}"),
                },
                folder,
            }
        }

        fn downloaded(&self, content: &str) -> PathBuf {
            let source = self.folder.join("downloaded.exe");
            fs::write(&source, content).unwrap();
            source
        }

        fn entry(&self, name: &str) -> Option<String> {
            string(&self.installation.entry(), name)
        }

        fn started(&self) -> Option<String> {
            string(&self.installation.startup(), KEY)
        }
    }

    impl Drop for Test {
        fn drop(&mut self) {
            _ = delete_key(&self.installation.software);
            _ = fs::remove_dir_all(&self.folder);
        }
    }

    #[test]
    fn installs_twice_and_leaves_nothing_behind() {
        let test = Test::new("install");
        let installation = &test.installation;
        installation.install(&test.downloaded("first"), "1.0.0").unwrap();
        installation.install(&test.downloaded("second"), "1.1.0").unwrap();
        let program = installation.program();
        assert_eq!(fs::read_to_string(&program).unwrap(), "second");
        assert!(!program.with_extension("old.exe").exists());
        assert!(installation.shortcut().exists());
        assert!(!installation.is_running());
        assert!(!installation.desktop_shortcut().exists());
        installation.add_to_desktop().unwrap();
        assert!(installation.desktop_shortcut().exists());

        let program = program.display().to_string();
        assert_eq!(
            test.entry("UninstallString"),
            Some(format!("\"{program}\" --uninstall"))
        );
        assert_eq!(
            test.entry("QuietUninstallString"),
            Some(format!("\"{program}\" --uninstall --quiet"))
        );
        assert_eq!(test.entry("Publisher").as_deref(), Some("SimplementJohn"));
        assert!(
            test.entry("URLInfoAbout")
                .is_some_and(|page| page.starts_with("https://"))
        );
        assert_eq!(test.entry("DisplayVersion").as_deref(), Some("1.1.0"));
        installation.refresh("1.2.0").unwrap();
        assert_eq!(test.entry("DisplayVersion").as_deref(), Some("1.2.0"));

        installation.uninstall().unwrap();
        assert!(!installation.folder.exists() && !installation.shortcut().exists());
        assert!(!installation.desktop_shortcut().exists());
        assert_eq!(test.entry("DisplayVersion"), None);
        // From a second window of the settings.
        installation.uninstall().unwrap();
    }

    #[test]
    fn starting_with_windows_follows_the_installed_program() {
        let test = Test::new("startup");
        let installation = &test.installation;
        installation.install(&test.downloaded("program"), "1.0.0").unwrap();
        // Off until the user asks for it.
        assert_eq!(test.started(), None);
        set_string(&installation.startup(), KEY, r#""D:\copy\rusty-mic.exe" --tray"#).unwrap();
        installation.install(&test.downloaded("program"), "1.0.0").unwrap();
        let wanted = format!("\"{}\" --tray", installation.program().display());
        assert_eq!(test.started(), Some(wanted.clone()));
        installation.start_with_windows(false).unwrap();
        assert!(!installation.starts_with_windows());
        installation.start_with_windows(true).unwrap();
        assert_eq!(test.started(), Some(wanted));
        set_string(&installation.startup(), "Another", "stays").unwrap();
        installation.uninstall().unwrap();
        assert_eq!(test.started(), None);
        assert_eq!(string(&installation.startup(), "Another").as_deref(), Some("stays"));
    }

    #[test]
    fn a_file_of_the_user_stays() {
        let test = Test::new("others");
        test.installation.install(&test.downloaded("program"), "1.0.0").unwrap();
        let notes = test.installation.folder.join("notes.txt");
        fs::write(&notes, "of the user").unwrap();
        test.installation.uninstall().unwrap();
        assert_eq!(fs::read_to_string(notes).unwrap(), "of the user");
    }
}
