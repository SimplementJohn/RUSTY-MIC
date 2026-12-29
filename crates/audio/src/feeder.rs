//! Between two devices whose clocks are never quite the same: a queue that is read a little faster or slower, so that it
//! neither runs dry nor grows.

use rtrb::Consumer;

/// Samples waiting before a read, at first: what one read takes, and one more for a late thread.
const FIRST_TARGET: f32 = 960.;
const MOST_TARGET: f32 = 3840.;
const TARGET_STEP: f32 = 240.;
/// How much a queue that is too long by one sample changes the speed: gone in about ten seconds.
const PULL: f32 = 1. / (48_000. * 10.);
/// Far more than two clocks differ, far less than an ear notices.
const MOST_PULL: f32 = 0.003;
/// Of the average length.
const SMOOTHING: f32 = 0.01;

pub(crate) struct Feeder {
    queue: Consumer<f32>,
    target: f32,
    average: f32,
    /// Between `past[1]` and `past[2]`.
    position: f32,
    past: [f32; 4],
    is_filling: bool,
    /// How often the queue ran dry.
    pub gaps: u32,
}

impl Feeder {
    pub fn new(queue: Consumer<f32>) -> Self {
        Self {
            queue,
            target: FIRST_TARGET,
            average: FIRST_TARGET,
            position: 0.,
            past: [0.; 4],
            is_filling: true,
            gaps: 0,
        }
    }

    /// Never waits: silence where there is no sound yet.
    pub fn fill(&mut self, output: &mut [f32]) {
        let mut waiting = self.queue.slots() as f32;
        if self.is_filling {
            if waiting < self.target {
                output.fill(0.);
                return;
            }
            self.is_filling = false;
            self.average = self.target;
        }
        // The thread was stopped for a while. What is too old is not worth hearing.
        if waiting > self.target + 4800. {
            let extra = (waiting - self.target) as usize;
            if let Ok(old) = self.queue.read_chunk(extra) {
                old.commit_all();
            }
            waiting = self.target;
            self.average = self.target;
        }
        self.average += SMOOTHING * (waiting - self.average);
        let speed = 1. + ((self.average - self.target) * PULL).clamp(-MOST_PULL, MOST_PULL);
        for index in 0..output.len() {
            while self.position >= 1. {
                let Ok(next) = self.queue.pop() else {
                    self.run_dry(&mut output[index..]);
                    return;
                };
                self.past = [self.past[1], self.past[2], self.past[3], next];
                self.position -= 1.;
            }
            output[index] = between(self.past, self.position);
            self.position += speed;
        }
    }

    fn run_dry(&mut self, rest: &mut [f32]) {
        rest.fill(0.);
        self.is_filling = true;
        self.gaps = self.gaps.saturating_add(1);
        // This computer needs more of a reserve.
        self.target = (self.target + TARGET_STEP).min(MOST_TARGET);
    }
}

/// A smooth curve through four samples, from the second to the third.
fn between([a, b, c, d]: [f32; 4], position: f32) -> f32 {
    let first = (c - a) * 0.5;
    let second = a - 2.5 * b + 2. * c - 0.5 * d;
    let third = (d - a) * 0.5 + 1.5 * (b - c);
    ((third * position + second) * position + first) * position + b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One minute of a microphone whose clock is off by this much.
    fn run(drift: f64) -> (Feeder, Vec<f32>) {
        let (mut producer, consumer) = rtrb::RingBuffer::new(48_000);
        let mut feeder = Feeder::new(consumer);
        let (mut made, mut heard) = (0usize, vec![]);
        for turn in 0..6000 {
            let wanted = ((turn + 1) as f64 * 480. * (1. + drift)) as usize;
            for index in made..wanted {
                let time = index as f32 % 480.;
                _ = producer.push((time / 480. * std::f32::consts::TAU * 4.).sin());
            }
            made = wanted;
            let mut output = [0.; 480];
            feeder.fill(&mut output);
            heard.extend(output);
        }
        (feeder, heard)
    }

    #[test]
    fn clocks_that_differ_make_no_gap() {
        for drift in [0., 0.0002, -0.0002, 0.001, -0.001] {
            let (feeder, heard) = run(drift);
            assert_eq!(feeder.gaps, 0, "{drift}");
            assert!(feeder.queue.slots() < 2400, "{drift}");
            // No click either: this sine never moves more than 0.053 from one sample to the next.
            let jump = heard[2000..]
                .windows(2)
                .map(|pair| (pair[1] - pair[0]).abs())
                .fold(0., f32::max);
            assert!(jump < 0.06, "{drift}: {jump}");
        }
    }

    #[test]
    fn a_microphone_that_stops_is_silence_and_then_sound_again() {
        let (mut producer, consumer) = rtrb::RingBuffer::new(48_000);
        let mut feeder = Feeder::new(consumer);
        let mut output = [1.; 480];
        feeder.fill(&mut output);
        assert_eq!(output, [0.; 480]);
        assert_eq!(feeder.gaps, 0);
        (0..960).for_each(|_| producer.push(0.5).unwrap());
        for _ in 0..3 {
            feeder.fill(&mut output);
        }
        assert_eq!(output[479], 0.);
        assert_eq!(feeder.gaps, 1);
        (0..4800).for_each(|_| producer.push(0.5).unwrap());
        feeder.fill(&mut output);
        feeder.fill(&mut output);
        assert_eq!(output[479], 0.5);
    }

    #[test]
    fn old_sound_is_thrown_away() {
        let (mut producer, consumer) = rtrb::RingBuffer::new(48_000);
        let mut feeder = Feeder::new(consumer);
        (0..40_000).for_each(|_| producer.push(0.5).unwrap());
        feeder.fill(&mut [0.; 480]);
        assert!(feeder.queue.slots() <= 960);
    }
}
