use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{AudioBufferSourceNode, AudioContext};

pub struct Audio {
    ctx: Option<AudioContext>,
    source: Option<AudioBufferSourceNode>,
    start_time: Rc<Cell<f64>>,
    cancelled: Rc<Cell<bool>>,
    sample_rate: u32,
    length: usize,
}

impl Audio {
    pub fn new() -> Self {
        Audio {
            ctx: None,
            source: None,
            start_time: Rc::new(Cell::new(0.0)),
            cancelled: Rc::new(Cell::new(false)),
            sample_rate: 0,
            length: 0,
        }
    }

    pub fn play(
        &mut self,
        samples: Vec<f32>,
        sample_rate: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.stop();

        if samples.is_empty() || sample_rate == 0 {
            self.length = 0;
            self.sample_rate = sample_rate;
            return Ok(());
        }

        let ctx = match self.ctx.as_ref() {
            Some(ctx) => ctx.clone(),
            None => {
                let ctx = AudioContext::new()
                    .map_err(|e| format!("Impossible de créer AudioContext : {e:?}"))?;
                self.ctx = Some(ctx.clone());
                ctx
            }
        };

        let buffer = ctx
            .create_buffer(1, samples.len() as u32, sample_rate as f32)
            .map_err(|e| format!("Impossible de créer AudioBuffer : {e:?}"))?;

        buffer
            .copy_to_channel(&samples, 0)
            .map_err(|e| format!("Impossible de copier les échantillons : {e:?}"))?;

        let source = ctx
            .create_buffer_source()
            .map_err(|e| format!("Impossible de créer AudioBufferSourceNode : {e:?}"))?;

        source.set_buffer(Some(&buffer));
        source
            .connect_with_audio_node(&ctx.destination())
            .map_err(|e| format!("Impossible de connecter la source audio : {e:?}"))?;

        let cancelled = Rc::new(Cell::new(false));
        let start_time = Rc::new(Cell::new(ctx.current_time()));

        self.start_time = start_time.clone();
        self.cancelled = cancelled.clone();
        self.sample_rate = sample_rate;
        self.length = samples.len();
        self.source = Some(source.clone());

        let resume_promise = ctx.resume();
        spawn_local(async move {
            if let Ok(promise) = resume_promise {
                let _ = JsFuture::from(promise).await;
            }
            if !cancelled.get() {
                start_time.set(ctx.current_time());
                let _ = source.start();
            }
        });

        Ok(())
    }

    pub fn stop(&mut self) {
        self.cancelled.set(true);
        if let Some(source) = self.source.take() {
            let _ = source.stop();
            let _ = source.disconnect();
        }
    }

    pub fn is_playing(&self) -> bool {
        self.source.is_some() && self.position() < self.length
    }

    pub fn position(&self) -> usize {
        if let (Some(ctx), Some(_)) = (&self.ctx, &self.source) {
            let elapsed = (ctx.current_time() - self.start_time.get()).max(0.0);
            let pos = (elapsed * self.sample_rate as f64) as usize;
            pos.min(self.length)
        } else {
            0
        }
    }

    pub fn has_stream(&self) -> bool {
        self.source.is_some()
    }
}
