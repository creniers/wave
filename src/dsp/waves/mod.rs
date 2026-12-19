use std::f32::consts::PI;

// besoin de PartialEq pour pouvoir les mettres dans des listes
#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Sine,
    Square,
    Saw,
    Triangle,
}

impl Shape {
    pub const ALL: [Shape; 4] = [Shape::Sine, Shape::Square, Shape::Saw, Shape::Triangle];

    pub fn name(&self) -> &str {
        match self {
            Shape::Sine => "Sine",
            Shape::Square => "Square",
            Shape::Saw => "Saw",
            Shape::Triangle => "Triangle",
        }
    }

    pub fn value(&self, phase: f32) -> f32 {
        match self {
            Shape::Sine => (2.0 * PI * phase).sin(),
            Shape::Square => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            Shape::Saw => 2.0 * phase - 1.0,
            Shape::Triangle => (phase - 0.5).abs(),
        }
    }
}

pub fn render(waves: &[Wave], sample_rate: u32, duration: f32) -> Vec<f32> {
    let sample_count = (duration * sample_rate as f32) as usize;
    let total = waves.iter().map(|w| w.amplitude).sum::<f32>().max(1.0);

    (0..sample_count)
        .map(|sample| {
            waves
                .iter()
                .map(|wave| {
                    let phase = (sample as f32 * wave.freq / sample_rate as f32).fract();
                    wave.amplitude * wave.shape.value(phase)
                })
                .sum::<f32>()
                / total
        })
        .collect()
}

#[derive(Clone)]
pub struct Wave {
    pub shape: Shape,
    pub freq: f32,
    pub amplitude: f32,
}
