//! Records a call: the microphone and the computer's own sound, each to a
//! 16 kHz mono file that is written as the meeting goes on.

use anyhow::{anyhow, Result};
use hound::{SampleFormat as WavFormat, WavSpec, WavWriter};
use log::warn;
use rodio::cpal::{
    self,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use rodio::cpal::{Device, SampleFormat, Stream};
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const RATE: u32 = 16_000;

pub fn wav_spec() -> WavSpec {
    WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: WavFormat::Int,
    }
}

/// Brings mono audio at any rate down to 16 kHz by averaging, which is enough
/// for speech.
pub struct Downsampler {
    step: f64,
    filled: f64,
    sum: f64,
}

impl Downsampler {
    pub fn new(rate: u32) -> Self {
        Self {
            step: rate as f64 / RATE as f64,
            filled: 0.0,
            sum: 0.0,
        }
    }

    pub fn push(&mut self, input: &[f32], out: &mut Vec<f32>) {
        for &sample in input {
            let mut left = 1.0;
            while self.filled + left >= self.step {
                let part = self.step - self.filled;
                self.sum += sample as f64 * part;
                out.push((self.sum / self.step) as f32);
                left -= part;
                self.sum = 0.0;
                self.filled = 0.0;
            }
            self.sum += sample as f64 * left;
            self.filled += left;
        }
    }
}

struct Track {
    _stream: Stream,
    audio: mpsc::Receiver<Vec<f32>>,
    down: Downsampler,
    file: WavWriter<BufWriter<File>>,
    written: u64,
}

impl Track {
    fn open(device: &Device, output: bool, path: PathBuf) -> Result<Self> {
        let supported = if output {
            device.default_output_config()?
        } else {
            device.default_input_config()?
        };
        let format = supported.sample_format();
        let config = supported.config();
        let channels = config.channels.max(1) as usize;
        let rate = config.sample_rate;
        let (send, audio) = mpsc::channel();
        // An output device opened for input gives back what it is playing.
        let stream = device.build_input_stream_raw(
            config,
            format,
            move |data: &cpal::Data, _| {
                let samples: Vec<f32> = match format {
                    SampleFormat::F32 => data.as_slice::<f32>().unwrap_or_default().to_vec(),
                    SampleFormat::I16 => data
                        .as_slice::<i16>()
                        .unwrap_or_default()
                        .iter()
                        .map(|&s| s as f32 / 32_768.0)
                        .collect(),
                    SampleFormat::I32 => data
                        .as_slice::<i32>()
                        .unwrap_or_default()
                        .iter()
                        .map(|&s| s as f32 / 2_147_483_648.0)
                        .collect(),
                    _ => Vec::new(),
                };
                let mono = samples
                    .chunks(channels)
                    .map(|frame| frame.iter().sum::<f32>() / channels as f32)
                    .collect();
                let _ = send.send(mono);
            },
            |e| warn!("Meeting audio stopped: {e}"),
            None,
        )?;
        stream.play()?;
        Ok(Self {
            _stream: stream,
            audio,
            down: Downsampler::new(rate),
            file: WavWriter::create(path, wav_spec())?,
            written: 0,
        })
    }

    /// Writes what has arrived, then keeps the track in step with the clock:
    /// nothing at all arrives while the computer plays nothing.
    fn drain(&mut self, elapsed: Duration) -> Result<()> {
        let mut out = Vec::new();
        while let Ok(block) = self.audio.try_recv() {
            self.down.push(&block, &mut out);
        }
        let due = (elapsed.as_secs_f64() * RATE as f64) as u64;
        let behind = due.saturating_sub(self.written + out.len() as u64);
        if behind > RATE as u64 / 2 {
            out.extend(std::iter::repeat_n(0.0, behind as usize));
        }
        for sample in &out {
            self.file
                .write_sample((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
        }
        self.written += out.len() as u64;
        // Keeps the file readable should VoxPlume be closed mid-meeting.
        self.file.flush()?;
        Ok(())
    }
}

pub struct Recorder {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Recorder {
    /// Starts writing `you.wav` and, with `call_sound`, `others.wav` in
    /// `folder`. Returns once the devices are open.
    pub fn start(folder: PathBuf, microphone: Option<String>, call_sound: bool) -> Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let (ready, opened) = mpsc::channel();
        // The streams stay on the thread that made them.
        let thread = thread::Builder::new()
            .name("meeting-recorder".into())
            .spawn(move || {
                let tracks = open(&folder, microphone, call_sound);
                let mut tracks = match tracks {
                    Ok(tracks) => {
                        let _ = ready.send(Ok(()));
                        tracks
                    }
                    Err(e) => {
                        let _ = ready.send(Err(e));
                        return;
                    }
                };
                let started = Instant::now();
                loop {
                    let done = stopping.load(Ordering::Acquire);
                    for track in &mut tracks {
                        if let Err(e) = track.drain(started.elapsed()) {
                            warn!("Could not write the meeting audio: {e}");
                        }
                    }
                    if done {
                        break;
                    }
                    thread::sleep(Duration::from_millis(250));
                }
                for track in tracks {
                    if let Err(e) = track.file.finalize() {
                        warn!("Could not close the meeting audio: {e}");
                    }
                }
            })?;
        opened
            .recv()
            .map_err(|_| anyhow!("The recorder did not start"))??;
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }
}

/// Dropping the recorder closes the devices, so the microphone can never stay
/// open with nothing on screen saying so.
impl Drop for Recorder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn open(
    folder: &std::path::Path,
    microphone: Option<String>,
    call_sound: bool,
) -> Result<Vec<Track>> {
    let host = crate::audio_toolkit::get_cpal_host();
    let chosen = microphone.and_then(|name| {
        host.input_devices()
            .ok()?
            .find(|d| d.description().is_ok_and(|i| i.name() == name))
    });
    let input = chosen
        .or_else(|| host.default_input_device())
        .ok_or_else(|| anyhow!("No microphone was found"))?;
    let mut tracks = vec![Track::open(&input, false, folder.join("you.wav"))?];
    // Only Windows lets an output be listened to.
    if call_sound && cfg!(target_os = "windows") {
        let output = host
            .default_output_device()
            .ok_or_else(|| anyhow!("No speakers were found"))?;
        tracks.push(Track::open(&output, true, folder.join("others.wav"))?);
    }
    Ok(tracks)
}

#[cfg(test)]
mod tests {
    use super::Downsampler;

    #[test]
    fn keeps_the_length_in_time() {
        for rate in [16_000, 44_100, 48_000] {
            let mut out = Vec::new();
            Downsampler::new(rate).push(&vec![0.5; rate as usize], &mut out);
            assert!(
                (out.len() as i64 - 16_000).abs() <= 1,
                "{rate}: {}",
                out.len()
            );
            assert!(out.iter().all(|s| (s - 0.5).abs() < 1e-4));
        }
    }
}
