//! One stream of a device. Windows changes the rate and the channels where they are not ours.

use std::{
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    time::{Duration, Instant},
};

use rtrb::Consumer;
use wasapi::{
    AudioCaptureClient, AudioClient, AudioRenderClient, DeviceEnumerator, Direction, Handle, SampleType, StreamMode,
    WaveFormat,
};
use win::priority::ProAudio;

use crate::{Error, feeder::Feeder};

/// Of one wait. A device that is unplugged may never wake its thread.
const PATIENCE: u32 = 200;
/// A device that says nothing for so long is started again.
const MOST_SILENCE: Duration = Duration::from_secs(2);
const SAMPLE: usize = size_of::<f32>();

struct Stream {
    client: AudioClient,
    event: Handle,
}

impl Stream {
    fn open(id: &str, direction: Direction, channels: usize) -> Result<Self, Error> {
        let device = DeviceEnumerator::new()?.get_device(id).map_err(|_| Error::Missing)?;
        let mut client = device.get_iaudioclient()?;
        let format = WaveFormat::new(32, 32, SampleType::Float, dsp::RATE, channels, None);
        let mode = StreamMode::EventsShared {
            autoconvert: true,
            buffer_duration_hns: 0,
        };
        client.initialize_client(&format, direction, mode, None)?;
        let event = client.set_get_eventhandle()?;
        Ok(Self { client, event })
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        _ = self.client.stop_stream();
    }
}

pub(crate) struct Microphone {
    stream: Stream,
    capture: AudioCaptureClient,
    bytes: Vec<u8>,
    samples: Vec<f32>,
    heard: Instant,
}

impl Microphone {
    pub fn open(id: &str) -> Result<Self, Error> {
        let stream = Stream::open(id, Direction::Capture, 1)?;
        let capture = stream.client.get_audiocaptureclient()?;
        // A packet is never larger than the buffer of the device.
        let frames = stream.client.get_buffer_size()? as usize;
        stream.client.start_stream()?;
        Ok(Self {
            stream,
            capture,
            bytes: vec![0; frames * SAMPLE],
            samples: vec![0.; frames],
            heard: Instant::now(),
        })
    }

    /// Waits for sound, and gives each piece to `take`. Returns after a while without any.
    pub fn listen(&mut self, mut take: impl FnMut(&mut [f32])) -> Result<(), Error> {
        _ = self.stream.event.wait_for_event(PATIENCE);
        while self.capture.get_next_packet_size()?.is_some_and(|frames| frames > 0) {
            let (frames, info) = self.capture.read_from_device(&mut self.bytes)?;
            if frames == 0 {
                break;
            }
            self.heard = Instant::now();
            let samples = &mut self.samples[..frames as usize];
            if info.flags.silent {
                samples.fill(0.);
            } else {
                for (sample, bytes) in samples.iter_mut().zip(self.bytes.as_chunks::<SAMPLE>().0) {
                    *sample = f32::from_le_bytes(*bytes);
                }
            }
            take(samples);
        }
        if self.heard.elapsed() > MOST_SILENCE {
            return Err(Error::Silent);
        }
        Ok(())
    }
}

pub(crate) struct Speaker {
    stream: Stream,
    render: AudioRenderClient,
    bytes: Vec<u8>,
    samples: Vec<f32>,
}

/// The same sound in both ears.
const EARS: usize = 2;

impl Speaker {
    pub fn open(id: &str) -> Result<Self, Error> {
        let stream = Stream::open(id, Direction::Render, EARS)?;
        let render = stream.client.get_audiorenderclient()?;
        let frames = stream.client.get_buffer_size()? as usize;
        Ok(Self {
            stream,
            render,
            bytes: vec![0; frames * SAMPLE * EARS],
            samples: vec![0.; frames],
        })
    }

    /// Plays the queue until `stop`. `gaps` hears how often the queue ran dry.
    pub fn play(mut self, queue: Consumer<f32>, stop: &AtomicBool, gaps: impl Fn(u32)) -> Result<(), Error> {
        let _priority = ProAudio::new();
        let mut feeder = Feeder::new(queue);
        // Windows wants something to play before the start.
        self.write(None)?;
        self.stream.client.start_stream()?;
        let mut heard = Instant::now();
        while !stop.load(Relaxed) {
            if self.stream.event.wait_for_event(PATIENCE).is_err() {
                if heard.elapsed() > MOST_SILENCE {
                    return Err(Error::Silent);
                }
                continue;
            }
            heard = Instant::now();
            self.write(Some(&mut feeder))?;
            gaps(feeder.gaps);
        }
        Ok(())
    }

    fn write(&mut self, feeder: Option<&mut Feeder>) -> Result<(), Error> {
        let frames = self.stream.client.get_available_space_in_frames()? as usize;
        let samples = &mut self.samples[..frames];
        match feeder {
            Some(feeder) => feeder.fill(samples),
            None => samples.fill(0.),
        }
        let bytes = &mut self.bytes[..frames * SAMPLE * EARS];
        for (sample, ears) in samples.iter().zip(bytes.as_chunks_mut::<{ SAMPLE * EARS }>().0) {
            let sample = sample.to_le_bytes();
            ears[..SAMPLE].copy_from_slice(&sample);
            ears[SAMPLE..].copy_from_slice(&sample);
        }
        Ok(self.render.write_to_device(bytes, None)?)
    }
}
