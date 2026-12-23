use crate::math::Rng;
use std::f32::consts::TAU;

const BANDS: usize = 6;
const CENTRE: [f32; BANDS] = [70.0, 190.0, 480.0, 1250.0, 3100.0, 7000.0];
const DECAY: [f32; BANDS] = [1.0, 0.8, 0.55, 0.6, 0.7, 0.5];
const MIDDLE_DB: [f32; BANDS] = [-38.41, 14.82, 18.26, 10.51, -55.57, -5.81];
const TREBLE_DB: [f32; BANDS] = [13.59, 23.70, 27.04, 26.72, -64.77, -51.68];
const STAGES: usize = 3;
const WOOD: f32 = 1700.0;
const RISE: f32 = 0.0015;

#[derive(Clone, Copy, Default)]
struct Band {
    b: f32,
    a1: f32,
    a2: f32,
    fall: f32,
    amount: f32,
    heard: f32,
    past: [[[f32; 2]; STAGES]; 2],
}

pub struct Case {
    bands: [Band; BANDS],
    rise: f32,
    noise: Rng,
    loud: bool,
    density: f32,
    soften: f32,
    dull: [[f32; 2]; 2],
}

impl Case {
    pub fn new(sample_rate: f32) -> Self {
        let bands = std::array::from_fn(|i| {
            let w = TAU * CENTRE[i] / sample_rate;
            let alpha = w.sin() * 1.1;
            Band {
                b: alpha / (1.0 + alpha),
                a1: -2.0 * w.cos() / (1.0 + alpha),
                a2: (1.0 - alpha) / (1.0 + alpha),
                fall: (-6.9078 / (DECAY[i] * sample_rate)).exp(),
                ..Band::default()
            }
        });
        Self {
            bands,
            rise: 1.0 - (-1.0 / (RISE * sample_rate)).exp(),
            noise: Rng::new(4242),
            loud: false,
            density: (sample_rate / 48_000.0).sqrt(),
            soften: 1.0 - (-TAU * WOOD / sample_rate).exp(),
            dull: [[0.0; 2]; 2],
        }
    }

    pub fn reset(&mut self) {
        for b in &mut self.bands {
            (b.amount, b.heard, b.past) = (0.0, 0.0, [[[0.0; 2]; STAGES]; 2]);
        }
        self.dull = [[0.0; 2]; 2];
        self.loud = false;
    }

    pub fn strike(&mut self, place: f32, blow: f32) {
        let top = ((place - 0.76) / 0.1).clamp(0.0, 1.0);
        for (i, b) in self.bands.iter_mut().enumerate() {
            let db = MIDDLE_DB[i] + (TREBLE_DB[i] - MIDDLE_DB[i]) * top;
            b.amount = b.amount.hypot(10.0f32.powf(db / 20.0) * blow);
        }
        self.loud = true;
    }

    pub fn render(&mut self, level: f32, left: &mut [f32], right: &mut [f32]) {
        if !self.loud {
            return;
        }
        let level = level * self.density;
        for (l, r) in left.iter_mut().zip(right) {
            let x = [self.noise.bipolar() as f32, self.noise.bipolar() as f32];
            let mut sum = [0.0f32; 2];
            for b in &mut self.bands {
                b.amount *= b.fall;
                b.heard += self.rise * (b.amount - b.heard);
                for (side, stages) in b.past.iter_mut().enumerate() {
                    let mut y = x[side];
                    for z in stages {
                        let input = y;
                        y = b.b * input + z[0];
                        z[0] = z[1] - b.a1 * y;
                        z[1] = -b.b * input - b.a2 * y;
                    }
                    sum[side] += y * b.heard;
                }
            }
            for (x, z) in sum.iter_mut().zip(&mut self.dull) {
                z[0] += self.soften * (*x - z[0]);
                z[1] += self.soften * (z[0] - z[1]);
                *x = z[1];
            }
            *l += (sum[0] * 0.8 + sum[1] * 0.2) * level;
            *r += (sum[1] * 0.8 + sum[0] * 0.2) * level;
        }
        self.loud = self.bands.iter().any(|b| b.amount.max(b.heard) > 1.0e-7);
        if !self.loud {
            self.reset();
        }
    }
}
