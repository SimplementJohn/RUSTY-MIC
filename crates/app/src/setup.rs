//! The program as its own installer: a copy named `...-setup.exe`, `--install` and `--uninstall`. With a window, or
//! without a word with `--quiet`.

use std::{
    io,
    path::Path,
    process::{Command, ExitCode},
    time::Duration,
};

use win::{
    i18n::tr,
    install::Installation,
    naming,
    single_instance::{self, Stop},
};

use crate::{
    PROGRAM, arguments, version,
    wizard::{self, Page},
};

/// The running program saves its settings and gives the devices back.
const PATIENCE: Duration = Duration::from_secs(10);
/// How VB-CABLE calls the end that other programs hear.
const CABLE_NAME: &str = "CABLE Output";

/// A browser may have put a number behind the name.
pub fn is_setup(program: &Path) -> bool {
    let name = program.file_stem().map(|name| name.to_string_lossy().to_lowercase());
    name.is_some_and(|name| name.starts_with("rusty-mic") && name.contains("-setup"))
}

pub fn install(is_quiet: bool) -> ExitCode {
    if !is_quiet {
        return wizard::run(Page::Welcome, false);
    }
    code(install_now().and_then(|was_running| {
        // Somebody may be speaking through it.
        if was_running {
            Command::new(Installation::for_user()?.program())
                .arg("--tray")
                .spawn()?;
        }
        Ok(())
    }))
}

pub fn uninstall(is_quiet: bool) -> ExitCode {
    if !is_quiet {
        return wizard::run(Page::Remove, false);
    }
    code(close_running().and_then(|_| Installation::for_user()?.uninstall()))
}

pub fn quit() -> ExitCode {
    code(close_running().map(drop))
}

fn code(result: io::Result<()>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error!("the setup failed: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Whether one was running. It holds its file and the microphone, so nothing is changed before its end.
pub(crate) fn close_running() -> io::Result<bool> {
    match single_instance::stop(PROGRAM, &[arguments::QUIT.to_owned()], PATIENCE) {
        Stop::Absent => Ok(false),
        Stop::Ended => Ok(true),
        Stop::StillRuns => Err(io::Error::other(tr(
            "Rusty Mic est ouvert et ne se ferme pas tout seul. Quittez-le avec son icône près de l'horloge (clic droit, \
             Quitter), puis recommencez. Rien n'a été changé.",
            "Rusty Mic is open and does not close by itself. Quit it with its icon near the clock (right click, Quit), \
             then try again. Nothing was changed.",
        ))),
    }
}

/// Whether an older one was running. Takes a while: not on the thread of the windows.
pub fn install_now() -> io::Result<bool> {
    let installation = Installation::for_user()?;
    let was_running = close_running()?;
    installation.install(&std::env::current_exe()?, version())?;
    Ok(was_running)
}

/// The name that the virtual microphone keeps, when it could not get its own back. Takes a while, and Windows may ask
/// the user: not on the thread of the windows.
pub fn uninstall_now() -> io::Result<Option<String>> {
    let installation = Installation::for_user()?;
    close_running()?;
    // First: it needs the program in its place.
    let kept = give_name_back();
    installation.uninstall()?;
    Ok(kept)
}

fn give_name_back() -> Option<String> {
    let cable = audio::cable()
        .inspect_err(|error| log::warn!("the cable is not found: {error}"))
        .ok()??;
    if !is_our_name(&cable.output.name) {
        return None;
    }
    match naming::run_as_administrator(&["--name-cable", &cable.output.id, CABLE_NAME]) {
        Ok(true) => None,
        Ok(false) => Some(cable.output.name),
        Err(error) => {
            log::error!("the cable keeps its name: {error}");
            Some(cable.output.name)
        }
    }
}

/// `shown`: with the maker in brackets. An older version could leave nothing before them.
fn is_our_name(shown: &str) -> bool {
    let shown = shown.trim();
    shown.is_empty() || shown.starts_with('(') || shown.starts_with("Rusty")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_says_that_it_installs() {
        for (name, wanted) in [
            ("rusty-mic-0.2.0-windows-x64-setup.exe", true),
            ("Rusty-Mic-0.2.0-windows-x64-Setup (1).exe", true),
            ("rusty-mic-0.2.0-windows-x64.exe", false),
            ("rusty-mic.exe", false),
            ("another-setup.exe", false),
        ] {
            // The folder says nothing.
            assert_eq!(is_setup(&Path::new(r"C:\my-setup").join(name)), wanted, "{name}");
        }
    }

    #[test]
    fn a_name_that_the_user_gave_stays() {
        assert!(is_our_name("Rusty - Studio One (VB-Audio Virtual Cable)"));
        assert!(is_our_name(" (VB-Audio Virtual Cable)"));
        assert!(is_our_name(""));
        assert!(!is_our_name("CABLE Output (VB-Audio Virtual Cable)"));
        assert!(!is_our_name("Podcast (VB-Audio Virtual Cable)"));
    }
}
