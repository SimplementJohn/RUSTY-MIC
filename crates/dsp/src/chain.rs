//! Filters one after the other. `new` allocates; `process` and `update` do not, because the thread of the sound calls them.

use crate::{
    Filter, Kind, Slot,
    dynamics::{Compressor, Expander, Limiter},
    equalizer::Equalizer,
    noise::Noise,
};

enum Stage {
    Noise(Box<Noise>),
    Equalizer(Equalizer),
    Compressor(Compressor),
    Expander(Expander),
    Limiter(Limiter),
}

impl Stage {
    fn new(kind: Kind) -> Self {
        match kind {
            Kind::Noise => Self::Noise(Box::new(Noise::new())),
            Kind::Equalizer => Self::Equalizer(Equalizer::new()),
            Kind::Compressor => Self::Compressor(Compressor::default()),
            Kind::Expander => Self::Expander(Expander::new()),
            Kind::Limiter => Self::Limiter(Limiter::default()),
        }
    }

    fn kind(&self) -> Kind {
        match self {
            Self::Noise(_) => Kind::Noise,
            Self::Equalizer(_) => Kind::Equalizer,
            Self::Compressor(_) => Kind::Compressor,
            Self::Expander(_) => Kind::Expander,
            Self::Limiter(_) => Kind::Limiter,
        }
    }

    fn set(&mut self, filter: Filter) {
        match (self, filter) {
            (Self::Equalizer(stage), Filter::Equalizer { low, mid, high }) => stage.set(low, mid, high),
            (
                Self::Compressor(stage),
                Filter::Compressor {
                    ratio,
                    threshold,
                    attack,
                    release,
                    gain,
                },
            ) => stage.set(ratio, threshold, attack, release, gain),
            (
                Self::Expander(stage),
                Filter::Expander {
                    ratio,
                    threshold,
                    attack,
                    release,
                    gain,
                    detection,
                },
            ) => stage.set(ratio, threshold, attack, release, gain, detection),
            (Self::Limiter(stage), Filter::Limiter { threshold, release }) => stage.set(threshold, release),
            _ => {}
        }
    }

    fn process(&mut self, samples: &mut [f32]) {
        match self {
            Self::Noise(stage) => stage.process(samples),
            Self::Equalizer(stage) => stage.process(samples),
            Self::Compressor(stage) => stage.process(samples),
            Self::Expander(stage) => stage.process(samples),
            Self::Limiter(stage) => stage.process(samples),
        }
    }
}

#[derive(Default)]
pub struct Chain {
    stages: Vec<(bool, Stage)>,
}

impl Chain {
    pub fn new(slots: &[Slot]) -> Self {
        let stages = slots
            .iter()
            .map(|slot| {
                let mut stage = Stage::new(slot.filter.kind());
                stage.set(slot.filter);
                (slot.on, stage)
            })
            .collect();
        Self { stages }
    }

    /// Takes the new settings and keeps what the filters remember, so that a moving slider is not heard as clicks. `false`
    /// when these are other filters: that takes a new chain.
    pub fn update(&mut self, slots: &[Slot]) -> bool {
        let is_same = self.stages.len() == slots.len()
            && self
                .stages
                .iter()
                .zip(slots)
                .all(|((_, stage), slot)| stage.kind() == slot.filter.kind());
        if is_same {
            for ((on, stage), slot) in self.stages.iter_mut().zip(slots) {
                *on = slot.on;
                stage.set(slot.filter);
            }
        }
        is_same
    }

    pub fn process(&mut self, samples: &mut [f32]) {
        // One of them would stay in the memory of every filter.
        for sample in samples.iter_mut().filter(|sample| !sample.is_finite()) {
            *sample = 0.;
        }
        for (_, stage) in self.stages.iter_mut().filter(|(on, _)| *on) {
            stage.process(samples);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Detection, RATE, built_in, decibels, gain};

    fn sine(frequency: f32, level: f32, seconds: f32) -> Vec<f32> {
        (0..(RATE as f32 * seconds) as usize)
            .map(|index| level * (index as f32 / RATE as f32 * frequency * std::f32::consts::TAU).sin())
            .collect()
    }

    /// Of the second half, when the filters have settled.
    fn peak(samples: &[f32]) -> f32 {
        let samples = &samples[samples.len() / 2..];
        decibels(samples.iter().fold(0., |most: f32, sample| most.max(sample.abs())))
    }

    fn rms(samples: &[f32]) -> f32 {
        let samples = &samples[samples.len() / 2..];
        decibels((samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt())
    }

    fn run(filter: Filter, mut samples: Vec<f32>) -> Vec<f32> {
        Chain::new(&[Slot::new(filter)]).process(&mut samples);
        samples
    }

    #[track_caller]
    fn assert_near(value: f32, expected: f32, tolerance: f32) {
        assert!((value - expected).abs() <= tolerance, "{value} is not near {expected}");
    }

    #[test]
    fn a_flat_equalizer_changes_nothing_but_the_time() {
        let input = sine(1000., 0.5, 0.2);
        let output = run(Kind::Equalizer.default_filter(), input.clone());
        for (before, after) in input.iter().zip(&output[3..]) {
            assert_near(*after, *before, 1e-4);
        }
    }

    #[test]
    fn each_band_of_the_equalizer_has_its_own_frequencies() {
        let change = |frequency, low, mid, high| {
            let input = sine(frequency, 0.1, 0.5);
            peak(&run(Filter::Equalizer { low, mid, high }, input.clone())) - peak(&input)
        };
        assert_near(change(60., 12., 0., 0.), 12., 1.);
        assert_near(change(60., 0., 0., 12.), 0., 1.);
        assert_near(change(14_000., 0., 0., 12.), 12., 1.5);
        assert_near(change(14_000., 12., 0., 0.), 0., 1.);
        assert!(change(2500., 0., 12., 0.) > 6.);
    }

    #[test]
    fn a_compressor_follows_its_ratio() {
        let filter = Filter::Compressor {
            ratio: 4.,
            threshold: -20.,
            attack: 1.,
            release: 500.,
            gain: 0.,
        };
        // 16 dB above the threshold become 4.
        assert_near(peak(&run(filter, sine(1000., gain(-4.), 1.))), -16., 0.7);
        assert_near(peak(&run(filter, sine(1000., gain(-30.), 1.))), -30., 0.1);
    }

    #[test]
    fn an_expander_lowers_only_what_is_below() {
        for detection in [Detection::Rms, Detection::Peak] {
            let filter = Filter::Expander {
                ratio: 3.,
                threshold: -39.6,
                attack: 1.,
                release: 100.,
                gain: 0.,
                detection,
            };
            assert_near(rms(&run(filter, sine(1000., gain(-20.), 1.))), -23., 0.5);
            assert!(rms(&run(filter, sine(1000., gain(-50.), 1.))) < -65.);
        }
    }

    #[test]
    fn nothing_passes_the_limiter() {
        let filter = Filter::Limiter {
            threshold: -6.,
            release: 60.,
        };
        let mut input = sine(300., 4., 0.3);
        input[5000] = 100.;
        let output = run(filter, input);
        assert!(output.iter().all(|sample| sample.abs() <= gain(-6.) * 1.0001));
        assert_near(peak(&run(filter, sine(300., 0.2, 0.3))), decibels(0.2), 0.01);
    }

    #[test]
    fn noise_goes_down() {
        // Always the same one, deep as that of a fan: RNNoise knows the noises of rooms, not an even hiss.
        let (mut state, mut deep) = (1u32, 0.);
        let noise: Vec<f32> = (0..RATE * 3)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                deep = 0.9 * deep + 0.1 * (state as f32 / u32::MAX as f32 - 0.5);
                deep * 0.05
            })
            .collect();
        assert!(rms(&run(Filter::Noise, noise.clone())) < rms(&noise) - 30.);
    }

    #[test]
    fn the_size_of_the_pieces_does_not_matter() {
        let slots = built_in()[0].filters.clone();
        let input = sine(220., 0.6, 0.3);
        let mut whole = input.clone();
        Chain::new(&slots).process(&mut whole);
        let mut pieces = input;
        let mut chain = Chain::new(&slots);
        for piece in pieces.chunks_mut(441) {
            chain.process(piece);
        }
        assert_eq!(whole, pieces);
    }

    #[test]
    fn a_number_that_is_none_does_not_stay() {
        let mut chain = Chain::new(&built_in()[0].filters);
        let mut broken = vec![f32::NAN, f32::INFINITY, 0.5];
        chain.process(&mut broken);
        let mut samples = sine(300., 0.5, 0.2);
        chain.process(&mut samples);
        assert!(samples.iter().all(|sample| sample.is_finite()));
    }

    #[test]
    fn new_settings_keep_the_chain_and_new_filters_do_not() {
        let mut slots = built_in()[0].filters.clone();
        let mut chain = Chain::new(&slots);
        slots[1].filter.set(0, 6.);
        slots[0].on = false;
        assert!(chain.update(&slots));
        slots.swap(0, 1);
        assert!(!chain.update(&slots));
        slots.pop();
        assert!(!chain.update(&slots));
    }

    #[test]
    fn a_chain_that_is_off_is_silent_about_it() {
        let input = sine(300., 0.5, 0.1);
        let mut output = input.clone();
        let mut slots = built_in()[0].filters.clone();
        slots.iter_mut().for_each(|slot| slot.on = false);
        Chain::new(&slots).process(&mut output);
        assert_eq!(input, output);
    }
}
