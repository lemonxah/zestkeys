use super::Settings;
use super::board::Board;
use super::tone;
use crate::kernels::{self, BLOCK, BUSES, HALO, Halo, LANES, V};
use crate::math::{C, Rng, curve, log_curve};
use std::f64::consts::{PI, TAU};

const MAX_PARTIALS: usize = 120;
const MAX_CHUNKS: usize = MAX_PARTIALS * 4 / LANES + 1;
const SYMPATHETIC_PARTIALS: usize = 24;
const DUPLEX_LOSS: f64 = 12.0;
const FIRST_DUPLEX: usize = 51;
const CONTACT_RATE: f32 = 384_000.0;
const LAST_DAMPED_KEY: usize = 89;
const UNEVEN: [(f64, f64); 4] = [(41.0, 0.45), (50.0, 0.25), (62.0, 0.22), (78.0, 0.6)];
const AIR: f64 = 0.15;
const MEZZO: f32 = 2.1;
const GIVE: f64 = 0.38;
const ALONG: usize = 5;
const PULL: [(f64, f64); 4] = [(21.0, 1.0), (40.0, 0.8), (52.0, 0.4), (66.0, 0.0)];
const STIFF: f32 = 0.35;
const LINGER: [(f64, f64); 2] = [(52.0, 1.0), (66.0, 0.2)];
const LATE: [(f64, f64); 2] = [(57.0, 0.0), (66.0, 0.8)];
const BUILD: [(f64, f64); 3] = [(66.0, 250.0), (84.0, 500.0), (108.0, 2200.0)];
const SILENCE: f32 = 1.0e-11;

pub fn stiffness(midi: f64, size: f64) -> f64 {
    (0.7 * (0.7 - size) * 2.0).exp() * log_curve(&tone::STIFFNESS, midi)
}

fn across(freq: f64) -> f64 {
    (0.62 * (freq / 100.0).powf(-0.25)).min(0.85)
}

fn partial_ratio(n: f64, b: f64) -> f64 {
    n * ((1.0 + n * n * b) / (1.0 + b)).sqrt()
}

fn octave_stretch(midi: f64, size: f64) -> f64 {
    let low = stiffness(midi - 6.0, size);
    let high = stiffness(midi + 6.0, size);
    let two_one = partial_ratio(2.0, low) / 2.0;
    let four_two = partial_ratio(4.0, low) / (2.0 * partial_ratio(2.0, high));
    let t = ((midi - 48.0) / 24.0).clamp(0.0, 1.0);
    (four_two.ln() * (1.0 - t) + two_one.ln() * t).max(0.0)
}

pub fn fundamental(midi: usize, a4: f64, size: f64) -> f64 {
    let mut stretch = 0.0;
    if midi > 69 {
        for m in 69..midi {
            stretch += octave_stretch(m as f64 + 0.5, size) / 12.0;
        }
    } else {
        for m in midi..69 {
            stretch -= octave_stretch(m as f64 + 0.5, size) / 12.0;
        }
    }
    let cents = curve(&tone::STRETCH, midi as f64) + stretch * 1200.0 / 2.0f64.ln();
    let cents = if cents > 15.0 { 15.0 + 16.0 * ((cents - 15.0) / 16.0).tanh() } else { cents };
    a4 * 2.0f64.powf((midi as f64 - 69.0) / 12.0 + cents / 1200.0)
}

struct Hammer {
    active: bool,
    x: f32,
    v: f32,
    speed: f32,
    last: f32,
    y: f32,
    age: u32,
    soft: bool,
}

pub struct Voice {
    midi: usize,
    chunks: usize,
    re: [V; MAX_CHUNKS],
    im: [V; MAX_CHUNKS],
    base_r: [V; MAX_CHUNKS],
    base_i: [V; MAX_CHUNKS],
    rot_r: [V; MAX_CHUNKS],
    rot_i: [V; MAX_CHUNKS],
    fine_r: [V; MAX_CHUNKS],
    fine_i: [V; MAX_CHUNKS],
    kick_r: [[V; MAX_CHUNKS]; 2],
    kick_i: [[V; MAX_CHUNKS]; 2],
    shape: [[V; MAX_CHUNKS]; 2],
    rate: [V; MAX_CHUNKS],
    s_base_r: [V; HALO],
    s_base_i: [V; HALO],
    s_rate: [V; HALO],
    hammer: Hammer,
    hammer_mass: f32,
    felt_k: f32,
    felt_p: f32,
    substeps: u32,
    fine_dt: f32,
    dt: f32,
    damper: f32,
    applied: f32,
    ringing: bool,
    pub level: f32,
    pub gain: f32,
    pub own: [f32; BLOCK],
    long: [[f32; 2]; ALONG],
    long_rot: [[f32; 2]; ALONG],
    long_gain: [f32; ALONG],
    pull: f32,
    slack: [f32; 2],
    slack_rate: f32,
    under: [f32; 2],
    under_rate: f32,
    thud: f32,
    dull: f32,
    soft_knock: [f32; 2],
}

fn set(bank: &mut [V], k: usize, x: f64) {
    bank[k / LANES].0[k % LANES] = x as f32;
}

struct Unison {
    poles: [C; 3],
    full: [C; 3],
    soft: [C; 3],
    count: usize,
}

fn unison(detune: &[f64; 3], hits: &[f64; 3], strings: usize, loss: f64, bridge: C) -> Unison {
    let mut spread = 1.0;
    loop {
        let d: [C; 3] = std::array::from_fn(|i| C(-loss, detune[i] * spread));
        let product = |s: C, skip: usize| {
            (0..strings)
                .filter(|i| *i != skip)
                .fold(C(1.0, 0.0), |p, i| p * (s - d[i]))
        };
        let poly = |s: C| {
            (0..strings).fold(product(s, usize::MAX), |p, j| p + bridge * product(s, j))
        };
        let scale = loss + bridge.abs() * 3.0 + detune[0].abs() * spread;
        let mut roots: [C; 3] = [
            C(-loss - 0.4 * scale, 0.9 * scale),
            C(-loss + 0.35 * scale, -0.6 * scale),
            C(-loss - 1.1 * scale, -0.2 * scale),
        ];
        for _ in 0..60 {
            let mut change = 0.0;
            for i in 0..strings {
                let q = (0..strings)
                    .filter(|j| *j != i)
                    .fold(C(1.0, 0.0), |p, j| p * (roots[i] - roots[j]));
                let step = poly(roots[i]) / q;
                roots[i] = roots[i] - step;
                change += step.abs();
            }
            if change < 1.0e-12 * scale {
                break;
            }
        }
        let mut gap = f64::MAX;
        for i in 0..strings {
            for j in 0..i {
                gap = gap.min((roots[i] - roots[j]).abs());
            }
        }
        if strings > 1 && gap < 0.01 * scale && spread < 4.0 {
            spread *= 1.13;
            continue;
        }
        let struck = if strings > 1 { strings - 1 } else { 1 };
        let residue = |k: usize, hit: usize| {
            let numerator = (0..hit).fold(C(0.0, 0.0), |p, j| p + C(hits[j], 0.0) * product(roots[k], j));
            let slope = (0..strings)
                .filter(|j| *j != k)
                .fold(C(1.0, 0.0), |p, j| p * (roots[k] - roots[j]));
            numerator / slope
        };
        return Unison {
            poles: roots,
            full: std::array::from_fn(|k| if k < strings { residue(k, strings) } else { C::default() }),
            soft: std::array::from_fn(|k| if k < strings { residue(k, struck) } else { C::default() }),
            count: strings,
        };
    }
}

fn planes(loss: f64, bridge: f64, sway: f64) -> Unison {
    let share = tone::SIDEWAYS;
    let weights = [C(1.0 - share, 0.0), C(share, 0.0), C::default()];
    Unison {
        poles: [C(-loss - bridge, 0.0), C(-loss, sway + 0.4), C::default()],
        full: weights,
        soft: weights,
        count: 2,
    }
}

impl Voice {
    pub fn new(midi: usize) -> Self {
        let z = [V::default(); MAX_CHUNKS];
        let s = [V::default(); HALO];
        Self {
            midi,
            chunks: 0,
            re: z,
            im: z,
            base_r: z,
            base_i: z,
            rot_r: z,
            rot_i: z,
            fine_r: z,
            fine_i: z,
            kick_r: [z; 2],
            kick_i: [z; 2],
            shape: [z; 2],
            rate: z,
            s_base_r: s,
            s_base_i: s,
            s_rate: s,
            hammer: Hammer {
                active: false,
                x: 0.0,
                v: 0.0,
                speed: 1.0,
                last: 0.0,
                y: 0.0,
                age: 0,
                soft: false,
            },
            hammer_mass: 0.003,
            felt_k: 1.0e9,
            felt_p: 2.5,
            substeps: 8,
            fine_dt: 1.0 / CONTACT_RATE,
            dt: 1.0 / 48_000.0,
            damper: 1.0,
            applied: -1.0,
            ringing: false,
            level: 0.0,
            gain: 1.0,
            own: [0.0; BLOCK],
            long: [[0.0; 2]; ALONG],
            long_rot: [[0.0; 2]; ALONG],
            long_gain: [0.0; ALONG],
            pull: 0.0,
            slack: [0.0; 2],
            slack_rate: 0.0,
            under: [0.0; 2],
            under_rate: 0.0,
            thud: 0.1,
            dull: 0.3,
            soft_knock: [0.0; 2],
        }
    }

    pub fn reset(&mut self) {
        self.re.fill(V::default());
        self.im.fill(V::default());
        self.long = [[0.0; 2]; ALONG];
        self.slack = [0.0; 2];
        self.under = [0.0; 2];
        self.soft_knock = [0.0; 2];
        self.hammer.active = false;
        self.ringing = false;
        self.level = 0.0;
        self.damper = 1.0;
        self.own.fill(0.0);
    }

    pub fn has_damper(&self) -> bool {
        self.midi <= LAST_DAMPED_KEY
    }

    pub fn build(&mut self, cfg: &Settings, sample_rate: f32, board: &Board, halo: &mut Halo) {
        let m = self.midi as f64;
        let sr = sample_rate as f64;
        let dt = 1.0 / sr;
        let mut rng = Rng::new(self.midi as u64);
        let size = cfg.size as f64;
        let b = stiffness(m, size);
        let f1 = fundamental(self.midi, cfg.tuning as f64, size);
        let f0 = f1 / (1.0 + b).sqrt();
        let strings = match self.midi {
            0..=28 => 1,
            29..=40 => 2,
            _ => 3,
        };
        let mass = log_curve(
            &[(21.0, 0.11), (36.0, 0.035), (60.0, 3.93e-3), (96.0, 4.67e-4), (108.0, 2.6e-4)],
            m,
        );
        self.hammer_mass = log_curve(
            &[(21.0, 6.5e-3), (36.0, 4.9e-3), (60.0, 2.97e-3), (96.0, 2.2e-3), (108.0, 2.0e-3)],
            m,
        ) as f32;
        self.felt_k = log_curve(&tone::FELT, m) as f32;
        self.felt_p = curve(&tone::HARDENING, m) as f32;
        let position = (curve(&[(21.0, 0.125), (66.0, 0.12), (96.0, 0.07), (108.0, 0.06)], m)
            * cfg.strike as f64)
            .clamp(0.02, 0.5);
        let felt_width = curve(&[(21.0, 0.008), (60.0, 0.014), (108.0, 0.05)], m);
        let sustain = cfg.sustain as f64;
        let cents = curve(&[(41.0, 0.30), (54.0, 0.60), (66.0, 0.75), (84.0, 0.90)], m) * (cfg.detune as f64).max(0.05);
        let spread = [
            -0.5 + 0.2 * rng.bipolar(),
            1.1 + 0.2 * rng.bipolar(),
            0.2 * rng.bipolar(),
        ];
        let uneven = curve(&UNEVEN, m);
        let mut hits: [f64; 3] = std::array::from_fn(|i| 1.0 + uneven * [0.8, -1.0, 0.5][i] * (1.0 + 0.4 * rng.bipolar()));
        let mean = hits[..strings].iter().sum::<f64>() / strings as f64;
        for h in &mut hits {
            *h /= mean;
        }
        let damping = log_curve(&[(21.0, 11.0), (40.0, 26.0), (60.0, 36.0), (89.0, 30.0)], m);
        let linger = curve(&LINGER, m);
        let air = AIR * 6.0f64.powf(-cfg.brightness as f64);
        let late = curve(&LATE, m);
        let build = log_curve(&BUILD, m);
        let limit = (0.45 * sr).min(16_000.0);
        let impedance = 2.0 * mass * f0;

        self.dt = dt as f32;
        self.thud = curve(&tone::KNOCK, m) as f32;
        self.dull = 1.0 - (-TAU * tone::KNOCK_TONE * dt).exp() as f32;
        self.substeps = (CONTACT_RATE / sample_rate).ceil().max(1.0) as u32;
        let fine = dt / self.substeps as f64;
        self.fine_dt = fine as f32;

        for bank in [
            &mut self.base_r,
            &mut self.base_i,
            &mut self.fine_r,
            &mut self.fine_i,
            &mut self.rate,
        ]
        .into_iter()
        .chain(&mut self.kick_r)
        .chain(&mut self.kick_i)
        .chain(&mut self.shape)
        {
            bank.fill(V::default());
        }
        self.s_base_r.fill(V::default());
        self.s_base_i.fill(V::default());
        self.s_rate.fill(V::default());
        for bank in [&mut halo.reach, &mut halo.back, &mut halo.shared, &mut halo.local] {
            bank.fill(V::default());
        }
        let place = (m - 21.0) / 87.0 * (BUSES - 1) as f64;
        halo.bus = (place as usize).min(BUSES - 2);
        halo.lean = (place - halo.bus as f64) as f32;

        let struck = [strings as f64, (strings.max(2) - 1) as f64];
        let mut k = 0;
        for p in 1..=MAX_PARTIALS {
            let n = p as f64;
            let freq = n * f0 * (1.0 + b * n * n).sqrt();
            if freq > limit {
                break;
            }
            let omega = TAU * freq;
            let loss = tone::at(&tone::LOSS, m, freq).exp().max(0.15 + air * (freq / 1000.0).powi(2)) / sustain;
            let give = board.give((m - 21.0) / 87.0, freq);
            let lively = give.0.clamp(0.45, 2.2).powf(GIVE);
            let mobility = tone::at(&tone::BRIDGE, m, freq).exp() * lively / sustain;
            let detune: [f64; 3] =
                std::array::from_fn(|i| omega * cents * spread[i] * 2.0f64.ln() / 1200.0);
            let sway = mobility * (GIVE * give.1 / give.0.max(0.25)).clamp(-0.8, 0.8);
            let u = if strings > 1 {
                unison(&detune, &hits, strings, loss, C(mobility, sway))
            } else {
                planes(loss, 2.0 * mobility, sway)
            };
            let width = (n * felt_width).powi(2);
            let phi = (n * PI * position).sin() * (-1.6 * width).exp();
            let sign = if p % 2 == 0 { 1.0 } else { -1.0 };
            let force = impedance * omega * sign * board.voicing((m - 21.0) / 87.0, freq)
                * 10.0f64.powf(tone::at(&tone::LEVEL, m, freq) / 20.0);
            let damper_shape = 0.4 + 0.6 * (n * PI * 0.13).sin().powi(2);
            let rate = damping * damper_shape * (1.0 + 0.06 * n).min(3.0);
            let slow = (0..u.count).max_by(|i, j| u.poles[*i].0.total_cmp(&u.poles[*j].0)).unwrap_or(0);
            for q in 0..u.count {
                let grip = if q == slow { linger } else { 1.0 };
                let decay = u.poles[q].0;
                let w = omega + u.poles[q].1;
                let g = (decay * dt).exp();
                set(&mut self.base_r, k, g * (w * dt).cos());
                set(&mut self.base_i, k, g * (w * dt).sin());
                let gf = (decay * fine).exp();
                set(&mut self.fine_r, k, gf * (w * fine).cos());
                set(&mut self.fine_i, k, gf * (w * fine).sin());
                let drive = force * 2.0 * phi / (mass * omega);
                set(&mut self.kick_r[0], k, drive * u.full[q].0);
                set(&mut self.kick_i[0], k, drive * u.full[q].1);
                set(&mut self.kick_r[1], k, drive * u.soft[q].0);
                set(&mut self.kick_i[1], k, drive * u.soft[q].1);
                set(&mut self.shape[0], k, phi / (force * struck[0]));
                set(&mut self.shape[1], k, phi / (force * struck[1]));
                set(&mut self.rate, k, rate * grip * dt);
                k += 1;
            }
            if late > 0.0 {
                let sum = |bank: &[C; 3]| bank[..u.count].iter().fold(C::default(), |s, x| s + *x);
                let (full, soft) = (sum(&u.full), sum(&u.soft));
                let decay = -loss - build;
                let g = (decay * dt).exp();
                set(&mut self.base_r, k, g * (omega * dt).cos());
                set(&mut self.base_i, k, g * (omega * dt).sin());
                let gf = (decay * fine).exp();
                set(&mut self.fine_r, k, gf * (omega * fine).cos());
                set(&mut self.fine_i, k, gf * (omega * fine).sin());
                let drive = -late * force * 2.0 * phi / (mass * omega);
                set(&mut self.kick_r[0], k, drive * full.0);
                set(&mut self.kick_i[0], k, drive * full.1);
                set(&mut self.kick_r[1], k, drive * soft.0);
                set(&mut self.kick_i[1], k, drive * soft.1);
                set(&mut self.rate, k, rate * dt);
                k += 1;
            }
            if p <= SYMPATHETIC_PARTIALS && freq < 7000.0 {
                let s = p - 1;
                let group = strings.max(2) as f64 * mobility;
                let across = across(freq);
                let turn = if rng.bipolar() < 0.0 { -1.0 } else { 1.0 };
                let g = (-(loss + group * (1.0 - across)) * dt).exp();
                set(&mut self.s_base_r, s, g * (omega * dt).cos());
                set(&mut self.s_base_i, s, g * (omega * dt).sin());
                let gain = 2.0 * group * dt;
                set(&mut halo.reach, s, turn * across.sqrt());
                set(&mut halo.back, s, turn * gain * across.sqrt());
                set(&mut halo.shared, s, turn * gain * across);
                set(&mut halo.local, s, -turn * gain * across);
                set(&mut self.s_rate, s, rate * dt);
            }
        }
        if self.midi >= FIRST_DUPLEX {
            let rear = match self.midi {
                0..=59 => 6.0,
                60..=69 => 4.0,
                70..=81 => 3.0,
                _ => 2.0,
            };
            let parts = [(rear, 1.0), (rear, 1.0), (rear, 1.0), (2.0 * rear, 1.0), (2.0 * rear, 1.0)];
            for (i, (ratio, part)) in parts.into_iter().enumerate() {
                let freq = f0 * ratio * (rng.bipolar() * 28.0 / 1200.0 * 2.0f64.ln()).exp();
                if freq > limit.min(13_000.0) {
                    continue;
                }
                let s = SYMPATHETIC_PARTIALS + i;
                let mobility = tone::at(&tone::BRIDGE, m, freq).exp() * rear * part;
                let loss = DUPLEX_LOSS + 2.0 * tone::at(&tone::LOSS, m, freq).exp();
                let across = across(freq);
                let turn = if rng.bipolar() < 0.0 { -1.0 } else { 1.0 };
                let g = (-(loss + mobility * (1.0 - across)) * dt).exp();
                let w = TAU * freq * dt;
                set(&mut self.s_base_r, s, g * w.cos());
                set(&mut self.s_base_i, s, g * w.sin());
                let gain = 2.0 * mobility * dt;
                set(&mut halo.reach, s, turn * across.sqrt());
                set(&mut halo.back, s, turn * gain * across.sqrt());
                set(&mut halo.shared, s, turn * gain * across);
                set(&mut halo.local, s, gain * (1.0 - turn * across));
            }
        }
        let chunks = k.div_ceil(LANES);
        for c in chunks..MAX_CHUNKS {
            self.re[c] = V::default();
            self.im[c] = V::default();
        }
        self.chunks = chunks;
        self.applied = -1.0;

        let ratio = curve(&[(21.0, 27.0), (40.0, 19.0), (64.0, 13.0)], m);
        for (h, rot) in self.long_rot.iter_mut().enumerate() {
            let order = h as f64 + 1.0;
            let f = (f0 * ratio * order * (1.0 + 0.02 * rng.bipolar())).min(limit);
            let fall = 45.0 * order.sqrt();
            let g = (-fall * dt).exp();
            *rot = [(g * (TAU * f * dt).cos()) as f32, (g * (TAU * f * dt).sin()) as f32];
            self.long_gain[h] = (fall * dt * 2.0 / order.sqrt()) as f32;
        }
        self.pull = curve(&PULL, m) as f32;
        self.under_rate = (1.0 - (-TAU * 0.4 * f0 * dt).exp()) as f32;
        self.slack_rate = (1.0 - (-TAU * 3.0 * f0 * dt).exp()) as f32;
    }

    pub fn strike(&mut self, speed: f32, soft: bool) {
        let y = kernels::dot(&self.im[..self.chunks], &self.shape[soft as usize][..self.chunks]);
        self.hammer = Hammer {
            active: true,
            x: y,
            v: speed,
            speed,
            last: 0.0,
            y,
            age: 0,
            soft,
        };
        self.ringing = true;
    }

    pub fn move_damper(&mut self, target: f32, samples: usize, halo: &mut Halo) {
        let target = if self.has_damper() { target } else { 0.0 };
        let time = if target > self.damper { 0.018 } else { 0.006 };
        let step = samples as f32 * self.dt / time;
        self.damper += (target - self.damper).clamp(-step, step);
        let open = self.damper < 1.0 || (halo.from == 0 && halo.energy > SILENCE);
        if !open && halo.from == 0 {
            halo.re[..HALO - 1].fill(V::default());
            halo.im[..HALO - 1].fill(V::default());
        }
        halo.from = if open { 0 } else { HALO - 1 };
        halo.to = if self.midi >= FIRST_DUPLEX { HALO } else { HALO - 1 };
        if self.damper == self.applied {
            return;
        }
        let c = self.chunks;
        kernels::damp(
            &mut self.rot_r[..c],
            &mut self.rot_i[..c],
            &self.base_r[..c],
            &self.base_i[..c],
            &self.rate[..c],
            self.damper,
        );
        kernels::damp(
            &mut halo.rot_r,
            &mut halo.rot_i,
            &self.s_base_r,
            &self.s_base_i,
            &self.s_rate,
            self.damper,
        );
        self.applied = self.damper;
    }

    pub fn active(&self) -> bool {
        self.ringing
    }

    pub fn render(&mut self, knock: &mut [f32], hardness: f32, lively: f32, phantom: f32) {
        let n = knock.len();
        self.own[..n].fill(0.0);
        if !self.ringing {
            self.level = 0.0;
            return;
        }
        let c = self.chunks;
        let mut s = 0;
        while s < n && self.hammer.active {
            let force = self.contact(hardness, lively) * self.thud;
            self.soft_knock[0] += self.dull * (force - self.soft_knock[0]);
            self.soft_knock[1] += self.dull * (self.soft_knock[0] - self.soft_knock[1]);
            knock[s] += self.soft_knock[1];
            self.own[s] = kernels::total(&self.im[..c]);
            s += 1;
        }
        let mut energy = 1.0;
        for x in &mut knock[s..n] {
            self.soft_knock[0] -= self.dull * self.soft_knock[0];
            self.soft_knock[1] += self.dull * (self.soft_knock[0] - self.soft_knock[1]);
            *x += self.soft_knock[1];
        }
        if s < n {
            energy = kernels::ring(
                &mut self.re[..c],
                &mut self.im[..c],
                &self.rot_r[..c],
                &self.rot_i[..c],
                &mut self.own[s..n],
            );
        }
        self.level = energy.sqrt() * self.gain;
        for x in &mut self.own[..n] {
            *x *= self.gain;
            for z in &mut self.under {
                *z += self.under_rate * (*x - *z);
                *x -= *z;
            }
        }
        if self.pull > 0.0 {
            let amount = self.pull * phantom;
            for x in &mut self.own[..n] {
                let tension = *x * *x * amount;
                self.slack[0] += self.slack_rate * (tension - self.slack[0]);
                self.slack[1] += self.slack_rate * (self.slack[0] - self.slack[1]);
                let drive = tension - self.slack[1];
                let mut sum = drive * STIFF;
                for ((z, r), g) in self.long.iter_mut().zip(&self.long_rot).zip(&self.long_gain) {
                    let re = z[0] * r[0] - z[1] * r[1] + drive * g;
                    z[1] = z[0] * r[1] + z[1] * r[0];
                    z[0] = re;
                    sum += z[1];
                }
                *x += sum;
            }
        }
        if !self.hammer.active && energy < SILENCE {
            self.re.fill(V::default());
            self.im.fill(V::default());
            self.long = [[0.0; 2]; ALONG];
            self.slack = [0.0; 2];
            self.under = [0.0; 2];
            self.ringing = false;
        }
    }

    fn contact(&mut self, hardness: f32, lively: f32) -> f32 {
        let c = self.chunks;
        let bank = self.hammer.soft as usize;
        let k = self.felt_k * hardness * (self.hammer.speed / MEZZO).powf(if self.hammer.speed < MEZZO { lively } else { 1.0 }) * if self.hammer.soft { 0.55 } else { 1.0 };
        let mut mean = 0.0;
        for _ in 0..self.substeps {
            let h = &mut self.hammer;
            let squeeze = h.x - h.y;
            let mut force = 0.0;
            if squeeze > 0.0 {
                let rate = (squeeze - h.last) / self.fine_dt / h.speed;
                force = k * squeeze.powf(self.felt_p) * (1.0 + 0.3 * rate.clamp(-1.0, 1.0));
                force = force.min(2000.0);
            }
            h.last = squeeze;
            h.v -= force / self.hammer_mass * self.fine_dt;
            h.x += h.v * self.fine_dt;
            h.age += 1;
            mean += force;
            h.y = kernels::kick(
                &mut self.re[..c],
                &mut self.im[..c],
                &self.fine_r[..c],
                &self.fine_i[..c],
                &self.kick_r[bank][..c],
                &self.kick_i[bank][..c],
                &self.shape[bank][..c],
                force * self.fine_dt,
            );
        }
        let h = &mut self.hammer;
        let elapsed = h.age as f32 * self.fine_dt;
        if (h.x - h.y < -2.0e-4 && h.v < 0.0) || elapsed > 0.02 {
            h.active = false;
        }
        mean / self.substeps as f32
    }
}
