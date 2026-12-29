//! Runs the sound on threads of its own, and starts it again when a device comes back.

use std::{
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use dsp::{Chain, Slot};
use rtrb::{Producer, RingBuffer};
use win::priority::ProAudio;

use crate::{
    Error,
    devices::with_com,
    streams::{Microphone, Speaker},
};

/// Before the next try with a device that is not there.
const PAUSE: Duration = Duration::from_secs(1);
/// Of a queue, in samples: far more than is ever waiting.
const QUEUE: usize = 48_000;

/// Ids of the devices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route {
    /// `None`: nothing runs.
    pub microphone: Option<String>,
    /// The input of the cable.
    pub cable: Option<String>,
    /// Where the user listens to the result.
    pub headphones: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Off,
    Running,
    /// Tries again every second. The text is for the log and the details.
    Waiting(String),
}

/// The highest peaks since the last question, 1 is the most a device can take.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Levels {
    pub before: f32,
    pub after: f32,
}

#[derive(Default)]
struct Wish {
    route: Route,
    slots: Vec<Slot>,
    /// Built outside of the thread of the sound, which leaves the old one here: building and dropping take time.
    chain: Chain,
    is_new: bool,
    ends: bool,
}

#[derive(Default)]
struct Shared {
    wish: Mutex<Wish>,
    changed: Condvar,
    /// The devices are to be opened again.
    reroute: AtomicBool,
    state: Mutex<State>,
    is_muted: AtomicBool,
    is_bypassed: AtomicBool,
    before: AtomicU32,
    after: AtomicU32,
    gaps: AtomicU32,
}

impl Shared {
    fn wish(&self) -> MutexGuard<'_, Wish> {
        self.wish.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self, state: State) {
        let mut now = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if *now != state {
            log::info!("sound: {state:?}");
            *now = state;
        }
    }
}

pub struct Engine {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Engine {
    pub fn start() -> Result<Self, Error> {
        let shared = Arc::<Shared>::default();
        let thread = thread::Builder::new().name("sound".into()).spawn({
            let shared = shared.clone();
            move || with_com(|| supervise(&shared))
        })?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    pub fn set_route(&self, route: Route) {
        let mut wish = self.shared.wish();
        if wish.route != route {
            wish.route = route;
            self.shared.reroute.store(true, Relaxed);
            self.shared.changed.notify_all();
        }
    }

    pub fn set_filters(&self, slots: &[Slot]) {
        let chain = Chain::new(slots);
        let mut wish = self.shared.wish();
        wish.slots = slots.to_vec();
        let old = std::mem::replace(&mut wish.chain, chain);
        wish.is_new = true;
        drop(wish);
        // Only now: the thread of the sound may want the lock.
        drop(old);
    }

    pub fn set_muted(&self, is_muted: bool) {
        self.shared.is_muted.store(is_muted, Relaxed);
    }

    /// The sound of the microphone as it is, to compare.
    pub fn set_bypassed(&self, is_bypassed: bool) {
        self.shared.is_bypassed.store(is_bypassed, Relaxed);
    }

    pub fn state(&self) -> State {
        self.shared.state.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn take_levels(&self) -> Levels {
        let take = |level: &AtomicU32| f32::from_bits(level.swap(0, Relaxed));
        Levels {
            before: take(&self.shared.before),
            after: take(&self.shared.after),
        }
    }

    /// How often the sound for the cable came too late since the devices were opened.
    pub fn gaps(&self) -> u32 {
        self.shared.gaps.load(Relaxed)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.shared.wish().ends = true;
        self.shared.reroute.store(true, Relaxed);
        self.shared.changed.notify_all();
        if let Some(thread) = self.thread.take() {
            _ = thread.join();
        }
    }
}

fn supervise(shared: &Shared) {
    loop {
        let route = {
            let mut wish = shared.wish();
            loop {
                if wish.ends {
                    return;
                }
                if wish.route.microphone.is_some() {
                    break;
                }
                shared.tell(State::Off);
                wish = shared.changed.wait(wish).unwrap_or_else(PoisonError::into_inner);
            }
            shared.reroute.store(false, Relaxed);
            wish.route.clone()
        };
        if let Err(error) = run(shared, &route) {
            shared.tell(State::Waiting(error.to_string()));
            let wish = shared.wish();
            if !shared.reroute.load(Relaxed) {
                _ = shared.changed.wait_timeout(wish, PAUSE);
            }
        }
    }
}

/// Until the devices are to be opened again, or one of them fails.
fn run(shared: &Shared, route: &Route) -> Result<(), Error> {
    let stop = AtomicBool::new(false);
    thread::scope(|scope| {
        // Whatever ends this function ends the other threads: the scope waits for them.
        let _stop = StopAtEnd(&stop);
        let mut players = vec![];
        let mut queues: Vec<Producer<f32>> = vec![];
        for (id, is_cable) in [(&route.cable, true), (&route.headphones, false)] {
            let Some(id) = id else { continue };
            let (producer, consumer) = RingBuffer::new(QUEUE);
            let stop = &stop;
            let play = move || {
                with_com(|| {
                    Speaker::open(id)?.play(consumer, stop, |gaps| {
                        if is_cable {
                            shared.gaps.store(gaps, Relaxed);
                        }
                    })
                })
            };
            players.push((is_cable, thread::Builder::new().spawn_scoped(scope, play)?));
            queues.push(producer);
        }
        let mut microphone = Microphone::open(route.microphone.as_deref().unwrap_or_default())?;
        let mut chain = {
            let mut wish = shared.wish();
            wish.is_new = false;
            Chain::new(&wish.slots)
        };
        let _priority = ProAudio::new();
        while !shared.reroute.load(Relaxed) {
            microphone.listen(|samples| {
                take_settings(shared, &mut chain);
                raise(&shared.before, samples);
                if !shared.is_bypassed.load(Relaxed) {
                    chain.process(samples);
                }
                if shared.is_muted.load(Relaxed) {
                    samples.fill(0.);
                }
                raise(&shared.after, samples);
                for queue in &mut queues {
                    for sample in &*samples {
                        // Full: its player is stuck, and tells so itself.
                        _ = queue.push(*sample);
                    }
                }
            })?;
            shared.tell(State::Running);
            // Headphones that are unplugged must not stop the microphone.
            if let Some(index) = players
                .iter()
                .position(|(is_cable, player)| *is_cable && player.is_finished())
            {
                let (_, player) = players.swap_remove(index);
                return player.join().unwrap_or(Err(Error::Silent));
            }
        }
        Ok(())
    })
}

/// Never waits: the next piece of sound is 10 ms away.
fn take_settings(shared: &Shared, chain: &mut Chain) {
    let Ok(mut wish) = shared.wish.try_lock() else {
        return;
    };
    if wish.is_new {
        wish.is_new = false;
        if !chain.update(&wish.slots) {
            std::mem::swap(chain, &mut wish.chain);
        }
    }
}

fn raise(level: &AtomicU32, samples: &[f32]) {
    let peak = samples.iter().fold(0f32, |most, sample| most.max(sample.abs()));
    // Positive numbers have the same order as their bits.
    level.fetch_max(peak.to_bits(), Relaxed);
}

struct StopAtEnd<'a>(&'a AtomicBool);

impl Drop for StopAtEnd<'_> {
    fn drop(&mut self) {
        self.0.store(true, Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_without_a_microphone_is_off_and_ends() {
        let engine = Engine::start().unwrap();
        engine.set_filters(&dsp::built_in()[0].filters);
        assert_eq!(engine.state(), State::Off);
        assert_eq!(engine.take_levels(), Levels::default());
    }

    #[test]
    fn a_microphone_that_is_not_there_is_waited_for() {
        let engine = Engine::start().unwrap();
        engine.set_route(Route {
            microphone: Some("nowhere".into()),
            ..Default::default()
        });
        for _ in 0..100 {
            if matches!(engine.state(), State::Waiting(_)) {
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
        panic!("{:?}", engine.state());
    }
}
