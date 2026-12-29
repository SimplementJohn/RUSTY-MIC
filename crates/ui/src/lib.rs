//! What the user sees: the window with the filters, the small panel near the clock, and what both of them show.

mod controls;
mod curve;
mod dialogs;
mod filters;
mod icons;
mod info;
mod model;
mod panel;
mod settings;
#[cfg(test)]
mod tests;
pub mod theme;
mod tile;
mod updates;
mod view;

pub(crate) use info::info;
pub use model::{Condition, Model, ModelEvent, built_in_names, preset_name};
pub use panel::{Panel, PanelEvent};
pub use settings::{Choice, Settings};
pub use updates::{State as UpdateState, UpdateEvent, Updates};
pub use view::MainView;
