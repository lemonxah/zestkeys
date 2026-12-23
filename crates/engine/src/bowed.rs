use crate::body::{Body, Shape};
use crate::filters::Biquad;
use crate::kernels::BLOCK;
use crate::limit;
use crate::math::Rng;
use crate::room::Room;
use std::f32::consts::TAU;

pub const FIRST_KEY: u8 = 28;
pub const LAST_KEY: u8 = 103;
const POOL: usize = 56;
const LINE: usize = 8192;
const OVER: usize = 2;
const STICK: f32 = 0.8;
const SLIDE: f32 = 0.3;
const OUTPUT: f32 = 0.85;
const SLIP_SPEED: f32 = 0.12;
const START: f32 = 0.1;

const SMALL: &[(f64, f64)] = &[
    (150.0, -14.0),
    (270.0, -2.0),
    (450.0, 0.0),
    (900.0, -1.0),
    (1500.0, -2.0),
    (2500.0, 4.0),
    (3600.0, 1.0),
    (5000.0, -8.0),
    (9000.0, -22.0),
];
const MIDDLE: &[(f64, f64)] = &[
    (110.0, -13.0),
    (215.0, -1.0),
    (350.0, 0.0),
    (720.0, 0.0),
    (1200.0, -2.0),
    (2000.0, 2.0),
    (3000.0, -1.0),
    (4500.0, -10.0),
    (9000.0, -25.0),
];
const LARGE: &[(f64, f64)] = &[
    (55.0, -10.0),
    (100.0, 0.0),
    (200.0, 1.0),
    (400.0, 0.0),
    (800.0, -3.0),
    (1500.0, 0.0),
    (2300.0, 0.0),
    (4000.0, -9.0),
    (8000.0, -24.0),
];
const HUGE: &[(f64, f64)] = &[
    (35.0, -8.0),
    (62.0, 0.0),
    (130.0, 1.0),
    (300.0, 0.0),
    (700.0, -4.0),
    (1300.0, -3.0),
    (2500.0, -10.0),
    (6000.0, -26.0),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Model {
    #[default]
    Violin,
    Viola,
    Cello,
    Bass,
}

impl Model {
    pub const ALL: [Model; 4] = [Model::Violin, Model::Viola, Model::Cello, Model::Bass];

    pub fn open(self) -> [u8; 4] {
        match self {
            Model::Violin => [55, 62, 69, 76],
            Model::Viola => [48, 55, 62, 69],
            Model::Cello => [36, 43, 50, 57],
            Model::Bass => [28, 33, 38, 43],
        }
    }

    fn shape(self, distance: f64) -> Shape {
        let base = Shape {
            width: 0.20,
            length: 0.355,
            stiffness: 3.1,
            edge: 425.0,
            drag: 32.0,
            loss: 0.020,
            bridge: (0.42, 0.47),
            air: 275.0,
            air_level: 1.5,
            distance,
            curve: SMALL,
        };
        match self {
            Model::Violin => base,
            Model::Viola => Shape {
                width: 0.24,
                length: 0.42,
                stiffness: 3.4,
                edge: 335.0,
                air: 220.0,
                curve: MIDDLE,
                ..base
            },
            Model::Cello => Shape {
                width: 0.42,
                length: 0.75,
                stiffness: 5.6,
                edge: 165.0,
                drag: 20.0,
                air: 98.0,
                curve: LARGE,
                ..base
            },
            Model::Bass => Shape {
                width: 0.64,
                length: 1.12,
                stiffness: 8.0,
                edge: 96.0,
                drag: 14.0,
                air: 60.0,
                curve: HUGE,
                ..base
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub model: Model,
    pub plucked: bool,
    pub legato: bool,
    pub gain: f32,
    pub tuning: f32,
    pub pressure: f32,
    pub position: f32,
    pub attack: f32,
    pub release: f32,
    pub dynamics: f32,
    pub grain: f32,
    pub vibrato: f32,
    pub vibrato_rate: f32,
    pub vibrato_delay: f32,
    pub glide: f32,
    pub players: u8,
    pub spread: f32,
    pub brightness: f32,
    pub ring: f32,
    pub distance: f32,
    pub width: f32,
    pub room: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            model: Model::Violin,
            plucked: false,
            legato: false,
            gain: 1.0,
            tuning: 440.0,
            pressure: 0.4,
            position: 0.45,
            attack: 0.06,
            release: 0.16,
            dynamics: 0.6,
            grain: 0.5,
            vibrato: 0.4,
            vibrato_rate: 5.6,
            vibrato_delay: 0.28,
            glide: 0.07,
            players: 1,
            spread: 0.5,
            brightness: 0.5,
            ring: 0.5,
            distance: 0.6,
            width: 1.0,
            room: 0.3,
        }
    }
}

struct Line {
    data: Box<[f32]>,
    at: usize,
}

impl Line {
    fn new() -> Self {
        Self { data: vec![0.0; LINE].into_boxed_slice(), at: 0 }
    }

    fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & (LINE - 1);
        self.data[self.at] = if x.abs() < 1.0e-15 { 0.0 } else { x };
    }

    fn tap(&self, delay: f32) -> f32 {
        let d = delay.clamp(1.0, (LINE - 4) as f32);
        let i = d as usize;
        let t = d - i as f32;
        let x = |k: usize| self.data[(self.at + LINE + 1 - i - k) & (LINE - 1)];
        let (a, b, c, e) = (self.data[(self.at + LINE + 2 - i) & (LINE - 1)], x(0), x(1), x(2));
        if i < 2 {
            return b + (c - b) * t;
        }
        let (m, p, q) = (t + 1.0, t - 1.0, t - 2.0);
        -a * t * p * q / 6.0 + b * m * p * q / 2.0 - c * m * t * q / 2.0 + e * m * t * p / 6.0
    }
}

struct Player {
    active: bool,
    held: bool,
    key: u8,
    order: u64,
    bridge: Line,
    nut: Line,
    low_b: f32,
    low_n: f32,
    pitch: f32,
    target: f32,
    speed: f32,
    wanted: f32,
    velocity: f32,
    bow: f32,
    slipping: bool,
    fresh: bool,
    age: f32,
    wait: f32,
    cents: f32,
    phase: f32,
    rate: f32,
    drift: f32,
    pan: f32,
    pluck: f32,
    level: f32,
}

impl Player {
    fn swing(&mut self, total: f32, to_bridge: f32) {
        let share = to_bridge / total;
        let height = self.speed / share;
        let wave = |ago: f32| height * ((share + 0.02 - ago / total).rem_euclid(1.0) - 0.5);
        for ago in 0..(total as usize + 8).min(LINE) {
            let at = (self.bridge.at + LINE - ago) & (LINE - 1);
            self.bridge.data[at] = wave(ago as f32 + 1.0);
            let at = (self.nut.at + LINE - ago) & (LINE - 1);
            self.nut.data[at] = -wave(ago as f32 + 1.0 + to_bridge);
        }
        self.low_b = wave(to_bridge);
        self.slipping = false;
    }
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    players: Vec<Player>,
    bodies: Vec<Body>,
    room: Room<8>,
    pedal: bool,
    held: Vec<u8>,
    order: u64,
    bend: f32,
    wheel: f32,
    expression: f32,
    touch: f32,
    noise: Rng,
    dc: [f32; 2],
    air: Biquad,
    gain: f32,
    wet: f32,
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let distance = settings.distance as f64;
        let mut room = Room::new(sample_rate, 0.0233, 0.0719);
        room.set_decay(0.6 + 2.6 * settings.room);
        room.set_tone(5000.0);
        let mut air = Biquad::default();
        air.high_pass(sample_rate, 1500.0, 0.6);
        Self {
            sample_rate,
            settings,
            players: (0..POOL)
                .map(|_| Player {
                    active: false,
                    held: false,
                    key: 0,
                    order: 0,
                    bridge: Line::new(),
                    nut: Line::new(),
                    low_b: 0.0,
                    low_n: 0.0,
                    pitch: 60.0,
                    target: 60.0,
                    speed: 0.0,
                    wanted: 0.0,
                    velocity: 0.0,
                    bow: 0.0,
                    slipping: false,
                    fresh: false,
                    age: 0.0,
                    wait: 0.0,
                    cents: 0.0,
                    phase: 0.0,
                    rate: 1.0,
                    drift: 0.0,
                    pan: 0.0,
                    pluck: 0.0,
                    level: 0.0,
                })
                .collect(),
            bodies: Model::ALL
                .iter()
                .enumerate()
                .map(|(i, m)| Body::new(sample_rate, m.shape(distance), 31 + i as u64))
                .collect(),
            room,
            pedal: false,
            held: Vec::with_capacity(128),
            order: 0,
            bend: 0.0,
            wheel: 0.0,
            expression: 1.0,
            touch: 0.0,
            noise: Rng::new(77),
            dc: [0.0; 2],
            air,
            gain: settings.gain,
            wet: settings.room,
        }
    }

    pub fn set(&mut self, settings: Settings) {
        if self.settings.room != settings.room {
            self.room.set_decay(0.6 + 2.6 * settings.room);
        }
        self.settings = settings;
    }

    pub fn reset(&mut self) {
        for p in &mut self.players {
            p.active = false;
            p.held = false;
        }
        for b in &mut self.bodies {
            b.reset();
        }
        self.held.clear();
        self.room.reset();
        self.pedal = false;
        self.dc = [0.0; 2];
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(key);
        }
        self.held.retain(|k| *k != key);
        self.held.push(key);
        let cfg = self.settings;
        if cfg.legato && !cfg.plucked {
            let mut moved = false;
            for p in self.players.iter_mut().filter(|p| p.active && p.held) {
                p.key = key;
                p.target = key as f32;
                p.velocity = p.velocity * 0.5 + velocity * 0.5;
                p.age = p.age.min(0.1);
                moved = true;
            }
            if moved {
                return;
            }
        }
        for p in self.players.iter_mut().filter(|p| p.active && p.key == key) {
            p.held = false;
        }
        let count = cfg.players.clamp(1, 8) as usize;
        for i in 0..count {
            self.order += 1;
            let slot = self
                .players
                .iter()
                .enumerate()
                .min_by_key(|(_, p)| (p.active, p.held, p.order))
                .map_or(0, |(i, _)| i);
            let solo = i == 0;
            let loose = if solo { 0.15 } else { cfg.spread };
            let p = &mut self.players[slot];
            p.active = true;
            p.held = true;
            p.key = key;
            p.order = self.order;
            p.bridge.data.fill(0.0);
            p.nut.data.fill(0.0);
            p.low_b = 0.0;
            p.low_n = 0.0;
            p.pitch = key as f32;
            p.target = key as f32;
            p.speed = 0.0;
            p.velocity = velocity;
            p.bow = 0.0;
            p.slipping = true;
            p.fresh = true;
            p.age = 0.0;
            p.wait = if solo { 0.0 } else { 0.035 * loose * (1.0 + self.noise.bipolar() as f32) };
            p.cents = 11.0 * loose * self.noise.gauss() as f32;
            p.phase = self.noise.bipolar() as f32 * 0.5 + 0.5;
            p.rate = 1.0 + 0.12 * loose * self.noise.bipolar() as f32;
            p.drift = 0.0;
            p.pan = if count == 1 { 0.0 } else { 2.0 * i as f32 / (count - 1) as f32 - 1.0 };
            p.pluck = if cfg.plucked { 1.0 } else { 0.0 };
            p.level = 0.0;
        }
    }

    pub fn note_off(&mut self, key: u8) {
        self.held.retain(|k| *k != key);
        if self.settings.legato
            && !self.settings.plucked
            && let Some(back) = self.held.last().copied()
        {
            for p in self.players.iter_mut().filter(|p| p.held && p.key == key) {
                p.key = back;
                p.target = back as f32;
            }
            return;
        }
        for p in self.players.iter_mut().filter(|p| p.key == key) {
            p.held = false;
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

    pub fn set_expression(&mut self, value: f32) {
        self.expression = value;
    }

    pub fn aftertouch(&mut self, value: f32) {
        self.touch = value;
    }

    pub fn all_notes_off(&mut self) {
        self.pedal = false;
        self.held.clear();
        for p in &mut self.players {
            p.held = false;
        }
    }

    pub fn active(&self) -> usize {
        self.players.iter().filter(|p| p.active).count()
    }

    pub fn string(&self, i: usize) -> f32 {
        let open = self.settings.model.open();
        let mut out = 0.0f32;
        for p in self.players.iter().filter(|p| p.active) {
            let key = p.key.max(open[0]);
            let on = (0..4).rev().find(|s| key >= open[*s]).unwrap_or(0);
            if on == i {
                let glow = (p.level * 2.5).clamp(0.0, 0.98);
                if glow > out.fract() {
                    out = (key - open[i]) as f32 + glow;
                }
            }
        }
        out
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            self.block(l, r);
        }
    }

    fn block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let cfg = self.settings;
        let rate = self.sample_rate * OVER as f32;
        let dt = n as f32 / self.sample_rate;
        let mut mix = [0.0f32; BLOCK];
        let mut wide = [[0.0f32; BLOCK]; 2];
        let beta = 0.055 + 0.15 * cfg.position;
        let force = (cfg.pressure + 0.4 * self.touch).clamp(0.0, 1.0);
        let press = 0.22 + 0.55 * force;
        let depth = (cfg.vibrato + self.wheel).min(1.6) * 0.32;
        let share = 1.0 / (cfg.players.max(1) as f32).sqrt();
        for p in self.players.iter_mut().filter(|p| p.active) {
            if p.wait > 0.0 {
                p.wait -= dt;
                continue;
            }
            p.age += dt;
            let bowing = (p.held || self.pedal) && !cfg.plucked;
            let slide = 1.0 - (-dt / (cfg.glide * 0.35).max(0.002)).exp();
            p.pitch += (p.target - p.pitch) * slide;
            p.phase = (p.phase + cfg.vibrato_rate * p.rate * dt).fract();
            p.drift += -p.drift * dt * 4.0 + self.noise.bipolar() as f32 * dt.sqrt() * 0.12;
            let grow = ((p.age - cfg.vibrato_delay) / 0.35).clamp(0.0, 1.0);
            let sway = (p.phase * TAU).sin() - 0.35;
            let note = p.pitch
                + self.bend
                + p.cents * 0.01
                + p.drift * 0.03
                + depth * grow * grow * sway;
            let freq = cfg.tuning * 2.0f32.powf((note - 69.0) / 12.0);
            let hard = 10.0f32.powf((p.velocity - 1.0) * (6.0 + 26.0 * cfg.dynamics) / 20.0);
            let swell = 0.82 + 0.18 * (p.age / 0.35).min(1.0) + 0.06 * p.drift;
            p.wanted = if bowing { 0.30 * hard * self.expression.max(0.02) * swell } else { 0.0 };
            let time = if bowing { cfg.attack.max(0.004) } else { cfg.release.max(0.01) };
            let ease = 1.0 - (-(OVER as f32) * 0.5 / (time * rate * 0.6)).exp();
            let lift = 1.0 - (-(OVER as f32) * 0.5 / (0.035 * rate)).exp();
            let cutoff = (1900.0 + 5200.0 * cfg.brightness) * (freq / 440.0).max(0.25).powf(0.3);
            let pole = (-TAU * cutoff / rate).exp();
            let lag = {
                let w = TAU * freq / rate;
                (pole * w.sin()).atan2(1.0 - pole * w.cos()) / w
            };
            let total = rate / freq - lag + 0.45;
            let to_bridge = (total * beta).max(1.5);
            let to_nut = (total - to_bridge).max(1.5);
            let ringing = p.held || self.pedal;
            let seconds = if ringing { 0.5 + 3.5 * cfg.ring } else { 0.12 + 0.5 * cfg.ring };
            let keep = 10.0f32.powf(-3.0 / (seconds * freq)).min(0.9995);
            let grit = 0.10 * cfg.grain;
            let bite = press * (1.0 + 0.9 * (-p.age / 0.05).exp());
            if std::mem::take(&mut p.fresh) && bowing {
                p.speed = p.wanted * START;
                p.swing(total, to_bridge);
            }
            let mut peak = 0.0f32;
            for i in 0..n {
                let mut sum = 0.0;
                for _ in 0..OVER {
                    p.speed += (p.wanted - p.speed) * ease;
                    p.bow += ((bowing as u8 as f32) - p.bow) * lift;
                    let from_bridge = p.bridge.tap(to_bridge);
                    let from_nut = p.nut.tap(to_nut);
                    p.low_b = from_bridge + (p.low_b - from_bridge) * pole;
                    let back = -p.low_b * keep;
                    let nut = -from_nut;
                    let history = back + nut;
                    let mut push = 0.0;
                    if p.pluck > 0.0 {
                        let t = 1.0 - p.pluck;
                        push = (t * TAU * 0.5).sin().powi(2) * hard * 2.2;
                        p.pluck -= freq.max(300.0) * 0.9 / rate;
                    } else if p.bow > 1.0e-3 {
                        let rough = 1.0 + grit * self.noise.bipolar() as f32;
                        let bow = p.speed * rough;
                        let weight = bite * p.bow * p.speed.max(1.0e-4) / ((STICK - SLIDE) * beta);
                        let gap = bow - history;
                        let d = gap.abs();
                        let base = d - weight * SLIDE;
                        let half = base - SLIP_SPEED;
                        let inside =
                            half * half + 4.0 * SLIP_SPEED * (base - weight * (STICK - SLIDE));
                        let slip = if inside > 0.0 { 0.5 * (half + inside.sqrt()) } else { -1.0 };
                        let loose = d > weight * STICK || (p.slipping && slip > 0.0);
                        push = if loose && slip > 0.0 { gap.signum() * (d - slip) } else { gap };
                        p.slipping = loose && slip > 0.0;
                    }
                    p.bridge.push(nut + push);
                    p.nut.push(back + push);
                    sum += from_bridge;
                }
                let y = sum / OVER as f32 * beta * 5.0 * share;
                peak = peak.max(y.abs());
                mix[i] += y;
                wide[0][i] += y * p.pan;
            }
            p.level = peak.max(p.level * 0.9);
            if !bowing && p.pluck <= 0.0 && p.level < 1.0e-5 && p.age > 0.05 {
                p.active = false;
            }
        }

        let mut l = [0.0f32; BLOCK];
        let mut r = [0.0f32; BLOCK];
        for x in &mut mix[..n] {
            self.dc[0] += 0.002 * (*x - self.dc[0]);
            *x -= self.dc[0];
        }
        let which = Model::ALL.iter().position(|m| *m == cfg.model).unwrap_or(0);
        self.bodies[which].render(&mix[..n], &mut l[..n], &mut r[..n]);
        let glide = 1.0 - (-dt / 0.02).exp();
        self.gain += (cfg.gain - self.gain) * glide;
        self.wet += (cfg.room - self.wet) * glide;
        for i in 0..n {
            self.dc[1] += 0.25 * (wide[0][i] - self.dc[1]);
            let edge = self.air.process(mix[i]) * 0.022;
            let pan = self.dc[1] * 0.30;
            let mid = (l[i] + r[i]) * 0.5 + edge;
            let side = ((l[i] - r[i]) * 0.5 + pan) * cfg.width;
            let (a, b) = ((mid - side) * OUTPUT, (mid + side) * OUTPUT);
            let (wa, wb) = self.room.process(a, b);
            left[i] = limit((a + wa * self.wet) * self.gain);
            right[i] = limit((b + wb * self.wet) * self.gain);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repeats(key: u8, velocity: f32, model: Model) -> (f32, f32) {
        let rate = 48_000.0;
        let cfg = Settings { model, vibrato: 0.0, room: 0.0, ..Settings::default() };
        let mut engine = Engine::new(rate, cfg);
        engine.note_on(key, velocity);
        let (mut l, mut r) = (vec![0.0f32; 38_400], vec![0.0f32; 38_400]);
        engine.render(&mut l, &mut r);
        let x: Vec<f32> = l.iter().zip(&r).map(|(a, b)| a + b).collect();
        let x: Vec<f32> = x.windows(2).map(|w| w[1] - 0.95 * w[0]).collect();
        let x = &x[28_000..];
        let period = rate / (440.0 * 2.0f32.powf((key as f32 - 69.0) / 12.0));
        let alike = |lag: usize| {
            let n = x.len() - lag;
            let (mut both, mut a, mut b) = (0.0f32, 0.0f32, 0.0f32);
            for i in 0..n {
                both += x[i] * x[i + lag];
                a += x[i] * x[i];
                b += x[i + lag] * x[i + lag];
            }
            both / (a * b).sqrt()
        };
        let best = |lag: f32| {
            let near = (lag * 0.97) as usize..=(lag * 1.03).ceil() as usize;
            near.map(alike).fold(-1.0, f32::max)
        };
        (best(period), best(period * 0.5))
    }

    #[test]
    fn notes_keep_their_octave() {
        let ranges = [(Model::Violin, 55..=84), (Model::Viola, 48..=79), (Model::Cello, 36..=72)];
        std::thread::scope(|scope| {
            for (model, keys) in ranges {
                for velocity in [0.15, 0.6, 1.0] {
                    let keys = keys.clone();
                    scope.spawn(move || {
                        for key in keys {
                            let (whole, half) = repeats(key, velocity, model);
                            assert!(whole > 0.6 && half < whole * 0.96, "{model:?} {key} {velocity}: {whole} {half}");
                        }
                    });
                }
            }
        });
    }
}
