use crate::body::{Body, Shape};
use crate::filters::{Biquad, Saturator};
use crate::kernels::{self, BLOCK, LANES, V};
use crate::limit;
use crate::math::{Rng, log_curve};
use crate::room::Room;
use std::f64::consts::{PI, TAU};

pub const FIRST_KEY: u8 = 28;
pub const LAST_KEY: u8 = 96;
pub const OPEN: [u8; 6] = [40, 45, 50, 55, 59, 64];
const PARTIALS: usize = 64;
const CHUNKS: usize = PARTIALS * 2 / LANES;
const SCALE_CM: f64 = 65.0;
const ACOUSTIC: f32 = 2.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Model {
    #[default]
    Steel,
    Nylon,
    Electric,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub model: Model,
    pub gain: f32,
    pub tuning: f32,
    pub position: f32,
    pub attack: f32,
    pub dynamics: f32,
    pub sustain: f32,
    pub age: f32,
    pub mute: f32,
    pub noise: f32,
    pub strum: f32,
    pub vibrato: f32,
    pub distance: f32,
    pub pickup: f32,
    pub tone: f32,
    pub drive: f32,
    pub bass: f32,
    pub middle: f32,
    pub treble: f32,
    pub cabinet: f32,
    pub width: f32,
    pub room: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            model: Model::Steel,
            gain: 1.0,
            tuning: 440.0,
            position: 0.45,
            attack: 0.55,
            dynamics: 0.6,
            sustain: 1.0,
            age: 0.25,
            mute: 0.0,
            noise: 1.0,
            strum: 12.0,
            vibrato: 0.0,
            distance: 0.45,
            pickup: 0.5,
            tone: 0.8,
            drive: 0.15,
            bass: 0.0,
            middle: 0.0,
            treble: 0.0,
            cabinet: 1.0,
            width: 1.0,
            room: 0.18,
        }
    }
}

struct Ringing {
    chunks: usize,
    re: [V; CHUNKS],
    im: [V; CHUNKS],
    base_r: [V; CHUNKS],
    base_i: [V; CHUNKS],
    rot_r: [V; CHUNKS],
    rot_i: [V; CHUNKS],
    turn: [V; CHUNKS],
    energy: f32,
    stretch: f32,
}

impl Ringing {
    fn new() -> Self {
        let z = [V::default(); CHUNKS];
        Self {
            chunks: 0,
            re: z,
            im: z,
            base_r: z,
            base_i: z,
            rot_r: z,
            rot_i: z,
            turn: z,
            energy: 0.0,
            stretch: 0.0,
        }
    }

    fn render(&mut self, bend: f32, gain: f32, out: &mut [f32]) {
        if self.chunks == 0 {
            return;
        }
        let c = self.chunks;
        kernels::bend(
            &mut self.rot_r[..c],
            &mut self.rot_i[..c],
            &self.base_r[..c],
            &self.base_i[..c],
            &self.turn[..c],
            bend + self.stretch,
            gain,
        );
        self.energy = kernels::ring(
            &mut self.re[..c],
            &mut self.im[..c],
            &self.rot_r[..c],
            &self.rot_i[..c],
            out,
        );
        if self.energy < 1.0e-12 {
            self.chunks = 0;
            self.energy = 0.0;
        }
    }
}

struct Pending {
    key: u8,
    velocity: f32,
    wait: i32,
}

struct Strand {
    now: Ringing,
    old: Ringing,
    key: u8,
    fret: u8,
    held: bool,
    pending: Option<Pending>,
    scrape: f32,
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    strands: [Strand; 6],
    bodies: [Body; 2],
    room: Room<8>,
    pedal: bool,
    bend: f32,
    wheel: f32,
    phase: f32,
    noise: Rng,
    grit: [f32; 2],
    since: i32,
    chord: i32,
    air: Biquad,
    pickup: Biquad,
    tilt: Biquad,
    stack: [Biquad; 3],
    drives: [Saturator; 2],
    block_dc: Biquad,
    cab: [Biquad; 5],
    gain: f32,
    wet: f32,
}

const TOP: &[(f64, f64)] = &[
    (65.0, -7.0),
    (100.0, 0.0),
    (200.0, 2.0),
    (400.0, 0.0),
    (800.0, -2.0),
    (1600.0, -3.0),
    (3000.0, -3.0),
    (5000.0, -7.0),
    (9000.0, -18.0),
];

fn steel(distance: f64) -> Shape {
    Shape {
        width: 0.40,
        length: 0.50,
        stiffness: 7.8,
        edge: 172.0,
        drag: 14.0,
        loss: 0.022,
        bridge: (0.46, 0.36),
        air: 102.0,
        air_level: 0.55,
        distance,
        curve: TOP,
    }
}

fn nylon(distance: f64) -> Shape {
    Shape {
        width: 0.37,
        length: 0.48,
        stiffness: 6.6,
        edge: 182.0,
        drag: 18.0,
        loss: 0.030,
        bridge: (0.47, 0.38),
        air: 96.0,
        air_level: 0.6,
        distance,
        curve: TOP,
    }
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let distance = settings.distance as f64;
        let mut engine = Self {
            sample_rate,
            settings,
            strands: std::array::from_fn(|_| Strand {
                now: Ringing::new(),
                old: Ringing::new(),
                key: 0,
                fret: 0,
                held: false,
                pending: None,
                scrape: 0.0,
            }),
            bodies: [
                Body::new(sample_rate, steel(distance), 11),
                Body::new(sample_rate, nylon(distance), 23),
            ],
            room: Room::new(sample_rate, 0.0191, 0.0533),
            pedal: false,
            bend: 0.0,
            wheel: 0.0,
            phase: 0.0,
            noise: Rng::new(5),
            grit: [0.0; 2],
            since: i32::MAX / 2,
            chord: 0,
            air: Biquad::default(),
            pickup: Biquad::default(),
            tilt: Biquad::default(),
            stack: [Biquad::default(); 3],
            drives: [Saturator::default(); 2],
            block_dc: Biquad::default(),
            cab: [Biquad::default(); 5],
            gain: settings.gain,
            wet: settings.room,
        };
        engine.wire();
        engine
    }

    fn wire(&mut self) {
        let (s, sr) = (&self.settings, self.sample_rate);
        self.pickup.low_pass(sr, 900.0 * 5.5f32.powf(s.tone), 0.75 + 1.4 * s.tone);
        self.air.high_pass(sr, 1100.0, 0.6);
        self.tilt.high_pass(sr, 70.0 + 260.0 * s.drive, 0.7);
        self.stack[0].peak(sr, 110.0, 0.6, s.bass);
        self.stack[1].peak(sr, 620.0, 0.6, s.middle);
        self.stack[2].peak(sr, 3200.0, 0.6, s.treble);
        self.block_dc.high_pass(sr, 35.0, 0.7);
        self.cab[0].high_pass(sr, 78.0, 0.9);
        self.cab[1].peak(sr, 125.0, 1.4, 3.5);
        self.cab[2].peak(sr, 430.0, 0.9, -4.0);
        self.cab[3].peak(sr, 2700.0, 1.1, 5.0);
        self.cab[4].low_pass(sr, 4700.0, 0.85);
        self.room.set_decay(0.4 + 2.2 * s.room);
        self.room.set_tone(5200.0);
    }

    pub fn set(&mut self, settings: Settings) {
        if self.settings == settings {
            return;
        }
        self.settings = settings;
        self.wire();
    }

    pub fn reset(&mut self) {
        for s in &mut self.strands {
            s.now.chunks = 0;
            s.old.chunks = 0;
            s.held = false;
            s.pending = None;
            s.scrape = 0.0;
        }
        for b in &mut self.bodies {
            b.reset();
        }
        self.room.reset();
        for f in self.cab.iter_mut().chain(&mut self.stack) {
            f.clear();
        }
        self.pickup.clear();
        self.air.clear();
        self.tilt.clear();
        self.block_dc.clear();
        self.drives = [Saturator::default(); 2];
        self.pedal = false;
    }

    fn choose(&self, key: u8) -> usize {
        let mut best = (f32::MAX, 0);
        for (i, s) in self.strands.iter().enumerate() {
            if key < OPEN[i] && i > 0 {
                continue;
            }
            let fret = key.saturating_sub(OPEN[i]) as f32;
            let busy = s.held || s.pending.is_some();
            let same = s.key == key && (busy || s.now.chunks > 0);
            let ring = if s.now.chunks > 0 { 3.0 + (s.now.energy.sqrt() * 4.0).min(6.0) } else { 0.0 };
            let cost = if same { -50.0 } else { 0.0 }
                + if busy && !same { 200.0 } else { 0.0 }
                + if same { 0.0 } else { ring }
                + fret
                + if fret > 17.0 { 14.0 } else { 0.0 };
            if cost < best.0 {
                best = (cost, i);
            }
        }
        best.1
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(key);
        }
        let gap = (0.03 * self.sample_rate) as i32;
        self.chord = if self.since < gap { self.chord + 1 } else { 0 };
        self.since = 0;
        let step = self.settings.strum * 0.001 * self.sample_rate;
        let i = self.choose(key);
        self.strands[i].pending = Some(Pending {
            key,
            velocity,
            wait: (self.chord as f32 * step) as i32,
        });
        self.strands[i].key = key;
        self.strands[i].held = true;
    }

    pub fn note_off(&mut self, key: u8) {
        for s in self.strands.iter_mut().filter(|s| s.held && s.key == key) {
            s.held = false;
            if !self.pedal {
                s.scrape += 0.12;
            }
        }
    }

    pub fn sustain_pedal(&mut self, value: f32) {
        self.pedal = value >= 0.5;
    }

    pub fn pitch_bend(&mut self, value: f32) {
        self.bend = value * 2.0;
    }

    pub fn mod_wheel(&mut self, value: f32) {
        self.wheel = value;
    }

    pub fn all_notes_off(&mut self) {
        self.pedal = false;
        for s in &mut self.strands {
            s.held = false;
            s.pending = None;
        }
    }

    pub fn string(&self, i: usize) -> f32 {
        let s = &self.strands[i];
        let glow = (s.now.energy.sqrt() * 1.6).clamp(0.0, 0.98);
        s.fret as f32 + glow
    }

    pub fn active(&self) -> usize {
        self.strands.iter().filter(|s| s.now.chunks > 0).count()
    }

    fn pluck(&mut self, i: usize, key: u8, velocity: f32) {
        let cfg = &self.settings;
        let sr = self.sample_rate as f64;
        let dt = 1.0 / sr;
        let s = &mut self.strands[i];
        std::mem::swap(&mut s.now, &mut s.old);
        s.fret = key.saturating_sub(OPEN[i]);
        let r = &mut s.now;
        r.re.fill(V::default());
        r.im.fill(V::default());
        let midi = key as f64;
        let fret = s.fret as f64;
        let f0 = cfg.tuning as f64 * 2.0f64.powf((midi - 69.0) / 12.0);
        let (loss, drag, heat, stiff) = match cfg.model {
            Model::Steel => (0.85, 6.0e-4, 1.6e-7, 6.0e-5),
            Model::Nylon => (1.25, 1.8e-3, 6.5e-7, 2.5e-5),
            Model::Electric => (0.55, 4.5e-4, 1.2e-7, 5.0e-5),
        };
        let wound = if i < 3 { 1.6 } else { 1.0 };
        let b = stiff * wound * 2.0f64.powf(fret / 6.0);
        let tired = 0.35 + 3.2 * (cfg.age as f64).powf(1.4);
        let register = log_curve(&[(40.0, 0.8), (64.0, 1.2), (88.0, 3.2)], midi);
        let mute = (cfg.mute as f64).powi(2);
        let sounding = SCALE_CM * 2.0f64.powf(-fret / 12.0);
        let cm = 2.0 + 24.0 * cfg.position as f64;
        let place = (cm / sounding).clamp(0.02, 0.5) * (1.0 + 0.03 * self.noise.bipolar());
        let v = velocity as f64;
        let bright = 650.0 * 26.0f64.powf(cfg.attack as f64) * (0.45 + 0.9 * v);
        let loud = 10.0f64.powf((v - 1.0) * (10.0 + 32.0 * cfg.dynamics as f64) / 20.0);
        let blend = cfg.pickup as f64;
        let limit = (0.45 * sr).min(14_000.0);
        let mut k = 0;
        for n in 1..=PARTIALS {
            let x = n as f64;
            let f = x * f0 * (1.0 + b * x * x).sqrt();
            if f > limit {
                break;
            }
            let shape = (x * PI * place).sin() / x;
            let mut a = 0.42 * loud * shape / (1.0 + (f / bright).powi(2)).sqrt();
            if cfg.model == Model::Electric {
                let neck = (x * PI * (16.0 / sounding).min(0.5)).sin();
                let bridge = (x * PI * 4.2 / sounding).sin();
                a *= 1.7 * (neck * (1.0 - blend) + 1.35 * bridge * blend);
            }
            let wobble = (0.35 * self.noise.gauss()).exp();
            let decay = (loss * register * wobble + (drag * f + heat * f * f) * tired)
                / cfg.sustain as f64
                + mute * (14.0 + 0.045 * f);
            for (share, rate, cents) in [(0.78, 1.25, 0.0), (0.30, 0.42, 0.35)] {
                let w = TAU * f * 2.0f64.powf(cents / 1200.0) * dt;
                let g = (-decay * rate * dt).exp();
                let (c, l) = (k / LANES, k % LANES);
                r.base_r[c].0[l] = (g * w.cos()) as f32;
                r.base_i[c].0[l] = (g * w.sin()) as f32;
                r.turn[c].0[l] = w as f32;
                r.re[c].0[l] = (a * share) as f32;
                k += 1;
            }
        }
        while k % LANES != 0 {
            let (c, l) = (k / LANES, k % LANES);
            r.base_r[c].0[l] = 0.0;
            r.base_i[c].0[l] = 0.0;
            r.turn[c].0[l] = 0.0;
            k += 1;
        }
        r.chunks = k / LANES;
        r.energy = 1.0;
        r.stretch = (0.0045 * loud * loud) as f32;
        s.scrape += velocity * velocity * (0.25 + 0.5 * cfg.attack);
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            self.block(l, r);
        }
    }

    fn block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let dt = n as f32 / self.sample_rate;
        self.since = self.since.saturating_add(n as i32);
        for i in 0..6 {
            if let Some(p) = &mut self.strands[i].pending {
                p.wait -= n as i32;
                if p.wait <= 0 {
                    let (key, velocity) = (p.key, p.velocity);
                    self.strands[i].pending = None;
                    self.pluck(i, key, velocity);
                }
            }
        }
        let cfg = self.settings;
        let electric = cfg.model == Model::Electric;
        self.phase = (self.phase + 5.3 * dt).fract();
        let depth = (cfg.vibrato + self.wheel).min(1.5) * 0.35;
        let semis = self.bend + depth * (self.phase * std::f32::consts::TAU).sin();
        let bend = 2.0f32.powf(semis / 12.0) - 1.0;

        let mut mix = [0.0f32; BLOCK];
        let mut noisy = 0.0;
        let stop = (-38.0 / self.sample_rate).exp();
        let cut = (-900.0 / self.sample_rate).exp();
        for s in &mut self.strands {
            let free = s.held || self.pedal;
            s.now.render(bend, if free { 1.0 } else { stop }, &mut mix[..n]);
            s.now.stretch *= (-dt / 0.07).exp();
            s.old.render(bend, cut, &mut mix[..n]);
            noisy += s.scrape;
            s.scrape *= (-dt / 0.006).exp();
        }
        if noisy > 1.0e-5 {
            let amount = noisy * cfg.noise * if electric { 0.02 } else { 0.075 };
            for x in &mut mix[..n] {
                let white = self.noise.bipolar() as f32;
                self.grit[0] += 0.42 * (white - self.grit[0]);
                self.grit[1] += 0.10 * (self.grit[0] - self.grit[1]);
                *x += (self.grit[0] - self.grit[1]) * amount;
            }
        }

        let mut l = [0.0f32; BLOCK];
        let mut r = [0.0f32; BLOCK];
        if electric {
            let push = 0.8 * 90.0f32.powf(cfg.drive);
            let trim = 0.34 / (1.0 + 2.2 * cfg.drive) / (0.8 + 0.2 * push.sqrt());
            for i in 0..n {
                let mut x = self.pickup.process(mix[i]);
                let clean = x;
                x = self.tilt.process(x) * push;
                x = self.drives[0].process(x + 0.18 * cfg.drive);
                for f in &mut self.stack {
                    x = f.process(x);
                }
                x = self.drives[1].process(x * (1.0 + 1.6 * cfg.drive));
                x = self.block_dc.process(x);
                let mut c = x;
                for f in &mut self.cab {
                    c = f.process(c);
                }
                let amped = x + (c - x) * cfg.cabinet;
                let y = amped * trim * (1.0 + 3.0 * cfg.drive) + clean * 0.12 * (1.0 - cfg.drive);
                l[i] = y;
                r[i] = y;
            }
        } else {
            let which = (cfg.model == Model::Nylon) as usize;
            self.bodies[which].render(&mix[..n], &mut l[..n], &mut r[..n]);
            for i in 0..n {
                let mut edge = mix[i];
                for f in &mut self.stack {
                    edge = f.process(edge);
                }
                let edge = self.air.process(edge) * 0.024;
                l[i] = (l[i] + edge) * ACOUSTIC;
                r[i] = (r[i] + edge) * ACOUSTIC;
            }
        }

        let glide = 1.0 - (-dt / 0.02).exp();
        self.gain += (cfg.gain - self.gain) * glide;
        self.wet += (cfg.room - self.wet) * glide;
        for i in 0..n {
            let mid = (l[i] + r[i]) * 0.5;
            let side = (l[i] - r[i]) * 0.5 * cfg.width;
            let (a, b) = (mid + side, mid - side);
            let (wa, wb) = self.room.process(a, b);
            left[i] = limit((a + wa * self.wet) * self.gain);
            right[i] = limit((b + wb * self.wet) * self.gain);
        }
    }
}
