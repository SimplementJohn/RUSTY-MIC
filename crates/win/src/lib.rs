//! Every call to Windows that is not sound itself, behind safe functions.

mod address;
pub mod i18n;
pub mod install;
pub mod naming;
pub mod priority;
mod registry;
mod shell;
pub mod single_instance;
pub mod startup;
pub mod tray;
pub mod window;
