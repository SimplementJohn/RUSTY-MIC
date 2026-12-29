//! RNNoise: a small neural network that keeps the voice.

use nnnoiseless::DenoiseState;

use crate::FRAME;

/// RNNoise works on the numbers of 16-bit sound.
const SCALE: f32 = 32768.;

/// Takes any number of samples, and is late by one frame.
pub struct Noise {
    state: Box<DenoiseState<'static>>,
    input: [f32; FRAME],
    output: [f32; FRAME],
    filled: usize,
}

impl Noise {
    pub fn new() -> Self {
        Self {
            state: DenoiseState::new(),
            input: [0.; FRAME],
            output: [0.; FRAME],
            filled: 0,
        }
    }

    pub fn process(&mut self, samples: &mut [f32]) {
        for sample in samples {
            self.input[self.filled] = *sample * SCALE;
            *sample = self.output[self.filled] / SCALE;
            self.filled += 1;
            if self.filled == FRAME {
                self.state.process_frame(&mut self.output, &self.input);
                self.filled = 0;
            }
        }
    }
}
