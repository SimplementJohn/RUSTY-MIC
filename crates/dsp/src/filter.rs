//! What a filter is set to. The interface draws every filter from `Kind::params`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Detection {
    #[default]
    Rms,
    Peak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Noise,
    Equalizer,
    Compressor,
    Expander,
    Limiter,
}

/// Times in milliseconds, levels in decibels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Filter {
    Noise,
    Equalizer {
        low: f32,
        mid: f32,
        high: f32,
    },
    Compressor {
        ratio: f32,
        threshold: f32,
        attack: f32,
        release: f32,
        gain: f32,
    },
    Expander {
        ratio: f32,
        threshold: f32,
        attack: f32,
        release: f32,
        gain: f32,
        #[serde(default)]
        detection: Detection,
    },
    Limiter {
        threshold: f32,
        release: f32,
    },
}

/// A filter in its place, on or off.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub on: bool,
    #[serde(flatten)]
    pub filter: Filter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Decibels,
    Milliseconds,
    Ratio,
}

/// A number the user can change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Param {
    /// French, then English.
    pub name: (&'static str, &'static str),
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub unit: Unit,
}

const fn param(french: &'static str, english: &'static str, min: f32, max: f32, step: f32, unit: Unit) -> Param {
    Param {
        name: (french, english),
        min,
        max,
        step,
        unit,
    }
}

const THRESHOLD: Param = param("Seuil", "Threshold", -60., 0., 0.1, Unit::Decibels);
const RELEASE: Param = param("Relâchement", "Release", 1., 1000., 1., Unit::Milliseconds);
const GAIN: Param = param("Gain de sortie", "Output gain", -32., 32., 0.1, Unit::Decibels);

impl Kind {
    pub const ALL: [Self; 5] = [
        Self::Noise,
        Self::Equalizer,
        Self::Compressor,
        Self::Expander,
        Self::Limiter,
    ];

    /// French, then English.
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Self::Noise => ("Réduction de bruit", "Noise suppression"),
            Self::Equalizer => ("Égaliseur 3 bandes", "3-band equalizer"),
            Self::Compressor => ("Compresseur", "Compressor"),
            Self::Expander => ("Expandeur", "Expander"),
            Self::Limiter => ("Limiteur", "Limiter"),
        }
    }

    pub fn params(self) -> &'static [Param] {
        const BAND: (f32, f32, f32, Unit) = (-20., 20., 0.1, Unit::Decibels);
        match self {
            Self::Noise => &[],
            Self::Equalizer => {
                const {
                    &[
                        param("Aigus", "High", BAND.0, BAND.1, BAND.2, BAND.3),
                        param("Médiums", "Mid", BAND.0, BAND.1, BAND.2, BAND.3),
                        param("Graves", "Low", BAND.0, BAND.1, BAND.2, BAND.3),
                    ]
                }
            }
            Self::Compressor => {
                const {
                    &[
                        param("Ratio", "Ratio", 1., 32., 0.1, Unit::Ratio),
                        THRESHOLD,
                        param("Attaque", "Attack", 1., 500., 1., Unit::Milliseconds),
                        RELEASE,
                        GAIN,
                    ]
                }
            }
            Self::Expander => {
                const {
                    &[
                        param("Ratio", "Ratio", 1., 20., 0.1, Unit::Ratio),
                        THRESHOLD,
                        param("Attaque", "Attack", 1., 100., 1., Unit::Milliseconds),
                        RELEASE,
                        GAIN,
                    ]
                }
            }
            Self::Limiter => const { &[THRESHOLD, RELEASE] },
        }
    }

    /// The filter as it is when it is added.
    pub fn default_filter(self) -> Filter {
        match self {
            Self::Noise => Filter::Noise,
            Self::Equalizer => Filter::Equalizer {
                low: 0.,
                mid: 0.,
                high: 0.,
            },
            Self::Compressor => Filter::Compressor {
                ratio: 10.,
                threshold: -18.,
                attack: 6.,
                release: 60.,
                gain: 0.,
            },
            Self::Expander => Filter::Expander {
                ratio: 3.,
                threshold: -39.6,
                attack: 1.,
                release: 100.,
                gain: 0.,
                detection: Detection::Rms,
            },
            Self::Limiter => Filter::Limiter {
                threshold: -6.,
                release: 60.,
            },
        }
    }
}

impl Filter {
    pub fn kind(&self) -> Kind {
        match self {
            Self::Noise => Kind::Noise,
            Self::Equalizer { .. } => Kind::Equalizer,
            Self::Compressor { .. } => Kind::Compressor,
            Self::Expander { .. } => Kind::Expander,
            Self::Limiter { .. } => Kind::Limiter,
        }
    }

    /// In the order of `Kind::params`.
    fn numbers(&mut self) -> Vec<&mut f32> {
        match self {
            Self::Noise => vec![],
            Self::Equalizer { low, mid, high } => vec![high, mid, low],
            Self::Compressor {
                ratio,
                threshold,
                attack,
                release,
                gain,
            }
            | Self::Expander {
                ratio,
                threshold,
                attack,
                release,
                gain,
                ..
            } => vec![ratio, threshold, attack, release, gain],
            Self::Limiter { threshold, release } => vec![threshold, release],
        }
    }

    pub fn get(mut self, index: usize) -> Option<f32> {
        self.numbers().get(index).map(|number| **number)
    }

    /// Kept between the ends of the setting. What is no number changes nothing.
    pub fn set(&mut self, index: usize, value: f32) {
        let Some(param) = self.kind().params().get(index) else {
            return;
        };
        if value.is_finite() {
            *self.numbers()[index] = value.clamp(param.min, param.max);
        }
    }

    /// The same filter with every number where the interface could have put it: a file may say anything.
    pub fn within_bounds(mut self) -> Self {
        for (index, param) in self.kind().params().iter().enumerate() {
            let number = self.get(index).unwrap_or(param.min);
            self.set(index, number);
        }
        self
    }
}

impl Slot {
    pub fn new(filter: Filter) -> Self {
        Self { on: true, filter }
    }
}
