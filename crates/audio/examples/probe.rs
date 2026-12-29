//! Lists the devices, then runs a microphone through the first preset: `probe [part of its name] [seconds]`.

use std::{thread, time::Duration};

use audio::{Engine, Route};

fn main() -> Result<(), audio::Error> {
    let mut words = std::env::args().skip(1);
    let wanted = words.next().unwrap_or_default();
    let seconds: u32 = words.next().and_then(|word| word.parse().ok()).unwrap_or(5);
    let microphones = audio::microphones()?;
    for device in &microphones {
        println!("microphone: {}", device.name);
    }
    let cable = audio::cable()?;
    println!("cable: {cable:?}");
    let Some(microphone) = microphones.iter().find(|device| device.name.contains(&wanted)) else {
        return Err(audio::Error::Missing);
    };
    println!("listening to {}", microphone.name);
    let engine = Engine::start()?;
    engine.set_filters(&dsp::built_in()[0].filters);
    engine.set_route(Route {
        microphone: Some(microphone.id.clone()),
        cable: cable.map(|cable| cable.input.id),
        headphones: None,
    });
    for _ in 0..seconds {
        thread::sleep(Duration::from_secs(1));
        let levels = engine.take_levels();
        println!(
            "{:?}, before {:.1} dB, after {:.1} dB, {} gaps",
            engine.state(),
            dsp::decibels(levels.before),
            dsp::decibels(levels.after),
            engine.gaps()
        );
    }
    Ok(())
}
