//! How late VB-CABLE is by itself, without the program: plays a soft noise into it for some seconds and looks for it at the
//! other end. Whoever listens to the virtual microphone meanwhile hears the noise.

use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use wasapi::{DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

const SECONDS: usize = 4;
const MODE: StreamMode = StreamMode::EventsShared {
    autoconvert: true,
    buffer_duration_hns: 0,
};

fn noise() -> Vec<f32> {
    let mut state = 1u32;
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / (1 << 24) as f32 - 0.5
    };
    (0..SECONDS * dsp::RATE).map(|_| next() * 0.03).collect()
}

/// When the first sample was played, in units of 100 ns.
fn play(id: &str, samples: &[f32]) -> Result<i64> {
    let _com = windows_core::init_mta();
    let mut client = DeviceEnumerator::new()?.get_device(id)?.get_iaudioclient()?;
    let format = WaveFormat::new(32, 32, SampleType::Float, dsp::RATE, 1, None);
    client.initialize_client(&format, Direction::Render, MODE, None)?;
    let event = client.set_get_eventhandle()?;
    let render = client.get_audiorenderclient()?;
    let clock = client.get_audioclock()?;
    let mut rest = samples;
    let mut start = 0;
    let mut has_started = false;
    while !rest.is_empty() {
        let (now, later) = rest.split_at((client.get_available_space_in_frames()? as usize).min(rest.len()));
        let bytes: Vec<u8> = now.iter().flat_map(|sample| sample.to_le_bytes()).collect();
        render.write_to_device(&bytes, None)?;
        rest = later;
        if !has_started {
            client.start_stream()?;
            has_started = true;
        }
        event.wait_for_event(2000)?;
        let (position, time) = clock.get_position()?;
        if position > 0 {
            start = time as i64 - (position as f64 / clock.get_frequency()? as f64 * 1e7) as i64;
        }
    }
    client.stop_stream()?;
    Ok(start)
}

fn main() -> Result<()> {
    let cable = audio::cable()?.ok_or("no cable")?;
    let heard = Arc::new(Mutex::new((None, vec![])));
    let kept = heard.clone();
    let recorder = thread::spawn(move || -> Result<()> {
        let _com = windows_core::init_mta();
        let mut client = DeviceEnumerator::new()?
            .get_device(&cable.output.id)?
            .get_iaudioclient()?;
        let format = WaveFormat::new(32, 32, SampleType::Float, dsp::RATE, 1, None);
        client.initialize_client(&format, Direction::Capture, MODE, None)?;
        let event = client.set_get_eventhandle()?;
        let capture = client.get_audiocaptureclient()?;
        let mut bytes = vec![0; client.get_buffer_size()? as usize * 4];
        client.start_stream()?;
        let begun = Instant::now();
        while begun.elapsed() < Duration::from_secs(SECONDS as u64 + 2) {
            event.wait_for_event(2000)?;
            while capture.get_next_packet_size()?.is_some_and(|frames| frames > 0) {
                let (frames, info) = capture.read_from_device(&mut bytes)?;
                let mut kept = kept.lock().map_err(|_| "a thread failed")?;
                kept.0.get_or_insert(info.timestamp as i64);
                let packet = &bytes[..frames as usize * 4];
                kept.1
                    .extend(packet.as_chunks::<4>().0.iter().map(|bytes| f32::from_le_bytes(*bytes)));
            }
        }
        Ok(())
    });
    thread::sleep(Duration::from_millis(700));
    let noise = noise();
    let start = play(&cable.input.id, &noise)?;
    recorder.join().map_err(|_| "a thread failed")??;
    let heard = heard.lock().map_err(|_| "a thread failed")?;
    let offset = (start - heard.0.unwrap_or_default()) as f64 / 1e7 * dsp::RATE as f64;
    let piece = &noise[dsp::RATE..2 * dsp::RATE];
    let norm = |samples: &[f32]| samples.iter().map(|sample| sample * sample).sum::<f32>().sqrt();
    let best = (0..dsp::RATE / 2)
        .filter_map(|delay| {
            let from = (offset + (dsp::RATE + delay) as f64) as usize;
            let other = heard.1.get(from..from + piece.len())?;
            let product: f32 = piece.iter().zip(other).map(|(one, other)| one * other).sum();
            Some((delay, product / (norm(piece) * norm(other)).max(1e-9)))
        })
        .max_by(|one, other| one.1.total_cmp(&other.1));
    match best {
        Some((delay, likeness)) => println!(
            "the cable alone: {:.1} ms late, likeness {likeness:.2}",
            delay as f32 * 1000. / dsp::RATE as f32
        ),
        None => println!("nothing to compare"),
    }
    Ok(())
}
