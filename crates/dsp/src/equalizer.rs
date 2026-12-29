//! Three bands, cut at 800 Hz and 5 kHz. The middle is what the two others leave, so that a flat setting changes nothing.

use crate::{RATE, gain};

const LOW_CUT: f32 = 800.;
const HIGH_CUT: f32 = 5000.;

/// Four one-pole low-passes in a row.
#[derive(Default)]
struct LowPass {
    factor: f32,
    poles: [f32; 4],
}

impl LowPass {
    fn new(frequency: f32) -> Self {
        Self {
            factor: 2. * (std::f32::consts::PI * frequency / RATE as f32).sin(),
            poles: [0.; 4],
        }
    }

    fn next(&mut self, sample: f32) -> f32 {
        let mut value = sample;
        for pole in &mut self.poles {
            *pole += self.factor * (value - *pole);
            // Numbers near zero are very slow to calculate with.
            if pole.abs() < 1e-20 {
                *pole = 0.;
            }
            value = *pole;
        }
        value
    }
}

pub struct Equalizer {
    low: LowPass,
    high: LowPass,
    /// The filters are late by about this much.
    past: [f32; 3],
    gains: [f32; 3],
}

impl Equalizer {
    pub fn new() -> Self {
        Self {
            low: LowPass::new(LOW_CUT),
            high: LowPass::new(HIGH_CUT),
            past: [0.; 3],
            gains: [1.; 3],
        }
    }

    pub fn set(&mut self, low: f32, mid: f32, high: f32) {
        self.gains = [gain(low), gain(mid), gain(high)];
    }

    pub fn process(&mut self, samples: &mut [f32]) {
        let [low_gain, mid_gain, high_gain] = self.gains;
        for sample in samples {
            let low = self.low.next(*sample);
            let below_high = self.high.next(*sample);
            let late = self.past[2];
            self.past = [*sample, self.past[0], self.past[1]];
            let high = late - below_high;
            let mid = late - high - low;
            *sample = low * low_gain + mid * mid_gain + high * high_gain;
        }
    }
}
