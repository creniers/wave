use std::{f32::consts::PI, ops::RangeInclusive};

use crate::dsp::Filter;

pub struct HighPass {
    pub cutoff: f32,
}

impl Filter for HighPass {
    fn name(&self) -> &str {
        "Passe-haut"
    }

    fn process(&mut self, samples: &mut [f32], sample_rate: f32) {
        let a = 1.0 - (-2. * PI * self.cutoff / sample_rate).exp();
        let mut y = 0.0;
        for sample in samples.iter_mut() {
            y = y + a * (*sample - y);
            *sample -= y
        }
    }

    fn params(&mut self) -> Vec<(&'static str, &mut f32, RangeInclusive<f32>)> {
        vec![("Cutoff", &mut self.cutoff, 20.0..=5_000.0)]
    }
}

impl Default for HighPass {
    fn default() -> Self {
        Self { cutoff: 1000. }
    }
}
