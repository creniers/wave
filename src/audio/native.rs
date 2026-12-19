use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub struct Audio {
    pub stream: Option<cpal::Stream>,
    pub position: Arc<AtomicUsize>,
    pub length: usize,
}

impl Audio {
    pub fn new() -> Self {
        Audio {
            stream: None,
            position: Arc::new(AtomicUsize::new(0)),
            length: 0,
        }
    }

    pub fn play(
        &mut self,
        samples: Vec<f32>,
        sample_rate: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.stream = None;
        self.position.store(0, Ordering::Relaxed);
        self.length = samples.len();

        let stream = build_stream(samples, sample_rate, self.position.clone())?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.stream = None;
    }

    pub fn is_playing(&self) -> bool {
        self.stream.is_some() && self.position() < self.length
    }

    pub fn position(&self) -> usize {
        self.position.load(Ordering::Relaxed)
    }

    pub fn has_stream(&self) -> bool {
        self.stream.is_some()
    }
}

fn build_stream(
    samples: Vec<f32>,
    sample_rate: u32,
    position: Arc<AtomicUsize>,
) -> Result<cpal::Stream, Box<dyn std::error::Error>> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("No audio output detected")?;

    let config = device.default_output_config()?;
    let nb_channels = config.channels() as usize;
    let mut stream_config = config.config();
    stream_config.sample_rate = sample_rate;

    let stream = device.build_output_stream(
        stream_config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for block in data.chunks_mut(nb_channels) {
                let i = position.fetch_add(1, Ordering::Relaxed);
                let sample = samples.get(i).copied().unwrap_or(0.0);
                block.fill(sample);
            }
        },
        |err| eprintln!("erreur audio : {err}"),
        None,
    )?;

    stream.play()?;

    Ok(stream)
}
