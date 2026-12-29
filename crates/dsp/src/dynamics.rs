//! Filters that follow how loud the sound is.

use crate::{Detection, RATE, decibels, gain};

/// Of a follower that covers most of the way in this time.
fn smoothing(milliseconds: f32) -> f32 {
    (-1000. / (milliseconds.max(0.01) * RATE as f32)).exp()
}

/// Makes what is above the threshold less loud.
#[derive(Default)]
pub struct Compressor {
    slope: f32,
    threshold: f32,
    attack: f32,
    release: f32,
    gain: f32,
    envelope: f32,
}

impl Compressor {
    pub fn set(&mut self, ratio: f32, threshold: f32, attack: f32, release: f32, output: f32) {
        self.slope = 1. - 1. / ratio.max(1.);
        self.threshold = threshold;
        self.attack = smoothing(attack);
        self.release = smoothing(release);
        self.gain = gain(output);
    }

    pub fn process(&mut self, samples: &mut [f32]) {
        for sample in samples {
            let level = sample.abs();
            let speed = if level > self.envelope {
                self.attack
            } else {
                self.release
            };
            self.envelope = level + speed * (self.envelope - level);
            let over = decibels(self.envelope) - self.threshold;
            *sample *= gain(-self.slope * over.max(0.)) * self.gain;
        }
    }
}

/// Makes what is below the threshold even less loud: breath, a fan, the keyboard.
pub struct Expander {
    slope: f32,
    threshold: f32,
    attack: f32,
    release: f32,
    gain: f32,
    detection: Detection,
    /// Of the squares.
    mean: f32,
    /// What is taken away now, in decibels, 0 or less.
    reduction: f32,
}

/// Of the mean of the squares.
const RMS_TIME: f32 = 10.;
/// Nothing is audible below, and coming back from there stays quick.
const MOST: f32 = -60.;

impl Expander {
    pub fn new() -> Self {
        Self {
            slope: 0.,
            threshold: 0.,
            attack: 0.,
            release: 0.,
            gain: 1.,
            detection: Detection::Rms,
            mean: 0.,
            reduction: 0.,
        }
    }

    pub fn set(&mut self, ratio: f32, threshold: f32, attack: f32, release: f32, output: f32, detection: Detection) {
        self.slope = ratio.max(1.) - 1.;
        self.threshold = threshold;
        self.attack = smoothing(attack);
        self.release = smoothing(release);
        self.gain = gain(output);
        self.detection = detection;
    }

    pub fn process(&mut self, samples: &mut [f32]) {
        let mean_speed = smoothing(RMS_TIME);
        for sample in samples {
            let square = *sample * *sample;
            self.mean = square + mean_speed * (self.mean - square);
            let level = match self.detection {
                Detection::Rms => self.mean.sqrt(),
                Detection::Peak => sample.abs(),
            };
            let wanted = (self.slope * (decibels(level) - self.threshold)).clamp(MOST, 0.);
            let speed = if wanted > self.reduction {
                self.attack
            } else {
                self.release
            };
            self.reduction = wanted + speed * (self.reduction - wanted);
            *sample *= gain(self.reduction) * self.gain;
        }
    }
}

/// Nothing leaves louder than the threshold, not even one sample.
#[derive(Default)]
pub struct Limiter {
    threshold: f32,
    release: f32,
    envelope: f32,
}

impl Limiter {
    pub fn set(&mut self, threshold: f32, release: f32) {
        self.threshold = gain(threshold);
        self.release = smoothing(release);
    }

    pub fn process(&mut self, samples: &mut [f32]) {
        for sample in samples {
            // No attack: the envelope is never below the sample.
            self.envelope = sample.abs().max(self.envelope * self.release);
            if self.envelope > self.threshold {
                *sample *= self.threshold / self.envelope;
            }
        }
    }
}
