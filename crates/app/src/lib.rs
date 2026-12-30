//! RUSTY-MIC: starts the program, and connects the icon near the clock with the windows.

mod arguments;
mod desk;
mod mailbox;
mod setup;
mod wizard;

use std::{
    path::PathBuf,
    process::{Command, ExitCode},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};

use win::{
    i18n, naming,
    single_instance::{self, Start},
    window,
};

use arguments::{Arguments, Demo};
use desk::Order;
use mailbox::Mailbox;

pub const NAME: &str = "Rusty Mic";
/// Of the messages between two starts, and in the list of what starts with Windows.
const PROGRAM: &str = "RustyMic";

/// Of "1.2.3". Anything else counts as nothing.
fn is_older(version: &str, than: &str) -> bool {
    let numbers = |text: &str| {
        let main = text.split(['-', '+']).next().unwrap_or_default();
        let numbers: Vec<u32> = main.split('.').map(|part| part.parse().unwrap_or(0)).collect();
        numbers
    };
    numbers(version) < numbers(than)
}

pub fn version() -> &'static str {
    env!("RUSTY_MIC_VERSION")
}

fn logo() -> Arc<gpui_kit::Image> {
    static LOGO: LazyLock<Arc<gpui_kit::Image>> = LazyLock::new(|| {
        let bytes = include_bytes!("../assets/icon/rusty-mic-256.png");
        Arc::new(gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes.to_vec()))
    });
    LOGO.clone()
}

pub fn start(line: Vec<String>) -> ExitCode {
    let arguments = Arguments::read(&line);
    if let Some(french) = arguments.french {
        i18n::choose(french);
    }
    if arguments.version {
        println!("{NAME} {}", version());
        return ExitCode::SUCCESS;
    }
    if let Some((id, name)) = &arguments.name_cable {
        return name_cable(id, name);
    }
    if arguments.quit {
        return setup::quit();
    }
    match arguments.demo {
        Some(Demo::Setup) => return wizard::run(wizard::Page::Welcome, true),
        Some(Demo::Uninstall) => return wizard::run(wizard::Page::Remove, true),
        _ => {}
    }
    if arguments.uninstall {
        return setup::uninstall(arguments.has_no_window);
    }
    let is_setup = || std::env::current_exe().is_ok_and(|program| setup::is_setup(&program));
    if arguments.install || (arguments.demo.is_none() && is_setup()) {
        return setup::install(arguments.has_no_window);
    }
    let orders = Mailbox::default();
    let mut receiver = None;
    if arguments.demo.is_none() {
        let sender = orders.clone();
        // A second start shows the window of the first one, unless it is there to end it.
        let tell = move |line: Vec<String>| {
            let quits = line.iter().any(|word| word == arguments::QUIT);
            sender.send(if quits { Order::Quit } else { Order::OpenWindow });
        };
        // After an update, the old one may still run: it would open its own window, and nothing would look new.
        let running = single_instance::running_version(PROGRAM);
        if running.is_some_and(|running| is_older(&running, version()))
            && let Err(error) = setup::close_running()
        {
            window::tell(NAME, &error.to_string(), false);
            return ExitCode::FAILURE;
        }
        match single_instance::start(PROGRAM, version(), &line, tell) {
            Start::Sent => return ExitCode::SUCCESS,
            Start::Alone(alone) => receiver = alone,
        }
    }
    let Some(folder) = ui::Settings::folder() else {
        window::tell(
            NAME,
            i18n::tr("Le dossier APPDATA est introuvable.", "There is no APPDATA folder."),
            false,
        );
        return ExitCode::FAILURE;
    };
    desk::run(&arguments, folder, orders);
    // Before the next program starts: it would else find this one, and end.
    drop(receiver);
    if let Some((program, is_quiet)) = NEXT.lock().unwrap_or_else(PoisonError::into_inner).take()
        && let Err(error) = Command::new(program).args(is_quiet.then_some("--tray")).spawn()
    {
        log::error!("the new version does not start: {error}");
    }
    ExitCode::SUCCESS
}

/// Started after the end of this program, and whether without a window.
static NEXT: Mutex<Option<(PathBuf, bool)>> = Mutex::new(None);

fn go_on_with(program: PathBuf, is_quiet: bool) {
    *NEXT.lock().unwrap_or_else(PoisonError::into_inner) = Some((program, is_quiet));
}

/// As administrator. Only the cable: whoever starts this could else rename any device.
fn name_cable(id: &str, name: &str) -> ExitCode {
    let is_cable = matches!(audio::cable(), Ok(Some(cable)) if cable.output.id == id);
    let is_name = !name.trim().is_empty() && name.chars().count() <= 100 && !name.chars().any(char::is_control);
    // Read again: Windows also accepts what it then cannot show.
    let has_name = || matches!(audio::cable(), Ok(Some(cable)) if cable.output.name.starts_with(name));
    if is_cable && is_name && naming::rename(id, name).is_ok() && has_name() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::is_older;

    #[test]
    fn only_an_older_program_makes_place() {
        for (running, new, expected) in [
            ("", "0.3.1", true),
            ("0.3.1", "0.3.2", true),
            ("0.9.0", "0.10.0", true),
            ("0.3.1", "0.3.1", false),
            ("0.4.0", "0.3.1", false),
        ] {
            assert_eq!(is_older(running, new), expected, "{running} {new}");
        }
    }
}
