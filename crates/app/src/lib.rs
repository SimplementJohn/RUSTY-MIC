//! RUSTY-MIC: starts the program, and connects the icon near the clock with the windows.

mod arguments;
mod desk;
mod mailbox;

use std::process::ExitCode;

use win::{
    i18n, naming,
    single_instance::{self, Start},
    window,
};

use arguments::Arguments;
use desk::Order;
use mailbox::Mailbox;

pub const NAME: &str = "Rusty Mic";
/// Of the messages between two starts, and in the list of what starts with Windows.
const PROGRAM: &str = "RustyMic";

pub fn version() -> &'static str {
    env!("RUSTY_MIC_VERSION")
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
    let orders = Mailbox::default();
    let mut receiver = None;
    if arguments.demo.is_none() {
        let sender = orders.clone();
        // A second start shows the window of the first one.
        match single_instance::start(PROGRAM, &line, move |_| sender.send(Order::OpenWindow)) {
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
    drop(receiver);
    ExitCode::SUCCESS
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
