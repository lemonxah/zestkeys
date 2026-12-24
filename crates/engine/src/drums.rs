use crate::kernels::{self, BLOCK, LANES, V};
use crate::limit;
use crate::math::Rng;
use crate::room::Room;
use std::f64::consts::{PI, TAU};

pub const FIRST_KEY: u8 = 21;
pub const LAST_KEY: u8 = 108;
pub const PADS: [&str; 16] = [
    "Kick", "Snare", "Side stick", "Clap", "Floor tom", "Low tom", "Mid tom", "High tom", "Closed hat",
    "Open hat", "Pedal hat", "Crash", "Ride", "Ride bell", "Splash", "China",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub gain: f32,
    pub kick_tune: f32,
    pub kick_length: f32,
    pub kick_click: f32,
    pub snare_tune: f32,
    pub snare_length: f32,
    pub snare_wires: f32,
    pub tom_tune: f32,
    pub tom_length: f32,
    pub tom_bend: f32,
    pub hat_tune: f32,
    pub hat_length: f32,
    pub cymbal_size: f32,
    pub cymbal_length: f32,
    pub cymbal_wash: f32,
    pub sticks: f32,
    pub dynamics: f32,
    pub kick_level: f32,
    pub snare_level: f32,
    pub tom_level: f32,
    pub hat_level: f32,
    pub cymbal_level: f32,
    pub width: f32,
    pub room: f32,
    pub decay: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gain: 1.0,
            kick_tune: 0.0,
            kick_length: 1.0,
            kick_click: 0.5,
            snare_tune: 0.0,
            snare_length: 1.0,
            snare_wires: 0.6,
            tom_tune: 0.0,
            tom_length: 1.0,
            tom_bend: 0.5,
            hat_tune: 0.0,
            hat_length: 1.0,
            cymbal_size: 0.0,
            cymbal_length: 1.0,
            cymbal_wash: 0.6,
            sticks: 0.5,
            dynamics: 0.6,
            kick_level: 1.0,
            snare_level: 1.0,
            tom_level: 1.0,
            hat_level: 1.0,
            cymbal_level: 1.0,
            width: 1.0,
            room: 0.25,
            decay: 0.7,
        }
    }
}

const ZEROS: [(usize, f64); 32] = [
    (0, 2.4048), (1, 3.8317), (2, 5.1356), (0, 5.5201), (3, 6.3802), (1, 7.0156), (4, 7.5883),
    (2, 8.4172), (0, 8.6537), (5, 8.7715), (3, 9.7610), (6, 9.9361), (1, 10.1735), (4, 11.0647),
    (7, 11.0864), (2, 11.6198), (0, 11.7915), (8, 12.2251), (5, 12.3386), (3, 13.0152),
    (1, 13.3237), (9, 13.3543), (6, 13.5893), (4, 14.3725), (2, 14.7960), (7, 14.8213),
    (0, 14.9309), (5, 15.7002), (8, 16.0378), (3, 16.2235), (1, 16.4706), (6, 17.0038),
];

fn bessel(order: usize, x: f64) -> f64 {
    let steps = 64;
    (0..steps)
        .map(|i| {
            let t = PI * (i as f64 + 0.5) / steps as f64;
            (order as f64 * t - x * t.sin()).cos()
        })
        .sum::<f64>()
        / steps as f64
}

#[derive(Clone, Copy)]
struct Tone {
    freq: f64,
    decay: f64,
    gain: f64,
}

struct Bank {
    chunks: usize,
    re: Vec<V>,
    im: Vec<V>,
    base_r: Vec<V>,
    base_i: Vec<V>,
    rot_r: Vec<V>,
    rot_i: Vec<V>,
    turn: Vec<V>,
    gain: Vec<V>,
    alive: bool,
}

impl Bank {
    fn new(modes: usize) -> Self {
        let z = vec![V::default(); modes.div_ceil(LANES)];
        Self {
            chunks: 0,
            re: z.clone(),
            im: z.clone(),
            base_r: z.clone(),
            base_i: z.clone(),
            rot_r: z.clone(),
            rot_i: z.clone(),
            turn: z.clone(),
            gain: z,
            alive: false,
        }
    }

    fn load(&mut self, sample_rate: f32, tones: impl Iterator<Item = Tone>) {
        let dt = 1.0 / sample_rate as f64;
        let limit = (0.45 * sample_rate as f64).min(17_000.0);
        self.gain.fill(V::default());
        self.base_r.fill(V::default());
        self.base_i.fill(V::default());
        self.turn.fill(V::default());
        let room = self.re.len() * LANES;
        let mut count = 0;
        for (k, t) in tones.filter(|t| t.freq < limit).take(room).enumerate() {
            let (c, l) = (k / LANES, k % LANES);
            let g = (-t.decay * dt).exp();
            let w = TAU * t.freq * dt;
            self.base_r[c].0[l] = (g * w.cos()) as f32;
            self.base_i[c].0[l] = (g * w.sin()) as f32;
            self.turn[c].0[l] = w as f32;
            self.gain[c].0[l] = (t.gain * TAU * t.freq.min(2500.0) * dt) as f32;
            count = k + 1;
        }
        self.chunks = count.div_ceil(LANES);
    }

    fn render(&mut self, input: &[f32], bend: f32, hold: f32, out: &mut [f32]) -> f32 {
        if !self.alive && input.iter().all(|x| x.abs() < 1.0e-9) {
            return 0.0;
        }
        let c = self.chunks;
        kernels::bend(
            &mut self.rot_r[..c],
            &mut self.rot_i[..c],
            &self.base_r[..c],
            &self.base_i[..c],
            &self.turn[..c],
            bend,
            hold,
        );
        let energy = kernels::drive(
            &mut self.re[..c],
            &mut self.im[..c],
            &self.rot_r[..c],
            &self.rot_i[..c],
            &self.gain[..c],
            input,
            out,
        );
        self.alive = energy > 1.0e-11;
        energy
    }

    fn reset(&mut self) {
        self.re.fill(V::default());
        self.im.fill(V::default());
        self.alive = false;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Kick,
    Snare,
    Block,
    Clap,
    Tom(usize),
    Hat,
    Crash,
    Ride,
    Bell,
    Splash,
    China,
}

const KINDS: [Kind; 14] = [
    Kind::Kick,
    Kind::Snare,
    Kind::Block,
    Kind::Clap,
    Kind::Tom(0),
    Kind::Tom(1),
    Kind::Tom(2),
    Kind::Tom(3),
    Kind::Hat,
    Kind::Crash,
    Kind::Ride,
    Kind::Bell,
    Kind::Splash,
    Kind::China,
];

const HAT: usize = 8;
const OUTPUT: f32 = 0.12;
const KICK_LIMIT: f32 = 4.5;
const SNARE_LIMIT: f32 = 4.5;
const TOM_LIMIT: f32 = 5.0;

struct Piece {
    kind: Kind,
    main: Bank,
    extra: Bank,
    pulse: f32,
    pulse_step: f32,
    force: f32,
    tap: f32,
    tap_step: f32,
    smack: f32,
    bend: f32,
    wash: f32,
    rise: f32,
    follow: f32,
    level: f32,
    pan: f32,
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    pieces: Vec<Piece>,
    dirty: [bool; KINDS.len()],
    open: f32,
    open_target: f32,
    flash: [f32; 16],
    room: Room<8>,
    noise: Rng,
    hiss: [f32; 2],
    gain: f32,
    wet: f32,
}

const BEATER: &[(f64, f64, f64)] = &[
    (310.0, 0.14, 0.9),
    (470.0, 0.11, 0.7),
    (760.0, 0.09, 0.5),
    (1180.0, 0.07, 0.5),
    (1850.0, 0.06, 0.6),
    (2650.0, 0.05, 0.8),
    (3400.0, 0.04, 0.8),
    (4700.0, 0.03, 0.6),
    (6900.0, 0.02, 0.4),
];
const STICK: &[(f64, f64, f64)] = &[
    (620.0, 0.12, 0.5),
    (980.0, 0.10, 0.5),
    (1500.0, 0.08, 0.5),
    (2400.0, 0.06, 0.6),
    (3900.0, 0.04, 0.6),
    (6200.0, 0.03, 0.4),
];

fn octave(semitones: f32) -> f64 {
    2.0f64.powf(semitones as f64 / 12.0)
}

fn membrane(f0: f64, strike: f64, t60: f64, spread: f64, level: f64, low: f64) -> impl Iterator<Item = Tone> {
    ZEROS.iter().enumerate().map(move |(i, (order, zero))| {
        let ratio = zero / 2.4048;
        let loaded = ratio * (1.0 - 0.12 / (1.0 + i as f64));
        let hit = bessel(*order, zero * strike);
        let own = bessel(order + 1, *zero).abs().max(0.05);
        let freq = f0 * loaded / 0.88;
        let slow = 6.9 / t60;
        let decay = slow * (1.0 + spread * (ratio - 1.0)) * if *order == 0 && i > 0 { 1.25 } else { 1.0 };
        let level = if i == 0 { level * low } else { level };
        let radiation = 1.0 / (1.0 + 0.55 * *order as f64);
        Tone { freq, decay, gain: level * hit / own * radiation / ratio.sqrt() }
    })
}

fn plate(seed: u64, count: usize, low: f64, high: f64, slow: f64, fast: f64, level: f64, tilt: f64) -> impl Iterator<Item = Tone> {
    let mut rng = Rng::new(seed);
    let step = (high - low) / count as f64;
    (0..count).map(move |k| {
        let freq = low + step * (k as f64 + 0.5 + 0.48 * rng.bipolar());
        let khz = freq / 1000.0;
        Tone {
            freq,
            decay: (slow + fast * khz) * (0.35 * rng.gauss()).exp(),
            gain: level * rng.gauss() * (khz / 3.0).powf(tilt),
        }
    })
}

fn chimes(list: &'static [(f64, f64, f64)], tune: f64, level: f64) -> impl Iterator<Item = Tone> {
    list.iter().map(move |(freq, t60, gain)| Tone {
        freq: freq * tune,
        decay: 6.9 / t60,
        gain: gain * level,
    })
}

impl Piece {
    fn build(&mut self, c: &Settings, sr: f32) {
        let hats = octave(c.hat_tune);
        let size = octave(-c.cymbal_size);
        let long = c.cymbal_length as f64;
        let wash = 0.35 + 0.8 * c.cymbal_wash as f64;
        match self.kind {
            Kind::Kick => {
                let tune = octave(c.kick_tune);
                let t = 0.80 * c.kick_length as f64;
                let shell = [(88.0, 0.55, 2.6), (134.0, 0.40, 1.1), (196.0, 0.32, 0.8)];
                let shell = shell.into_iter().map(|(f, t60, gain)| Tone {
                    freq: f * tune,
                    decay: 6.9 / (t60 * c.kick_length as f64),
                    gain,
                });
                self.main.load(sr, membrane(53.0 * tune, 0.16, t, 1.1, 5.0, 2.0).chain(shell));
                self.extra.load(
                    sr,
                    chimes(BEATER, 1.0, 3.0 * c.kick_click as f64),
                );
            }
            Kind::Snare => {
                let tune = octave(c.snare_tune);
                let t = 0.36 * c.snare_length as f64;
                self.main.load(sr, membrane(178.0 * tune, 0.28, t, 0.55, 2.3, 1.9));
                let fast = 34.0 / (c.snare_length as f64).max(0.2);
                self.extra.load(sr, plate(41, 160, 500.0, 11_500.0, fast, 5.0, 0.044, -0.85));
            }
            Kind::Block => {
                self.main.load(
                    sr,
                    chimes(&[(460.0, 0.05, 1.0), (1020.0, 0.07, 1.2), (1710.0, 0.06, 1.0), (2650.0, 0.04, 0.7), (4100.0, 0.02, 0.5)], octave(c.snare_tune), 1.5),
                );
                self.extra.load(sr, std::iter::empty());
            }
            Kind::Clap => {
                self.main.load(sr, std::iter::empty());
                self.extra.load(sr, plate(43, 96, 750.0, 5200.0, 95.0, 8.0, 0.16, -0.35));
            }
            Kind::Tom(i) => {
                let f = [70.0, 96.0, 128.0, 166.0][i] * octave(c.tom_tune);
                let t = [1.7, 1.45, 1.2, 1.0][i] * c.tom_length as f64;
                self.main.load(sr, membrane(f, 0.30, t, 0.75, 2.2, 1.9));
                self.extra.load(sr, chimes(STICK, 1.0, 1.1));
            }
            Kind::Hat => {
                let slow = 5.0 / c.hat_length as f64;
                self.main.load(sr, plate(51, 96, 240.0 * hats, 3600.0 * hats, slow, 1.3, 0.085, -0.25));
                self.extra.load(sr, plate(52, 256, 3600.0 * hats, 16_500.0, slow, 0.5, 0.075, -0.45));
            }
            Kind::Crash => {
                self.main.load(sr, plate(61, 128, 210.0 * size, 3000.0, 1.3 / long, 0.8 / long, 0.062, -0.25));
                self.extra.load(sr, plate(62, 320, 3000.0, 16_000.0, 1.8 / long, 0.38 / long, 0.066 * wash, -1.1));
            }
            Kind::Ride => {
                self.main.load(sr, plate(71, 128, 260.0 * size, 3400.0, 1.0 / long, 0.55 / long, 0.085, 0.0));
                self.extra.load(sr, plate(72, 224, 3400.0, 14_500.0, 1.6 / long, 0.30 / long, 0.095 * wash, -0.6));
            }
            Kind::Bell => {
                self.main.load(
                    sr,
                    chimes(&[(401.0, 1.6, 0.4), (622.0, 2.2, 0.45), (1115.0, 2.6, 0.6), (1784.0, 2.2, 0.8), (2570.0, 2.0, 1.3), (3492.0, 1.8, 1.4), (4688.0, 1.4, 1.1), (6120.0, 0.9, 0.7)], size, 0.5),
                );
                self.extra.load(sr, plate(73, 128, 2600.0, 12_000.0, 3.0 / long, 0.8 / long, 0.040, -0.4));
            }
            Kind::Splash => {
                self.main.load(sr, plate(81, 96, 520.0 * size, 4200.0, 5.0 / long, 1.3 / long, 0.085, -0.2));
                self.extra.load(sr, plate(82, 224, 4200.0, 16_000.0, 5.0 / long, 0.7 / long, 0.080 * wash, -0.6));
            }
            Kind::China => {
                self.main.load(sr, plate(91, 128, 240.0 * size, 3200.0, 3.0 / long, 1.2 / long, 0.060, 0.3));
                self.extra.load(sr, plate(92, 288, 3200.0, 13_500.0, 3.6 / long, 0.8 / long, 0.062 * wash, -0.5));
            }
        }
    }
}

fn route(key: u8) -> (usize, usize) {
    match key {
        35 | 36 => (0, 0),
        38 | 40 => (1, 1),
        37 => (2, 2),
        39 => (3, 3),
        41 | 43 => (4, 4),
        45 | 47 => (5, 5),
        48 => (6, 6),
        50 => (7, 7),
        42 => (HAT, 8),
        46 => (HAT, 9),
        44 => (HAT, 10),
        49 | 57 => (9, 11),
        51 | 59 => (10, 12),
        53 | 56 => (11, 13),
        55 | 58 => (12, 14),
        _ => (13, 15),
    }
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let pans = [0.0, -0.08, -0.1, 0.1, 0.45, 0.2, -0.08, -0.3, -0.5, -0.55, 0.55, 0.5, -0.25, 0.65];
        let mut pieces: Vec<Piece> = KINDS
            .iter()
            .zip(pans)
            .map(|(kind, pan)| Piece {
                kind: *kind,
                main: Bank::new(128),
                extra: Bank::new(320),
                pulse: 1.0,
                pulse_step: 0.1,
                force: 0.0,
                tap: 1.0,
                tap_step: 0.1,
                smack: 0.0,
                bend: 0.0,
                wash: 0.0,
                rise: 0.0,
                follow: 0.0,
                level: 0.0,
                pan,
            })
            .collect();
        for p in &mut pieces {
            p.build(&settings, sample_rate);
        }
        let mut engine = Self {
            sample_rate,
            settings,
            pieces,
            dirty: [false; KINDS.len()],
            open: 0.0,
            open_target: 0.0,
            flash: [0.0; 16],
            room: Room::new(sample_rate, 0.0131, 0.0419),
            noise: Rng::new(808),
            hiss: [0.0; 2],
            gain: settings.gain,
            wet: settings.room,
        };
        engine.room.set_decay(settings.decay);
        engine.room.set_tone(6500.0);
        engine.room.set_warmth(1.0, 10.0);
        engine
    }

    pub fn set(&mut self, settings: Settings) {
        let (a, b) = (self.settings, settings);
        if a == b {
            return;
        }
        let kick = (a.kick_tune, a.kick_length, a.kick_click) != (b.kick_tune, b.kick_length, b.kick_click);
        let snare = (a.snare_tune, a.snare_length) != (b.snare_tune, b.snare_length);
        let toms = (a.tom_tune, a.tom_length) != (b.tom_tune, b.tom_length);
        let hats = (a.hat_tune, a.hat_length) != (b.hat_tune, b.hat_length);
        let cymbals = (a.cymbal_size, a.cymbal_length, a.cymbal_wash)
            != (b.cymbal_size, b.cymbal_length, b.cymbal_wash);
        for (d, kind) in self.dirty.iter_mut().zip(KINDS) {
            *d |= match kind {
                Kind::Kick => kick,
                Kind::Snare | Kind::Block => snare,
                Kind::Clap => false,
                Kind::Tom(_) => toms,
                Kind::Hat => hats,
                _ => cymbals,
            };
        }
        if a.decay != b.decay {
            self.room.set_decay(b.decay);
        }
        self.settings = settings;
    }

    pub fn reset(&mut self) {
        for p in &mut self.pieces {
            p.main.reset();
            p.extra.reset();
            p.pulse = 1.0;
            p.tap = 1.0;
            p.smack = 0.0;
            p.wash = 0.0;
            p.rise = 0.0;
            p.follow = 0.0;
            p.level = 0.0;
        }
        self.room.reset();
        self.flash = [0.0; 16];
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        if velocity <= 0.0 || !(FIRST_KEY..=LAST_KEY).contains(&key) {
            return;
        }
        let key = if (35..=59).contains(&key) { key } else { (key as i32 - 36).rem_euclid(24) as u8 + 36 };
        let (index, pad) = route(key);
        self.flash[pad] = 1.0;
        let cfg = &self.settings;
        let v = velocity.min(1.0);
        let loud = 10.0f32.powf((v - 1.0) * (8.0 + 34.0 * cfg.dynamics) / 20.0);
        let hard = 0.4 + 0.75 * cfg.sticks + 0.5 * v;
        let mut force = loud;
        let mut time = 0.0011 / hard;
        if index == HAT {
            self.open_target = match pad {
                9 => 1.0,
                _ => 0.0,
            };
            if pad == 9 {
                self.open = 1.0;
            }
            if pad == 10 {
                force *= 0.35;
                time = 0.002;
            }
        }
        let p = &mut self.pieces[index];
        match p.kind {
            Kind::Kick => time = 0.0052 / hard,
            Kind::Tom(_) => time = 0.0024 / hard,
            Kind::Snare => time = 0.0016 / hard,
            _ => {}
        }
        p.pulse = 0.0;
        p.tap = 0.0;
        p.tap_step = hard / (0.0006 * self.sample_rate);
        p.smack = force;
        p.pulse_step = 1.0 / (time * self.sample_rate);
        p.force = force * (0.0011 / time).sqrt();
        p.bend = match p.kind {
            Kind::Kick => 0.75 * (0.4 + 0.6 * loud),
            Kind::Tom(_) => 0.32 * cfg.tom_bend * loud,
            Kind::Snare => 0.10 * loud,
            _ => 0.0,
        };
        p.rise = p.rise.max(loud * loud.sqrt());
        if p.kind == Kind::Clap {
            p.wash = 0.0;
            p.rise = loud;
        }
        p.level = p.level.max(loud);
    }

    pub fn hat_pedal(&mut self, value: f32) {
        self.open_target = 1.0 - value;
    }

    pub fn pad(&self, i: usize) -> f32 {
        self.flash[i]
    }

    pub fn active(&self) -> usize {
        self.pieces.iter().filter(|p| p.main.alive || p.extra.alive).count()
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            self.block(l, r);
        }
    }

    fn block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let sr = self.sample_rate;
        let dt = n as f32 / sr;
        if let Some(i) = self.dirty.iter().position(|d| *d) {
            self.pieces[i].build(&self.settings, sr);
            self.dirty[i] = false;
        }
        for f in &mut self.flash {
            *f *= (-dt / 0.16).exp();
        }
        let cfg = self.settings;
        self.open += (self.open_target - self.open) * (1.0 - (-dt / 0.018).exp());
        let shut = (1.0 - self.open).powi(2);
        let hold_hat = (-(shut * 30.0 / cfg.hat_length.max(0.2)) / sr).exp();
        let mut l = [0.0f32; BLOCK];
        let mut r = [0.0f32; BLOCK];
        for p in &mut self.pieces {
            let busy = p.pulse < 1.0 || p.main.alive || p.extra.alive || p.rise > 1.0e-4 || p.wash > 1.0e-4 || p.smack > 1.0e-4;
            if !busy {
                continue;
            }
            let mut hit = [0.0f32; BLOCK];
            for x in &mut hit[..n] {
                if p.pulse < 1.0 {
                    *x = (p.pulse * std::f32::consts::PI).sin() * p.force;
                    p.pulse += p.pulse_step;
                }
            }
            let (settle, hold) = match p.kind {
                Kind::Kick => (0.028, 1.0),
                Kind::Tom(_) => (0.075, 1.0),
                Kind::Hat => (0.05, hold_hat),
                _ => (0.03, 1.0),
            };
            let mut out = [0.0f32; BLOCK];
            p.main.render(&hit[..n], p.bend, hold, &mut out[..n]);
            p.bend *= (-dt / settle).exp();

            let mut feed = hit;
            match p.kind {
                Kind::Block => {}
                Kind::Kick | Kind::Tom(_) => {
                    let fall = (-1.0 / (0.004 * sr)).exp();
                    for x in &mut feed[..n] {
                        let tap = if p.tap < 1.0 { (p.tap * std::f32::consts::PI).sin() * p.force } else { 0.0 };
                        p.tap += p.tap_step;
                        *x = tap * 2.0 + self.noise.bipolar() as f32 * p.smack * 0.35;
                        p.smack *= fall;
                    }
                }
                Kind::Snare => {
                    let fall = (-1.0 / (0.045 * cfg.snare_length.max(0.2) * sr)).exp();
                    for i in 0..n {
                        p.follow = (p.follow * fall).max(out[i].abs().min(1.2));
                        let rattle = self.noise.bipolar() as f32 * p.follow * p.follow.sqrt();
                        feed[i] = hit[i] * 0.35 + rattle * cfg.snare_wires * 0.9;
                    }
                }
                Kind::Clap => {
                    for x in &mut feed[..n] {
                        p.wash += 1.0 / sr;
                        let t = p.wash;
                        let burst = if t < 0.033 {
                            (-(t % 0.011) / 0.0035).exp()
                        } else {
                            (-(t - 0.033) / 0.045).exp()
                        };
                        *x = self.noise.bipolar() as f32 * burst * p.rise * 0.9;
                    }
                    if p.wash > 0.6 {
                        p.rise = 0.0;
                        p.wash = 0.0;
                    }
                }
                _ => {
                    let (swell, fade, amount) = match p.kind {
                        Kind::Hat => (0.0015, 0.012, 0.75),
                        Kind::Crash => (0.004, 0.10, 0.75),
                        Kind::Ride => (0.006, 0.06, 0.28),
                        Kind::Bell => (0.004, 0.03, 0.12),
                        Kind::Splash => (0.005, 0.05, 0.6),
                        _ => (0.004, 0.08, 0.9),
                    };
                    let up = 1.0 - (-1.0 / (swell * sr)).exp();
                    let down = (-1.0 / (fade * sr)).exp();
                    for x in &mut feed[..n] {
                        p.wash += (p.rise - p.wash) * up;
                        p.rise *= down;
                        *x = *x * 0.6 + self.noise.bipolar() as f32 * p.wash * amount * (0.4 + cfg.cymbal_wash);
                    }
                }
            }
            p.extra.render(&feed[..n], 0.0, hold, &mut out[..n]);
            let limit = match p.kind {
                Kind::Kick => KICK_LIMIT,
                Kind::Snare => SNARE_LIMIT,
                Kind::Tom(_) => TOM_LIMIT,
                _ => 0.0,
            };
            if limit > 0.0 {
                for x in &mut out[..n] {
                    *x = limit * (*x / limit).tanh();
                }
            }
            let level = match p.kind {
                Kind::Kick => cfg.kick_level,
                Kind::Snare | Kind::Block | Kind::Clap => cfg.snare_level,
                Kind::Tom(_) => cfg.tom_level,
                Kind::Hat => cfg.hat_level,
                _ => cfg.cymbal_level,
            };
            let pan = (p.pan * cfg.width).clamp(-1.0, 1.0);
            let (gl, gr) = (level * (0.5 - 0.5 * pan).sqrt(), level * (0.5 + 0.5 * pan).sqrt());
            for i in 0..n {
                l[i] += out[i] * gl;
                r[i] += out[i] * gr;
            }
        }
        let glide = 1.0 - (-dt / 0.02).exp();
        self.gain += (cfg.gain - self.gain) * glide;
        self.wet += (cfg.room - self.wet) * glide;
        for i in 0..n {
            for (c, x) in [l[i], r[i]].into_iter().enumerate() {
                self.hiss[c] += 0.004 * (x - self.hiss[c]);
            }
            let (wl, wr) = self.room.process(l[i] - self.hiss[0] * 0.7, r[i] - self.hiss[1] * 0.7);
            left[i] = limit((l[i] + wl * self.wet) * self.gain * OUTPUT);
            right[i] = limit((r[i] + wr * self.wet) * self.gain * OUTPUT);
        }
    }
}
