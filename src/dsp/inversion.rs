use crate::dsp::Filter;

#[derive(Default)]
pub struct Inversion;

impl Filter for Inversion {
    fn name(&self) -> &str {
        "Inversion"
    }

    fn process(&mut self, samples: &mut [f32], _sample_rate: f32) {
        // Puisque `samples` est un tableau, il suffit de retourner entièrement le tableau
        samples.reverse();
    }

    fn params(&mut self) -> Vec<(&'static str, &mut f32, std::ops::RangeInclusive<f32>)> {
        return vec![];
    }
}
