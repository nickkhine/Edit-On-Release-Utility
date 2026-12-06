use std::error::Error;
use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};

const BEEP_WAV: &[u8] = include_bytes!("../assets/beep.wav");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sound {
    Mistake = 1,
    On = 2,
    Off = 3,
}

/// Keeps an output stream open permanently and mixes preloaded samples, so triggering a sound is a
/// single atomic store with no file I/O, decoding or device setup on the hot path.
pub struct Audio {
    gain: AtomicU32,
    pending: AtomicU8,
}

impl Audio {
    pub fn start(volume_pct: u32) -> Arc<Self> {
        let audio = Arc::new(Self {
            gain: AtomicU32::new(0),
            pending: AtomicU8::new(0),
        });
        audio.set_volume(volume_pct);
        let worker = audio.clone();
        thread::Builder::new()
            .name("audio".into())
            .spawn(move || worker.run())
            .expect("failed to spawn audio thread");
        audio
    }

    pub fn play(&self, sound: Sound) {
        self.pending.store(sound as u8, Ordering::Release);
    }

    pub fn set_volume(&self, pct: u32) {
        let linear = pct.min(100) as f32 / 100.0;
        // Squared so the slider feels perceptually even instead of everything happening in the top 20%.
        self.gain
            .store((linear * linear).to_bits(), Ordering::Relaxed);
    }

    /// Reopens the stream when the device errors or the Windows default output changes
    /// (e.g. switching from speakers to a headset mid-session).
    fn run(self: Arc<Self>) {
        let host = cpal::default_host();
        loop {
            match self.open_stream(&host) {
                Ok((_stream, device_name, failed)) => loop {
                    thread::sleep(Duration::from_secs(1));
                    let current = host.default_output_device().and_then(|d| d.name().ok());
                    if failed.load(Ordering::Relaxed)
                        || current.as_deref() != Some(device_name.as_str())
                    {
                        break;
                    }
                },
                Err(_) => thread::sleep(Duration::from_secs(2)),
            }
        }
    }

    fn open_stream(
        self: &Arc<Self>,
        host: &cpal::Host,
    ) -> Result<(cpal::Stream, String, Arc<AtomicBool>), Box<dyn Error>> {
        let device = host.default_output_device().ok_or("no output device")?;
        let name = device.name()?;
        let supported = device.default_output_config()?;
        let config = supported.config();
        let clips = Clips::new(config.sample_rate.0);
        let failed = Arc::new(AtomicBool::new(false));
        let stream = match supported.sample_format() {
            SampleFormat::F32 => self.build::<f32>(&device, &config, clips, failed.clone())?,
            SampleFormat::I16 => self.build::<i16>(&device, &config, clips, failed.clone())?,
            SampleFormat::U16 => self.build::<u16>(&device, &config, clips, failed.clone())?,
            other => return Err(format!("unsupported sample format {other:?}").into()),
        };
        stream.play()?;
        Ok((stream, name, failed))
    }

    fn build<T>(
        self: &Arc<Self>,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        clips: Clips,
        failed: Arc<AtomicBool>,
    ) -> Result<cpal::Stream, cpal::BuildStreamError>
    where
        T: SizedSample + FromSample<f32>,
    {
        let audio = self.clone();
        let channels = config.channels as usize;
        // (clip index, next sample position)
        let mut playing: Option<(usize, usize)> = None;
        device.build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                let pending = audio.pending.swap(0, Ordering::Acquire);
                if pending != 0 {
                    playing = Some((pending as usize - 1, 0));
                }
                let gain = f32::from_bits(audio.gain.load(Ordering::Relaxed));
                for frame in data.chunks_mut(channels) {
                    let value = match playing {
                        Some((clip, pos)) => match clips.0[clip].get(pos) {
                            Some(&sample) => {
                                playing = Some((clip, pos + 1));
                                sample * gain
                            }
                            None => {
                                playing = None;
                                0.0
                            }
                        },
                        None => 0.0,
                    };
                    frame.fill(T::from_sample(value));
                }
            },
            move |_| failed.store(true, Ordering::Relaxed),
            None,
        )
    }
}

/// Mono samples at the device rate, indexed by `Sound as usize - 1`.
struct Clips([Vec<f32>; 3]);

impl Clips {
    fn new(rate: u32) -> Self {
        let beep = decode_wav(BEEP_WAV)
            .map(|(samples, src_rate)| resample(trim_leading_silence(&samples), src_rate, rate))
            .unwrap_or_else(|| tones(&[880.0, 880.0], rate));
        Self([
            beep,
            tones(&[660.0, 990.0], rate),
            tones(&[990.0, 660.0], rate),
        ])
    }
}

/// Minimal 16-bit PCM WAV reader; channels are averaged down to mono.
fn decode_wav(bytes: &[u8]) -> Option<(Vec<f32>, u32)> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let u16_at = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
    let u32_at =
        |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);

    let mut format = None;
    let mut pos = 12;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let len = u32_at(pos + 4) as usize;
        let body = pos + 8;
        let end = body.checked_add(len)?.min(bytes.len());
        match id {
            b"fmt " if len >= 16 => {
                format = Some((u16_at(body + 2), u32_at(body + 4), u16_at(body + 14)))
            }
            b"data" => {
                let (channels, rate, bits) = format?;
                if bits != 16 || channels == 0 {
                    return None;
                }
                let samples = bytes[body..end]
                    .chunks_exact(2 * channels as usize)
                    .map(|frame| {
                        let sum: f32 = frame
                            .chunks_exact(2)
                            .map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0)
                            .sum();
                        sum / channels as f32
                    })
                    .collect();
                return Some((samples, rate));
            }
            _ => {}
        }
        pos = end + (len & 1);
    }
    None
}

/// MP3-sourced clips start with encoder padding; skipping it removes ~24ms of perceived latency.
fn trim_leading_silence(samples: &[f32]) -> &[f32] {
    let start = samples.iter().position(|s| s.abs() > 0.01).unwrap_or(0);
    &samples[start..]
}

fn resample(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || input.is_empty() {
        return input.to_vec();
    }
    let step = from as f64 / to as f64;
    let len = (input.len() as f64 / step) as usize;
    (0..len)
        .map(|i| {
            let p = i as f64 * step;
            let j = p as usize;
            let frac = (p - j as f64) as f32;
            let a = input[j];
            let b = input.get(j + 1).copied().unwrap_or(a);
            a + (b - a) * frac
        })
        .collect()
}

/// Short sine blips with 5ms fades (to avoid clicks), used for the on/off hotkey cues.
fn tones(freqs: &[f32], rate: u32) -> Vec<f32> {
    let rate = rate as f32;
    let len = (rate * 0.07) as usize;
    let fade = rate * 0.005;
    freqs
        .iter()
        .flat_map(|&freq| {
            (0..len).map(move |i| {
                let envelope = (i.min(len - i) as f32 / fade).min(1.0);
                (i as f32 / rate * freq * TAU).sin() * envelope * 0.5
            })
        })
        .collect()
}
