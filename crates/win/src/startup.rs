//! Starting with Windows, only when the user asks for it.

use std::{io, path::Path};

use crate::registry;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

pub fn is_on(name: &str) -> bool {
    registry::string(RUN, name).is_some()
}

/// With the program that runs now, and this argument.
pub fn set(name: &str, argument: &str, on: bool) -> io::Result<()> {
    if !on {
        return registry::delete_value(RUN, name);
    }
    set_program(RUN, name, &std::env::current_exe()?, argument)
}

/// With another program than this one, in this list of what starts.
pub(crate) fn set_program(list: &str, name: &str, program: &Path, argument: &str) -> io::Result<()> {
    registry::set_string(list, name, &format!("\"{}\" {argument}", program.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_can_be_turned_on_and_off() {
        // Never the name of the real program.
        let name = format!("RustyMicTest-{}", std::process::id());
        assert!(!is_on(&name));
        set(&name, "--version", true).unwrap();
        let is_there = is_on(&name);
        set(&name, "--version", false).unwrap();
        assert!(is_there && !is_on(&name));
        set(&name, "--version", false).unwrap();
    }
}
