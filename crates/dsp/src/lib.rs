//! The filters of a microphone, their settings, and the presets that keep them. Mono, 48 kHz.

mod chain;
mod dynamics;
mod equalizer;
mod filter;
mod noise;
mod preset;
mod store;

pub use chain::Chain;
pub use filter::{Detection, Filter, Kind, Param, Slot, Unit};
pub use preset::{Preset, built_in};
pub use store::{Problem, Store};

/// Samples in a second. RNNoise knows no other rate.
pub const RATE: usize = 48_000;
/// What RNNoise takes at once: 10 ms.
pub const FRAME: usize = 480;

pub fn gain(db: f32) -> f32 {
    10f32.powf(db / 20.)
}

/// -120 dB and below count as silence.
pub fn decibels(level: f32) -> f32 {
    20. * level.max(1e-6).log10()
}
