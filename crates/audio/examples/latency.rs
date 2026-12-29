//! How late the sound is behind the microphone: `latency <microphone> [cable] [seconds]`, with parts of the names. Compares
//! what the microphone hears with what comes out of the cable, both kept in memory only. No filter runs: RNNoise adds
//! 20 ms to the result. There must be some sound in the room.

use std::{thread, time::Duration};

use audio::{Engine, Route};
use wasapi::{DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Of the first sample, in units of 100 ns, and the samples.
fn record(id: &str, seconds: usize) -> Result<(u64, Vec<f32>)> {
    let _com = windows_core::init_mta();
    let mut client = DeviceEnumerator::new()?.get_device(id)?.get_iaudioclient()?;
    let format = WaveFormat::new(32, 32, SampleType::Float, dsp::RATE, 1, None);
    let mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: 0,
    };
    client.initialize_client(&format, Direction::Capture, mode, None)?;
    let event = client.set_get_eventhandle()?;
    let capture = client.get_audiocaptureclient()?;
    let mut bytes = vec![0; client.get_buffer_size()? as usize * 4];
    let (mut start, mut samples) = (None, vec![]);
    client.start_stream()?;
    while samples.len() < seconds * dsp::RATE {
        event.wait_for_event(2000)?;
        while capture.get_next_packet_size()?.is_some_and(|frames| frames > 0) {
            let (frames, info) = capture.read_from_device(&mut bytes)?;
            start.get_or_insert(info.timestamp);
            let packet = &bytes[..frames as usize * 4];
            samples.extend(packet.as_chunks::<4>().0.iter().map(|bytes| f32::from_le_bytes(*bytes)));
        }
    }
    client.stop_stream()?;
    Ok((start.unwrap_or_default(), samples))
}

fn main() -> Result<()> {
    let mut words = std::env::args().skip(1);
    let microphone = words.next().unwrap_or_default();
    let cable = words.next().unwrap_or_else(|| "VB-Audio Virtual Cable".into());
    let seconds = words.next().and_then(|word| word.parse().ok()).unwrap_or(8);
    let find = |direction, part: &str| -> Result<String> {
        let _com = windows_core::init_mta();
        let devices = DeviceEnumerator::new()?.get_device_collection(direction)?;
        for device in &devices {
            let device = device?;
            if device.get_friendlyname()?.contains(part) {
                return Ok(device.get_id()?);
            }
        }
        Err(format!("no {part}").into())
    };
    let source = find(Direction::Capture, &microphone)?;
    let output = find(Direction::Capture, &cable)?;
    let engine = Engine::start()?;
    engine.set_route(Route {
        microphone: Some(source.clone()),
        cable: Some(find(Direction::Render, &cable)?),
        headphones: None,
    });
    thread::sleep(Duration::from_secs(2));
    let direct = thread::spawn(move || record(&source, seconds));
    let (late_start, late) = record(&output, seconds)?;
    let (start, direct) = direct.join().map_err(|_| "a thread failed")??;
    println!("{:?}, {} gaps", engine.state(), engine.gaps());

    let level = |samples: &[f32]| {
        dsp::decibels((samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt())
    };
    println!("microphone {:.1} dB, cable {:.1} dB", level(&direct), level(&late));

    // Where in `late` the middle of `direct` is found.
    let offset = (late_start as i64 - start as i64) * dsp::RATE as i64 / 10_000_000;
    let piece = &direct[dsp::RATE..direct.len() - dsp::RATE];
    let norm = |samples: &[f32]| samples.iter().map(|sample| sample * sample).sum::<f32>().sqrt();
    let best = (0..dsp::RATE as i64 / 4)
        .filter_map(|delay| {
            let from = usize::try_from(dsp::RATE as i64 + delay - offset).ok()?;
            let other = late.get(from..from + piece.len())?;
            let product: f32 = piece.iter().zip(other).step_by(3).map(|(one, other)| one * other).sum();
            Some((delay, 3. * product / (norm(piece) * norm(other)).max(1e-9)))
        })
        .max_by(|one, other| one.1.total_cmp(&other.1));
    match best {
        Some((delay, likeness)) => {
            println!(
                "{:.1} ms late, likeness {likeness:.2}",
                delay as f32 * 1000. / dsp::RATE as f32
            );
        }
        None => println!("nothing to compare"),
    }
    Ok(())
}
