use super::Mics;
use crate::body::Plate;
use crate::kernels::{self, BLOCK, BUSES, LANES, V};
use crate::math::{C, Rng};
use std::f64::consts::{PI, TAU};

const MODES: usize = 512;
const CHUNKS: usize = MODES / LANES;
const WIDTH: f64 = 1.4;
const LENGTH: f64 = 1.7;
const PLATE: f64 = 31.0;
const EDGE: f64 = 48.0;
const STEPS: usize = 1100;
const STEPS_PER_OCTAVE: f64 = 120.0;
const LOWEST: f64 = 25.0;
const TOGETHER: f64 = 260.0;
const EVENNESS: f64 = 0.82;
const BRIDGE: [(f64, f64); BUSES] = [(0.24, 0.24), (0.36, 0.44), (0.62, 0.68), (0.86, 0.86)];

#[derive(Clone, Copy, Default)]
struct Mode {
    m: f64,
    n: f64,
    freq: f64,
    level: f64,
}

pub struct Board {
    re: [V; CHUNKS],
    im: [V; CHUNKS],
    cr: [V; CHUNKS],
    ci: [V; CHUNKS],
    gin: [[V; BUSES]; CHUNKS],
    gout: [[V; 4]; CHUNKS],
    modes: Vec<Mode>,
    mics: Mics,
    pending: usize,
    voicing: [Vec<f32>; BUSES],
    give: [Vec<C>; BUSES],
}

impl Board {
    pub fn new(sample_rate: f32, mics: Mics) -> Self {
        let z = [V::default(); CHUNKS];
        let dt = 1.0 / sample_rate as f64;
        let mut rng = Rng::new(7331);
        let mut modes: Vec<Mode> = Vec::new();
        for m in 1..=48 {
            for n in 1..=60 {
                let (m, n) = (m as f64, n as f64);
                let plate = PLATE * ((m / WIDTH).powi(2) + (n / LENGTH).powi(2));
                let freq = plate.hypot(EDGE) * (1.0 + 0.025 * rng.bipolar());
                modes.push(Mode { m, n, freq, level: 0.0 });
            }
        }
        modes.sort_by(|a, b| a.freq.total_cmp(&b.freq));
        modes.truncate(MODES);
        modes.retain(|m| m.freq < 0.45 * sample_rate as f64);
        let mut board = Self {
            re: z,
            im: z,
            cr: z,
            ci: z,
            gin: [[V::default(); BUSES]; CHUNKS],
            gout: [[V::default(); 4]; CHUNKS],
            modes,
            mics,
            pending: 0,
            voicing: std::array::from_fn(|_| vec![1.0; STEPS]),
            give: std::array::from_fn(|_| vec![C(1.0, 0.0); STEPS]),
        };
        for k in 0..board.modes.len() {
            let mode = &mut board.modes[k];
            let f = mode.freq;
            let decay = 7.0 + 0.024 * PI * f;
            let g = (-decay * dt).exp();
            let (c, l) = (k / LANES, k % LANES);
            board.cr[c].0[l] = (g * (TAU * f * dt).cos()) as f32;
            board.ci[c].0[l] = (g * (TAU * f * dt).sin()) as f32;
            mode.level = TAU * f * dt * 0.6;
            for (j, (x, y)) in BRIDGE.iter().enumerate() {
                let shape = (mode.m * PI * x).sin() * (mode.n * PI * y).sin();
                board.gin[c][j].0[l] = shape as f32;
            }
        }
        while board.pending < board.modes.len() {
            board.step();
        }
        board.measure(dt);
        board
    }

    fn measure(&mut self, dt: f64) {
        let mut db = vec![[0.0f64; BUSES]; STEPS];
        let mut raw = vec![[C::default(); BUSES]; STEPS];
        for (i, row) in db.iter_mut().enumerate() {
            let f = LOWEST * 2.0f64.powf(i as f64 / STEPS_PER_OCTAVE);
            for (j, slot) in row.iter_mut().enumerate() {
                let mut sums = [C::default(); 2];
                for (k, mode) in self.modes.iter().enumerate() {
                    let (c, l) = (k / LANES, k % LANES);
                    let decay = 7.0 + 0.024 * PI * mode.freq;
                    let input = C(self.gin[c][j].0[l] as f64, 0.0);
                    let h = input / C(decay * dt, TAU * (f - mode.freq) * dt);
                    for (side, sum) in sums.iter_mut().enumerate() {
                        let o = &self.gout[c];
                        *sum = *sum + h * C(o[side * 2].0[l] as f64, o[side * 2 + 1].0[l] as f64);
                    }
                }
                let power = sums[0].abs().powi(2) + sums[1].abs().powi(2);
                *slot = 10.0 * (power + 1.0e-12).log10();
                raw[i][j] = self.modes.iter().enumerate().fold(C::default(), |sum, (k, mode)| {
                    let shape = self.gin[k / LANES][j].0[k % LANES] as f64;
                    let decay = 7.0 + 0.024 * PI * mode.freq;
                    sum + C(shape * shape, 0.0) / C(decay, TAU * (f - mode.freq))
                });
            }
        }
        for j in 0..BUSES {
            for i in 0..STEPS {
                let reach = STEPS_PER_OCTAVE as usize;
                let (a, b) = (i.saturating_sub(reach), (i + reach).min(STEPS - 1));
                let mean = (a..=b)
                    .map(|q| db[q].iter().sum::<f64>() / BUSES as f64)
                    .sum::<f64>()
                    / (b - a + 1) as f64;
                let fix = ((mean - db[i][j]) * EVENNESS).clamp(-16.0, 13.0);
                self.voicing[j][i] = 10.0f64.powf(fix / 20.0) as f32;
                let level = (a..=b).map(|q| raw[q][j].0.max(1.0e-9).ln()).sum::<f64>() / (b - a + 1) as f64;
                self.give[j][i] = raw[i][j] * C((-level).exp(), 0.0);
            }
        }
    }

    pub fn give(&self, place: f64, freq: f64) -> C {
        let i = ((freq / LOWEST).log2() * STEPS_PER_OCTAVE).clamp(0.0, (STEPS - 1) as f64) as usize;
        let x = place * (BUSES - 1) as f64;
        let j = (x as usize).min(BUSES - 2);
        let t = x - j as f64;
        self.give[j][i] * C(1.0 - t, 0.0) + self.give[j + 1][i] * C(t, 0.0)
    }

    pub fn voicing(&self, place: f64, freq: f64) -> f64 {
        let at = ((freq / LOWEST).log2() * STEPS_PER_OCTAVE).clamp(0.0, STEPS as f64 - 1.001);
        let (i, u) = (at as usize, at.fract());
        let x = place * (BUSES - 1) as f64;
        let j = (x as usize).min(BUSES - 2);
        let t = x - j as f64;
        let read = |bus: usize| self.voicing[bus][i] as f64 * (1.0 - u) + self.voicing[bus][i + 1] as f64 * u;
        read(j) * (1.0 - t) + read(j + 1) * t
    }

    pub fn aim(&mut self, mics: Mics) {
        if mics != self.mics {
            self.mics = mics;
            self.pending = 0;
        }
    }

    pub fn step(&mut self) {
        let k = self.pending;
        if k >= self.modes.len() {
            return;
        }
        let mode = self.modes[k];
        let mics = self.mics;
        let mut heard = [C::default(); 2];
        for (side, slot) in heard.iter_mut().enumerate() {
            let offset = (side as f64 - 0.5) * mics.spacing as f64;
            let x = WIDTH * 0.5 + mics.across as f64 + offset;
            let y = LENGTH * 0.5 + mics.along as f64;
            let h = mics.height as f64;
            let centre = (mics.across as f64).hypot(mics.along as f64).hypot(h);
            let plate = Plate { width: WIDTH, length: LENGTH };
            let (re, im) = plate.radiate(mode.m, mode.n, mode.freq, [x, y, h], centre);
            let gain = mode.level * (centre + 0.5);
            *slot = C(re * gain, im * gain);
        }
        let share = 1.0 / (1.0 + (mode.freq / TOGETHER).powi(4));
        let sum = heard[0] + heard[1];
        let power = (heard[0].abs().powi(2) + heard[1].abs().powi(2)).sqrt();
        let centre = sum * C(power * 0.5f64.sqrt() / sum.abs().max(1.0e-12), 0.0);
        let (c, l) = (k / LANES, k % LANES);
        for (side, x) in heard.into_iter().enumerate() {
            let x = x * C(1.0 - share, 0.0) + centre * C(share, 0.0);
            self.gout[c][side * 2].0[l] = x.0 as f32;
            self.gout[c][side * 2 + 1].0[l] = x.1 as f32;
        }
        self.pending += 1;
    }

    pub fn reset(&mut self) {
        self.re.fill(V::default());
        self.im.fill(V::default());
    }

    pub fn render(&mut self, input: &[[f32; BLOCK]; BUSES], left: &mut [f32], right: &mut [f32]) {
        kernels::board(
            &mut self.re,
            &mut self.im,
            &self.cr,
            &self.ci,
            &self.gin,
            &self.gout,
            input,
            left,
            right,
        );
    }
}
