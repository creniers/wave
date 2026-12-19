use std::ops::RangeInclusive;

use crate::dsp::Filter;

pub struct Gain {
    pub factor: f32,
}

impl Filter for Gain {
    fn name(&self) -> &str {
        "Gain"
    }

    fn process(&mut self, samples: &mut [f32], _sample_rate: f32) {
        for sample in samples {
            // on multiplie simplement par un facteur de gain
            *sample *= self.factor;
        }
    }

    fn params(&mut self) -> Vec<(&'static str, &mut f32, RangeInclusive<f32>)> {
        vec![("Facteur", &mut self.factor, 0.0..=2.0)]
    }
}

impl Default for Gain {
    fn default() -> Self {
        Self { factor: 0.5 }
    }
}
