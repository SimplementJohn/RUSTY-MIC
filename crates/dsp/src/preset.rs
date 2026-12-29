//! A chain with a name.

use serde::{Deserialize, Serialize};

use crate::{Detection, Filter, Slot};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub filters: Vec<Slot>,
}

fn equalizer(low: f32, mid: f32, high: f32) -> Filter {
    Filter::Equalizer { low, mid, high }
}

fn compressor(ratio: f32, threshold: f32, attack: f32, release: f32, gain: f32) -> Filter {
    Filter::Compressor {
        ratio,
        threshold,
        attack,
        release,
        gain,
    }
}

fn expander(ratio: f32, threshold: f32, release: f32) -> Filter {
    Filter::Expander {
        ratio,
        threshold,
        attack: 1.,
        release,
        gain: 0.,
        detection: Detection::Rms,
    }
}

fn limiter(threshold: f32) -> Filter {
    Filter::Limiter {
        threshold,
        release: 60.,
    }
}

/// The presets of the program, the first one for a new microphone. Their names are French here: the interface translates
/// them, and `Store` keeps the names of the user apart.
pub fn built_in() -> Vec<Preset> {
    let preset = |name: &str, filters: &[Filter]| Preset {
        name: name.to_owned(),
        filters: filters.iter().copied().map(Slot::new).collect(),
    };
    vec![
        preset(
            "Comme OBS",
            &[
                Filter::Noise,
                equalizer(0., 0., 0.),
                compressor(10., -18., 6., 60., 0.),
                expander(3., -39.6, 100.),
                limiter(-6.),
            ],
        ),
        // For a soft voice: the expander starts lower, does less and lets go later.
        preset(
            "Comme OBS v2",
            &[
                Filter::Noise,
                equalizer(0., 0., 0.),
                compressor(10., -18., 6., 60., 0.),
                expander(2., -50., 250.),
                limiter(-6.),
            ],
        ),
        preset(
            "Naturel",
            &[Filter::Noise, compressor(2., -20., 10., 120., 2.), limiter(-3.)],
        ),
        preset(
            "Appel",
            &[
                Filter::Noise,
                equalizer(-4., 1., 2.),
                expander(2., -45., 150.),
                compressor(4., -22., 5., 100., 5.),
                limiter(-3.),
            ],
        ),
        preset(
            "Streaming",
            &[
                Filter::Noise,
                expander(3., -42., 120.),
                equalizer(2., -1., 3.),
                compressor(4., -20., 5., 80., 6.),
                limiter(-3.),
            ],
        ),
        preset(
            "Podcast",
            &[
                Filter::Noise,
                expander(2., -48., 200.),
                equalizer(3., -2., 2.),
                compressor(3., -22., 10., 150., 6.),
                limiter(-2.),
            ],
        ),
        preset(
            "Pièce bruyante",
            &[
                Filter::Noise,
                expander(6., -36., 100.),
                equalizer(-5., 1., 1.),
                compressor(4., -20., 5., 80., 4.),
                limiter(-3.),
            ],
        ),
        preset("Sans traitement", &[]),
    ]
}
