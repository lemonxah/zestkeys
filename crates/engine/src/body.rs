use crate::kernels::{self, BLOCK, BUSES, LANES, V};
use crate::math::{C, Rng, curve};
use std::f64::consts::{PI, TAU};

const GRID: usize = 44;
const SOUND: f64 = 343.0;
const MODES: usize = 256;
const CHUNKS: usize = MODES / LANES;

pub struct Plate {
    pub width: f64,
    pub length: f64,
}

impl Plate {
    pub fn radiate(&self, m: f64, n: f64, freq: f64, mic: [f64; 3], centre: f64) -> (f64, f64) {
        let mut sx = [0.0f64; GRID];
        let mut sy = [0.0f64; GRID];
        for i in 0..GRID {
            let t = PI * (i as f64 + 0.5) / GRID as f64;
            sx[i] = (m * t).sin();
            sy[i] = (n * t).sin();
        }
        let wave = TAU * freq / SOUND;
        let area = self.width * self.length / (GRID * GRID) as f64;
        let (mut re, mut im) = (0.0, 0.0);
        for (j, b) in sy.iter().enumerate() {
            let dy = mic[1] - self.length * (j as f64 + 0.5) / GRID as f64;
            for (i, a) in sx.iter().enumerate() {
                let dx = mic[0] - self.width * (i as f64 + 0.5) / GRID as f64;
                let r = (dx * dx + dy * dy + mic[2] * mic[2]).sqrt();
                let (s, c) = (wave * (r - centre)).sin_cos();
                let v = a * b / r;
                re += v * c;
                im -= v * s;
            }
        }
        (re * area, im * area)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Shape {
    pub width: f64,
    pub length: f64,
    pub stiffness: f64,
    pub edge: f64,
    pub drag: f64,
    pub loss: f64,
    pub bridge: (f64, f64),
    pub air: f64,
    pub air_level: f64,
    pub distance: f64,
    pub curve: &'static [(f64, f64)],
    pub around: &'static [f64],
    pub passes: usize,
    pub most: Option<f64>,
}

pub struct Body {
    re: [V; CHUNKS],
    im: [V; CHUNKS],
    cr: [V; CHUNKS],
    ci: [V; CHUNKS],
    gin: [[V; BUSES]; CHUNKS],
    gout: [[V; 4]; CHUNKS],
}

impl Body {
    pub fn new(sample_rate: f32, shape: Shape, seed: u64) -> Self {
        let z = [V::default(); CHUNKS];
        let mut body = Self {
            re: z,
            im: z,
            cr: z,
            ci: z,
            gin: [[V::default(); BUSES]; CHUNKS],
            gout: [[V::default(); 4]; CHUNKS],
        };
        let mut rng = Rng::new(seed);
        let mut modes = Vec::new();
        for m in 1..=28 {
            for n in 1..=36 {
                let (m, n) = (m as f64, n as f64);
                let f = shape.stiffness * ((m / shape.width).powi(2) + (n / shape.length).powi(2));
                modes.push((f.hypot(shape.edge) * (1.0 + 0.05 * rng.bipolar()), m, n));
            }
        }
        modes.sort_by(|a, b| a.0.total_cmp(&b.0));
        modes.retain(|m| m.0 < (0.45 * sample_rate as f64).min(9_000.0));
        modes.truncate(MODES - 1);
        let first = modes.first().map_or(200.0, |m| m.0);
        modes.push((shape.air, 0.0, 0.0));
        let plate = Plate { width: shape.width, length: shape.length };
        let dt = 1.0 / sample_rate as f64;
        let (mut freqs, mut decays) = (Vec::new(), Vec::new());
        for (k, (f, m, n)) in modes.into_iter().enumerate() {
            let (c, l) = (k / LANES, k % LANES);
            let air = m == 0.0;
            let decay = shape.drag * if air { 1.4 } else { 1.0 } + shape.loss * PI * f;
            let g = (-decay * dt).exp();
            body.cr[c].0[l] = (g * (TAU * f * dt).cos()) as f32;
            body.ci[c].0[l] = (g * (TAU * f * dt).sin()) as f32;
            let (sm, sn, sf) = if air { (1.0, 1.0, first) } else { (m, n, f) };
            let (x, y) = shape.bridge;
            let drive = (sm * PI * x).sin() * (sn * PI * y).sin();
            let level = TAU * sf * dt * if air { -shape.air_level } else { 1.0 };
            body.gin[c][0].0[l] = (drive * level) as f32;
            for side in 0..2 {
                let offset = (side as f64 - 0.5) * (0.35 + 0.5 * shape.distance);
                let mic = [shape.width * 0.5 + offset, shape.length * 0.55, shape.distance];
                let centre = offset.hypot(shape.distance);
                let (re, im) = plate.radiate(sm, sn, f, mic, centre);
                let near = (centre + 0.25) / (shape.width * shape.length);
                body.gout[c][side * 2].0[l] = (re * near) as f32;
                body.gout[c][side * 2 + 1].0[l] = (im * near) as f32;
            }
            freqs.push(f);
            decays.push(decay);
        }
        for _ in 0..shape.passes {
            body.match_curve(&freqs, &decays, dt, &shape, shape.around, None);
        }
        if let Some(most) = shape.most {
            for _ in 0..6 {
                body.match_curve(&freqs, &decays, dt, &shape, &[0.997, 1.003], Some(most));
            }
        }
        body
    }

    fn match_curve(&mut self, freqs: &[f64], decays: &[f64], dt: f64, shape: &Shape, around: &[f64], most: Option<f64>) {
        let points: Vec<(f64, f64)> = shape.curve.iter().map(|(f, db)| (f.log2(), *db)).collect();
        let fixes: Vec<f64> = freqs
            .iter()
            .map(|f| {
                let mut power = 1.0e-12;
                for shift in around {
                    let at = f * shift;
                    let mut sums = [C::default(); 2];
                    for (k, own) in freqs.iter().enumerate() {
                        let (c, l) = (k / LANES, k % LANES);
                        let h = C(self.gin[c][0].0[l] as f64, 0.0)
                            / C(decays[k] * dt, TAU * (at - own) * dt);
                        let o = &self.gout[c];
                        for (side, sum) in sums.iter_mut().enumerate() {
                            *sum = *sum + h * C(o[side * 2].0[l] as f64, o[side * 2 + 1].0[l] as f64);
                        }
                    }
                    power += (sums[0].abs().powi(2) + sums[1].abs().powi(2)) / (2 * around.len()) as f64;
                }
                let want = curve(&points, f.log2());
                let gap = want - 10.0 * power.log10();
                let gap = most.map_or(gap, |most| (gap + most).min(0.0));
                10.0f64.powf((gap * 0.6).clamp(-60.0, 60.0) / 20.0)
            })
            .collect();
        for (k, fix) in fixes.iter().enumerate() {
            self.gin[k / LANES][0].0[k % LANES] *= *fix as f32;
        }
    }

    pub fn reset(&mut self) {
        self.re.fill(V::default());
        self.im.fill(V::default());
    }

    pub fn render(&mut self, input: &[f32], left: &mut [f32], right: &mut [f32]) {
        let mut buses = [[0.0; BLOCK]; BUSES];
        buses[0][..input.len()].copy_from_slice(input);
        kernels::board(
            &mut self.re,
            &mut self.im,
            &self.cr,
            &self.ci,
            &self.gin,
            &self.gout,
            &buses,
            left,
            right,
        );
    }
}
