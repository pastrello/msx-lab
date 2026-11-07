use cpal::{
    FromSample, SizedSample,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use msx_lab::psg::SAMPLE_RATE;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

pub struct Audio {
    queue: Arc<Mutex<VecDeque<f32>>>,
    _stream: cpal::Stream,
}
impl Audio {
    pub fn new() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("No audio output device")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let config = supported.config();
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => stream::<f32>(&device, &config, queue.clone()),
            cpal::SampleFormat::F64 => stream::<f64>(&device, &config, queue.clone()),
            cpal::SampleFormat::I16 => stream::<i16>(&device, &config, queue.clone()),
            cpal::SampleFormat::I32 => stream::<i32>(&device, &config, queue.clone()),
            cpal::SampleFormat::U16 => stream::<u16>(&device, &config, queue.clone()),
            format => return Err(format!("Unsupported output sample format {format}")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            queue,
            _stream: stream,
        })
    }
    pub fn push(&self, samples: Vec<f32>, speed: usize) {
        if let Ok(mut q) = self.queue.lock() {
            // Keep latency bounded after focus loss or host stalls; 2x also doubles pitch.
            if q.len() > SAMPLE_RATE as usize / 10 {
                q.clear();
            }
            q.extend(samples.into_iter().step_by(speed));
        }
    }
    pub fn clear(&self) {
        if let Ok(mut q) = self.queue.lock() {
            q.clear();
        }
    }
}
fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    queue: Arc<Mutex<VecDeque<f32>>>,
) -> Result<cpal::Stream, String> {
    let channels = config.channels as usize;
    let ratio = SAMPLE_RATE as f64 / config.sample_rate.0 as f64;
    let mut phase = 0.0;
    let mut current = 0.0;
    device
        .build_output_stream(
            config,
            move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
                if let Ok(mut q) = queue.try_lock() {
                    for frame in out.chunks_mut(channels) {
                        phase += ratio;
                        while phase >= 1.0 {
                            current = q.pop_front().unwrap_or(0.0);
                            phase -= 1.0;
                        }
                        frame.fill(T::from_sample(current));
                    }
                } else {
                    out.fill(T::from_sample(0.0));
                }
            },
            |err| eprintln!("Audio: {err}"),
            None,
        )
        .map_err(|e| e.to_string())
}
