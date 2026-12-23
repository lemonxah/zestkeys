use crate::math::{Rng, curve};
use std::f64::consts::TAU;

const MODES: usize = 56;
const LOWEST: f64 = 58.0;
const HIGHEST: f64 = 3600.0;
const FELT: f64 = 1300.0;
const LEVEL: [(f64, f64); 4] = [(58.0, -10.0), (160.0, -8.0), (400.0, -3.0), (1000.0, 0.0)];
const QUIET: f32 = 1.0e-7;

pub struct Case {
    re: [f32; MODES],
    im: [f32; MODES],
    turn: [[f32; 2]; MODES],
    gain: [f32; MODES],
    shape: [f32; MODES],
    heard: [[f32; 2]; MODES],
    hit: [f32; MODES],
    blow: f32,
    push: [f32; 3],
    soften: f32,
    noise: Rng,
    loud: bool,
}

impl Case {
    pub fn new(sample_rate: f32) -> Self {
        let dt = 1.0 / sample_rate as f64;
        let mut rng = Rng::new(4242);
        let mut case = Self {
            re: [0.0; MODES],
            im: [0.0; MODES],
            turn: [[0.0; 2]; MODES],
            gain: [0.0; MODES],
            shape: [0.0; MODES],
            heard: [[0.0; 2]; MODES],
            hit: [0.0; MODES],
            blow: 0.0,
            push: [0.0; 3],
            soften: (1.0 - (-TAU * FELT * dt).exp()) as f32,
            noise: Rng::new(977),
            loud: false,
        };
        let level = LEVEL.map(|(f, db)| (f.ln(), db));
        for i in 0..MODES {
            let along = (i as f64 + 0.5 + 0.45 * rng.bipolar()) / MODES as f64;
            let freq = LOWEST * (HIGHEST / LOWEST).powf(along);
            let fall = 6.9078 / (0.30 * (freq / 100.0).powf(-0.45));
            let g = (-fall * dt).exp();
            case.turn[i] = [(g * (TAU * freq * dt).cos()) as f32, (g * (TAU * freq * dt).sin()) as f32];
            let sign = if rng.bipolar() < 0.0 { -1.0 } else { 1.0 };
            case.gain[i] = (sign * 10.0f64.powf(curve(&level, freq.ln()) / 20.0)) as f32;
            case.shape[i] = (1.5 + 3.0 * (rng.bipolar() + 1.0)) as f32;
            let lean = (0.7 * rng.bipolar() * (freq / 400.0).min(1.0)) as f32;
            case.heard[i] = [(0.5 * (1.0 + lean)).sqrt(), (0.5 * (1.0 - lean)).sqrt()];
        }
        case
    }

    pub fn reset(&mut self) {
        self.re = [0.0; MODES];
        self.im = [0.0; MODES];
        self.push = [0.0; 3];
        self.blow = 0.0;
        self.loud = false;
    }

    pub fn strike(&mut self, place: f32, blow: f32) {
        let top = ((place - 0.6) / 0.3).clamp(0.0, 1.0);
        let blow = blow * 10.0f32.powf(top * 5.0 / 20.0);
        for (hit, shape) in self.hit.iter_mut().zip(&self.shape) {
            let here = 0.55 + 0.45 * (shape * place * std::f32::consts::PI).cos();
            *hit = here * (1.0 + 0.25 * self.noise.bipolar() as f32);
        }
        self.blow += blow;
        self.loud = true;
    }

    pub fn render(&mut self, level: f32, left: &mut [f32], right: &mut [f32]) {
        if !self.loud {
            return;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let mut x = std::mem::take(&mut self.blow) / self.soften;
            for z in &mut self.push {
                *z += self.soften * (x - *z);
                x = *z;
            }
            let x = x * self.soften;
            let mut sum = [0.0f32; 2];
            for i in 0..MODES {
                let [c, s] = self.turn[i];
                let re = self.re[i] * c - self.im[i] * s + x * self.gain[i] * self.hit[i];
                let im = self.re[i] * s + self.im[i] * c;
                self.re[i] = re;
                self.im[i] = im;
                sum[0] += im * self.heard[i][0];
                sum[1] += im * self.heard[i][1];
            }
            *l += sum[0] * level;
            *r += sum[1] * level;
        }
        let still = self.push.iter().all(|z| z.abs() < QUIET);
        self.loud = !still || self.re.iter().zip(&self.im).any(|(a, b)| a.abs().max(b.abs()) > QUIET);
        if !self.loud {
            self.reset();
        }
    }
}
