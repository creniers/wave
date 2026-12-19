use std::ops::RangeInclusive;

use crate::dsp::Filter;

pub struct Distorsion {
    pub drive: f32,
}

impl Filter for Distorsion {
    fn name(&self) -> &str {
        "Distorsion"
    }

    fn process(&mut self, samples: &mut [f32], _sample_rate: f32) {
        for sample in samples {
            // calcul : s = tanh(s * drive)
            *sample = (*sample * self.drive).tanh()
        }
    }

    fn params(&mut self) -> Vec<(&'static str, &mut f32, RangeInclusive<f32>)> {
        vec![("Drive", &mut self.drive, 1.0..=20.0)]
    }
}

impl Default for Distorsion {
    fn default() -> Self {
        Self { drive: 1. }
    }
}
