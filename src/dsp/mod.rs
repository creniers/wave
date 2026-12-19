use std::ops::RangeInclusive;

pub mod distorsion;
pub mod echo;
pub mod gain;
pub mod highpass;
pub mod inversion;
pub mod lowpass;
pub mod waves;

pub trait Filter {
    fn name(&self) -> &str;
    fn process(&mut self, samples: &mut [f32], sample_rate: f32);
    fn params(&mut self) -> Vec<(&'static str, &mut f32, RangeInclusive<f32>)>;
}
