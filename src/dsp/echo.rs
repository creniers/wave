use crate::dsp::Filter;

pub struct Echo {
    delay: f32, // délai en secondes
    decay: f32, // facteur de réduction de l'écho
}

impl Filter for Echo {
    fn name(&self) -> &str {
        "Écho"
    }

    fn process(&mut self, samples: &mut [f32], sample_rate: f32) {
        let d = (self.delay * sample_rate) as usize;
        for i in d..samples.len() {
            // on réémet le son d'il y a `d` frames, amorties par la réduction
            samples[i] = samples[i] * self.decay + samples[i - d as usize] * (1.0 - self.decay);
        }
    }

    fn params(&mut self) -> Vec<(&'static str, &mut f32, std::ops::RangeInclusive<f32>)> {
        vec![
            ("Délai", &mut self.delay, 0.05..=1.0),
            ("Réduction", &mut self.decay, 0.0..=0.9),
        ]
    }
}

impl Default for Echo {
    fn default() -> Self {
        Self {
            delay: 0.2,
            decay: 0.5,
        }
    }
}
