//! From the microphone through the filters to the virtual cable, with WASAPI.

mod devices;
mod engine;
mod feeder;
mod streams;

pub use devices::{Cable, Device, cable, microphones, speakers};
pub use engine::{Engine, Levels, Route, State};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the device is not there")]
    Missing,
    #[error("the device gave no sound for too long")]
    Silent,
    #[error("the device cannot be used: {0}")]
    Device(#[from] wasapi::WasapiError),
    #[error("a thread does not start: {0}")]
    Thread(#[from] std::io::Error),
}
