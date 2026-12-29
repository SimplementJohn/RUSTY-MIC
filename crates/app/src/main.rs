#![windows_subsystem = "windows"]

use std::process::ExitCode;

fn main() -> ExitCode {
    app::start(std::env::args().skip(1).collect())
}
