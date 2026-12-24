use crate::filters::Biquad;
use crate::kernels::BLOCK;
use crate::limit;
use crate::math::Rng;
use crate::room::Room;
use std::f32::consts::TAU;

pub const FIRST_KEY: u8 = 34;
pub const LAST_KEY: u8 = 105;
const POOL: usize = 24;
const LINE: usize = 8192;
const OVER: usize = 2;
const SOUND: f32 = 345.0;
const OUTPUT: f32 = 0.5;
const HELP: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Model {
    #[default]
    Flute,
    Piccolo,
    Clarinet,
    BassClarinet,
    Oboe,
    Bassoon,
    SopranoSax,
    AltoSax,
    TenorSax,
    BaritoneSax,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bore {
    Open,
    Closed,
    Cone,
}

struct Build {
    bore: Bore,
    range: (u8, u8),
    lattice: f32,
    apex: f32,
    reed: f32,
    grip: f32,
    hiss: f32,
    jaw: f32,
    shade: f32,
    hold: f32,
    damp: f32,
    level: f32,
    colour: &'static [(f32, f32, f32)],
}

const FLUTE: Build = Build {
    bore: Bore::Open,
    range: (59, 98),
    lattice: 2300.0,
    apex: 0.0,
    reed: 0.0,
    grip: 0.0,
    hiss: 1.0,
    jaw: 0.35,
    shade: 0.15,
    hold: 0.35,
    damp: 1.1,
    level: 0.5,
    colour: &[(800.0, 0.8, 2.0), (3500.0, 0.7, -3.0)],
};
const CLARINET: Build = Build {
    bore: Bore::Closed,
    range: (50, 94),
    lattice: 1500.0,
    apex: 0.0,
    reed: 2300.0,
    grip: 0.42,
    hiss: 0.35,
    jaw: 0.5,
    shade: 0.08,
    hold: 0.35,
    damp: 1.1,
    level: 2.2,
    colour: &[(1100.0, 0.9, 1.5), (3000.0, 1.0, 2.0)],
};
const ALTO: Build = Build {
    bore: Bore::Cone,
    range: (49, 81),
    lattice: 1250.0,
    apex: 0.125,
    reed: 1900.0,
    grip: 0.65,
    hiss: 0.6,
    jaw: 1.0,
    shade: 0.05,
    hold: 0.92,
    damp: 2.2,
    level: 1.2,
    colour: &[(650.0, 1.0, 3.0), (1500.0, 1.2, 2.5), (3200.0, 1.0, 3.0)],
};

impl Model {
    pub const ALL: [Model; 10] = [
        Model::Flute,
        Model::Piccolo,
        Model::Clarinet,
        Model::BassClarinet,
        Model::Oboe,
        Model::Bassoon,
        Model::SopranoSax,
        Model::AltoSax,
        Model::TenorSax,
        Model::BaritoneSax,
    ];

    pub fn range(self) -> (u8, u8) {
        self.build().range
    }

    fn build(self) -> Build {
        match self {
            Model::Flute => FLUTE,
            Model::Piccolo => Build {
                range: (74, 105),
                lattice: 4000.0,
                level: 0.6,
                colour: &[(1600.0, 0.8, 2.0)],
                ..FLUTE
            },
            Model::Clarinet => CLARINET,
            Model::BassClarinet => Build {
                range: (34, 77),
                lattice: 900.0,
                reed: 1500.0,
                level: 1.8,
                colour: &[(300.0, 0.8, 2.5), (1500.0, 1.0, 2.0)],
                ..CLARINET
            },
            Model::Oboe => Build {
                range: (58, 91),
                lattice: 1500.0,
                apex: 0.085,
                reed: 3200.0,
                grip: 0.6,
                hiss: 0.25,
                jaw: 0.6,
                level: 1.5,
                colour: &[(1100.0, 1.6, 7.0), (2900.0, 1.4, 5.0), (400.0, 0.8, -3.0)],
                ..ALTO
            },
            Model::Bassoon => Build {
                range: (34, 74),
                lattice: 600.0,
                apex: 0.26,
                reed: 1600.0,
                grip: 0.65,
                hiss: 0.25,
                jaw: 0.6,
                level: 0.95,
                colour: &[(480.0, 1.6, 7.0), (1150.0, 1.4, 3.0), (2500.0, 0.8, -4.0)],
                ..ALTO
            },
            Model::SopranoSax => Build {
                range: (56, 88),
                lattice: 1700.0,
                apex: 0.085,
                reed: 2500.0,
                colour: &[(900.0, 1.0, 3.0), (2100.0, 1.2, 3.0), (3800.0, 1.0, 2.0)],
                ..ALTO
            },
            Model::AltoSax => ALTO,
            Model::TenorSax => Build {
                range: (44, 76),
                lattice: 950.0,
                apex: 0.17,
                reed: 1600.0,
                hiss: 0.8,
                colour: &[(480.0, 1.0, 3.0), (1200.0, 1.2, 3.0), (2700.0, 1.0, 3.0)],
                ..ALTO
            },
            Model::BaritoneSax => Build {
                range: (36, 69),
                lattice: 700.0,
                apex: 0.25,
                reed: 1300.0,
                hiss: 0.7,
                colour: &[(320.0, 1.0, 3.0), (900.0, 1.2, 3.0), (2200.0, 1.0, 3.0)],
                ..ALTO
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub model: Model,
    pub legato: bool,
    pub gain: f32,
    pub tuning: f32,
    pub breath: f32,
    pub embouchure: f32,
    pub dynamics: f32,
    pub air: f32,
    pub keys: f32,
    pub growl: f32,
    pub attack: f32,
    pub release: f32,
    pub glide: f32,
    pub scoop: f32,
    pub vibrato: f32,
    pub vibrato_rate: f32,
    pub vibrato_delay: f32,
    pub players: u8,
    pub spread: f32,
    pub brightness: f32,
    pub width: f32,
    pub room: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            model: Model::Flute,
            legato: false,
            gain: 1.0,
            tuning: 440.0,
            breath: 0.5,
            embouchure: 0.5,
            dynamics: 0.6,
            air: 0.4,
            keys: 0.4,
            growl: 0.0,
            attack: 0.035,
            release: 0.09,
            glide: 0.03,
            scoop: 0.0,
            vibrato: 0.35,
            vibrato_rate: 5.2,
            vibrato_delay: 0.35,
            players: 1,
            spread: 0.5,
            brightness: 0.5,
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

    fn clear(&mut self) {
        self.data.fill(0.0);
    }

    fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & (LINE - 1);
        self.data[self.at] = if x.abs() < 1.0e-15 { 0.0 } else { x };
    }

    fn tap(&self, delay: f32) -> f32 {
        let d = delay.clamp(2.0, (LINE - 4) as f32);
        let i = d as usize;
        let t = d - i as f32;
        let x = |k: usize| self.data[(self.at + LINE + 2 - i - k) & (LINE - 1)];
        let (m, p, q) = (t + 1.0, t - 1.0, t - 2.0);
        -x(0) * t * p * q / 6.0 + x(1) * m * p * q / 2.0 - x(2) * m * t * q / 2.0 + x(3) * m * t * p / 6.0
    }
}

struct Voice {
    active: bool,
    held: bool,
    fresh: bool,
    key: u8,
    order: u64,
    tube: Line,
    apex: Line,
    low: [f32; 3],
    beat: [f32; 2],
    tone: [f32; 2],
    spin: f32,
    trim: f32,
    settle: f32,
    reed: [f32; 2],
    last: f32,
    jet: f32,
    calm: f32,
    hiss: [f32; 2],
    bell: [f32; 2],
    pitch: f32,
    target: f32,
    mouth: f32,
    tongue: f32,
    velocity: f32,
    age: f32,
    wait: f32,
    cents: f32,
    phase: f32,
    growl: f32,
    rate: f32,
    drift: f32,
    pan: f32,
    level: f32,
}

impl Voice {
    fn new() -> Self {
        Self {
            active: false,
            held: false,
            fresh: false,
            key: 0,
            order: 0,
            tube: Line::new(),
            apex: Line::new(),
            low: [0.0; 3],
            beat: [0.0; 2],
            tone: [0.0; 2],
            spin: 0.0,
            trim: 0.0,
            settle: 1.0,
            reed: [0.0; 2],
            last: 0.0,
            jet: 0.0,
            calm: 0.0,
            hiss: [0.0; 2],
            bell: [0.0; 2],
            pitch: 60.0,
            target: 60.0,
            mouth: 0.0,
            tongue: 0.0,
            velocity: 0.0,
            age: 0.0,
            wait: 0.0,
            cents: 0.0,
            phase: 0.0,
            growl: 0.0,
            rate: 1.0,
            drift: 0.0,
            pan: 0.0,
            level: 0.0,
        }
    }
}

struct Click {
    ring: [[f32; 2]; 3],
    turn: [[f32; 2]; 3],
}

impl Click {
    fn new(rate: f32) -> Self {
        let turn = [(610.0, 90.0), (1370.0, 140.0), (2650.0, 230.0)].map(|(f, fall): (f32, f32)| {
            let g = (-fall / rate).exp();
            [g * (TAU * f / rate).cos(), g * (TAU * f / rate).sin()]
        });
        Self { ring: [[0.0; 2]; 3], turn }
    }

    fn hit(&mut self, force: f32, noise: &mut Rng) {
        for z in &mut self.ring {
            z[0] += force * (0.7 + 0.5 * noise.bipolar() as f32);
        }
    }

    fn next(&mut self) -> f32 {
        let mut sum = 0.0;
        for (z, r) in self.ring.iter_mut().zip(&self.turn) {
            *z = [z[0] * r[0] - z[1] * r[1], z[0] * r[1] + z[1] * r[0]];
            sum += z[1];
        }
        sum
    }
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    voices: Vec<Voice>,
    colour: [[Biquad; 3]; 2],
    painted: Option<Model>,
    trims: [f32; 128],
    click: Click,
    room: Room<8>,
    pedal: bool,
    held: Vec<u8>,
    order: u64,
    bend: f32,
    wheel: f32,
    expression: f32,
    touch: f32,
    noise: Rng,
    gain: f32,
    wet: f32,
}

fn lag(pole: f32, w: f32) -> f32 {
    (pole * w.sin()).atan2(1.0 - pole * w.cos()) / w
}

fn shelf(pole: f32, share: f32, w: f32) -> f32 {
    let (re, im) = (1.0 - pole * w.cos(), pole * w.sin());
    let size = re * re + im * im;
    let (a, b) = ((1.0 - pole) * re / size, -(1.0 - pole) * im / size);
    -(share * b).atan2(1.0 - share + share * a) / w
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let mut room = Room::new(sample_rate, 0.0211, 0.0687);
        room.set_decay(0.6 + 2.4 * settings.room);
        room.set_tone(5500.0);
        Self {
            sample_rate,
            settings,
            voices: (0..POOL).map(|_| Voice::new()).collect(),
            colour: Default::default(),
            painted: None,
            trims: [0.0; 128],
            click: Click::new(sample_rate),
            room,
            pedal: false,
            held: Vec::with_capacity(128),
            order: 0,
            bend: 0.0,
            wheel: 0.0,
            expression: 1.0,
            touch: 0.0,
            noise: Rng::new(1846),
            gain: settings.gain,
            wet: settings.room,
        }
    }

    pub fn range(&self) -> (u8, u8) {
        self.settings.model.range()
    }

    pub fn set(&mut self, settings: Settings) {
        if self.settings.room != settings.room {
            self.room.set_decay(0.6 + 2.4 * settings.room);
        }
        self.settings = settings;
    }

    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.active = false;
            v.held = false;
        }
        self.click.ring = [[0.0; 2]; 3];
        self.held.clear();
        self.room.reset();
        self.pedal = false;
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(key);
        }
        self.held.retain(|k| *k != key);
        self.held.push(key);
        let cfg = self.settings;
        self.click.hit(0.02 * cfg.keys, &mut self.noise);
        if cfg.legato {
            let mut moved = false;
            for v in self.voices.iter_mut().filter(|v| v.active && v.held) {
                v.key = key;
                v.target = key as f32;
                v.settle = 1.0;
                v.trim = self.trims[key as usize & 127];
                v.velocity = v.velocity * 0.4 + velocity * 0.6;
                moved = true;
            }
            if moved {
                return;
            }
        }
        for v in self.voices.iter_mut().filter(|v| v.active && (v.key == key || cfg.legato)) {
            v.held = false;
        }
        let count = cfg.players.clamp(1, 4) as usize;
        for i in 0..count {
            self.order += 1;
            let slot = self
                .voices
                .iter()
                .enumerate()
                .min_by_key(|(_, v)| (v.active, v.held, v.order))
                .map_or(0, |(i, _)| i);
            let loose = if i == 0 { 0.12 } else { cfg.spread };
            let v = &mut self.voices[slot];
            v.tube.clear();
            v.apex.clear();
            v.low = [0.0; 3];
            v.beat = [0.0; 2];
            v.tone = [0.0; 2];
            v.trim = self.trims[key as usize & 127];
            v.settle = 1.0;
            v.reed = [1.0, 0.0];
            v.last = 0.0;
            v.jet = 0.0;
            v.calm = 0.0;
            v.hiss = [0.0; 2];
            v.bell = [0.0; 2];
            v.active = true;
            v.held = true;
            v.fresh = true;
            v.key = key;
            v.order = self.order;
            v.target = key as f32;
            v.pitch = key as f32 - 2.0 * cfg.scoop;
            v.mouth = 0.0;
            v.tongue = 1.0;
            v.velocity = velocity;
            v.age = 0.0;
            v.wait = if i == 0 { 0.0 } else { 0.03 * loose * (1.0 + self.noise.bipolar() as f32) };
            v.cents = 9.0 * loose * self.noise.gauss() as f32;
            v.phase = self.noise.bipolar() as f32 * 0.5 + 0.5;
            v.growl = 0.0;
            v.rate = 1.0 + 0.12 * loose * self.noise.bipolar() as f32;
            v.drift = 0.0;
            v.pan = if count == 1 { 0.0 } else { 2.0 * i as f32 / (count - 1) as f32 - 1.0 };
            v.level = 0.0;
        }
    }

    pub fn note_off(&mut self, key: u8) {
        self.held.retain(|k| *k != key);
        if self.voices.iter().any(|v| v.active && v.held && v.key == key) {
            self.click.hit(0.012 * self.settings.keys, &mut self.noise);
        }
        if self.settings.legato && let Some(back) = self.held.last().copied() {
            for v in self.voices.iter_mut().filter(|v| v.held && v.key == key) {
                v.key = back;
                v.target = back as f32;
            }
            return;
        }
        for v in self.voices.iter_mut().filter(|v| v.key == key) {
            v.held = false;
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
        for v in &mut self.voices {
            v.held = false;
        }
    }

    pub fn active(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    pub fn glow(&self, key: u8) -> f32 {
        let own = self.voices.iter().filter(|v| v.active && v.key == key);
        own.fold(0.0, |g, v| g.max((v.level * 2.0).min(1.0)))
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            self.block(l, r);
        }
    }

    fn paint(&mut self, build: &Build, model: Model) {
        if self.painted == Some(model) {
            return;
        }
        self.painted = Some(model);
        self.trims = [0.0; 128];
        for side in &mut self.colour {
            for (i, band) in side.iter_mut().enumerate() {
                let (f, q, db) = build.colour.get(i).copied().unwrap_or((1000.0, 1.0, 0.0));
                band.peak(self.sample_rate, f, q, db);
            }
        }
    }

    fn block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let cfg = self.settings;
        let build = cfg.model.build();
        self.paint(&build, cfg.model);
        let rate = self.sample_rate * OVER as f32;
        let dt = n as f32 / self.sample_rate;
        let mut mix = [[0.0f32; BLOCK]; 2];
        let share = 1.0 / (cfg.players.max(1) as f32).sqrt();
        let depth = (cfg.vibrato + self.wheel + 0.6 * self.touch).min(1.6);
        for v in self.voices.iter_mut().filter(|v| v.active) {
            if v.wait > 0.0 {
                v.wait -= dt;
                continue;
            }
            v.age += dt;
            let blowing = v.held || self.pedal;
            let slide = 1.0 - (-dt / (cfg.glide * 0.35 + 0.06 * cfg.scoop).max(0.002)).exp();
            v.pitch += (v.target - v.pitch) * slide;
            v.phase = (v.phase + cfg.vibrato_rate * v.rate * dt).fract();
            v.drift += -v.drift * dt * 4.0 + self.noise.bipolar() as f32 * dt.sqrt() * 0.12;
            let grow = ((v.age - cfg.vibrato_delay) / 0.4).clamp(0.0, 1.0);
            let sway = (v.phase * TAU).sin() * depth * grow * grow;
            let note = v.pitch + self.bend + v.cents * 0.01 + v.drift * 0.035 + 0.30 * build.jaw * sway;
            let freq = cfg.tuning * 2.0f32.powf((note - 69.0) / 12.0);
            let force = (v.velocity * (0.35 + 0.65 * self.expression)).clamp(0.02, 1.0);
            let blow = (0.25 + 0.75 * force) * (0.7 + 0.6 * cfg.breath);
            let puff = 1.0 + (1.0 - build.jaw) * 0.16 * sway + 0.05 * v.drift;
            let loud = 10.0f32.powf((force - 1.0) * (4.0 + 24.0 * cfg.dynamics) / 20.0) * puff;
            let time = if blowing { cfg.attack.max(0.003) } else { cfg.release.max(0.01) };
            let ease = 1.0 - (-2.5 / (time * rate)).exp();
            let wanted = if blowing { puff } else { 0.0 };
            v.tongue *= (-dt / 0.012).exp();
            let growl = cfg.growl * ((freq - 80.0) / 22.0).clamp(0.0, 1.0);
            let grow_step = (55.0 + freq * 0.17) * TAU / rate;
            let lattice = build.lattice * (0.6 + 0.8 * cfg.brightness) * (0.8 + 0.4 * force);
            let w = TAU * freq / rate;
            let pole = (-w * (lattice / freq).max(2.2) * 1.6).exp();
            let near = (-w * 1.6).exp();
            let depth = ((64.0 - freq) / 8.0).clamp(0.0, 1.0);
            v.settle *= (-dt / (0.032 + 0.088 * depth)).exp();
            let shade = (build.shade + build.hold * v.settle.sqrt()).min(0.97);
            let losses = 2.0 * lag(pole, w) + shelf(near, shade, w) - v.trim * rate / freq;
            let bell = 1.0 - (-TAU * (lattice * freq).sqrt().max(freq * 1.2) / rate).exp();
            let hiss = cfg.air * build.hiss * (0.5 + 0.9 * (1.0 - force)) * 0.5;
            let rough = 1.0 - (-TAU * (freq * 2.5).clamp(1200.0, 5000.0) / rate).exp();
            let mut peak = 0.0f32;
            let span = rate / freq;
            let smooth = 1.0 - (-w * (1.5 + 2.0 * cfg.embouchure)).exp();
            let travel = span * 0.44 - lag(1.0 - smooth, w);
            let apex = (2.0 * build.apex / SOUND * freq).clamp(0.265, 0.30);
            let spring = TAU * build.reed.max(freq * 3.5) * (0.75 + 0.5 * cfg.embouchure) / rate;
            let deep = ((110.0 - freq) / 30.0).clamp(0.0, 1.0);
            let step = 1.0 - (-w * (0.25 - 0.17 * deep)).exp();
            let before = v.tone;
            for i in 0..n {
                let mut sum = 0.0;
                for _ in 0..OVER {
                    v.mouth += (wanted - v.mouth) * ease;
                    v.growl = (v.growl + grow_step) % TAU;
                    let rasp = 1.0 + growl * 0.55 * v.growl.sin();
                    let white = self.noise.bipolar() as f32;
                    v.hiss[0] += rough * (white - v.hiss[0]);
                    let mouth = v.mouth * rasp;
                    let throat = v.mouth * HELP * v.settle * v.spin.sin();
                    let wind = v.hiss[0] * (hiss + 0.5 * v.tongue * build.hiss) * v.mouth;
                    let back = |x: f32, low: &mut [f32; 3]| {
                        low[0] = x + (low[0] - x) * pole;
                        low[1] = low[0] + (low[1] - low[0]) * pole;
                        low[2] = low[1] + (low[2] - low[1]) * near;
                        low[1] + (low[2] - low[1]) * shade
                    };
                    let p = match build.bore {
                        Bore::Open => {
                            let q = 0.96 * back(v.tube.tap(span - losses), &mut v.low);
                            let late = -v.tube.tap(span - losses + travel);
                            v.jet += smooth * (late - v.jet);
                            let lean = 0.35 + 0.8 * cfg.embouchure;
                            let drive = 2.0 + 4.0 * blow;
                            let jet = (drive * (v.jet + wind * 0.5) + lean).tanh() - lean.tanh();
                            v.calm += 0.0008 * (jet - v.calm);
                            let p = q + throat * 0.2 + mouth * 0.24 * (jet - v.calm) + wind * 0.10;
                            v.tube.push(p);
                            p * 0.8 + p * p / (0.5 + p.abs()) * (0.1 + 0.7 * blow) + wind * 0.25
                        }
                        Bore::Closed | Bore::Cone => {
                            let gamma = mouth * (0.42 + 0.38 * blow) + wind * 0.12 + throat;
                            let grip = build.grip * (1.25 - 0.5 * cfg.embouchure);
                            let (incoming, half, share) = if build.bore == Bore::Closed {
                                let q = -0.97 * back(v.tube.tap(span * 0.5 - losses), &mut v.low);
                                (2.0 * q, 1.0, 0.0)
                            } else {
                                let a = -0.97 * back(v.tube.tap(span * (1.0 - apex) - losses), &mut v.low);
                                let b = -0.985 * v.apex.tap(span * apex);
                                v.last = b;
                                (a + b, 0.5, 1.0)
                            };
                            let flow = grip * half * v.reed[0].max(0.0);
                            let gap = gamma - incoming;
                            let root = 0.5 * (-flow + (flow * flow + 4.0 * gap.abs()).sqrt());
                            let across = gap.signum() * root * root;
                            let p = gamma - across;
                            let aim = 1.0 - across;
                            v.reed[1] += spring * (spring * (aim - v.reed[0]) - build.damp * v.reed[1]);
                            v.reed[0] = (v.reed[0] + v.reed[1]).max(-0.02);
                            if v.reed[0] < 0.0 {
                                v.reed[1] *= 0.3;
                            }
                            let out = if share == 0.0 {
                                p - incoming * 0.5
                            } else {
                                let b = v.last;
                                let a = incoming - b;
                                v.apex.push(p - b);
                                p - a
                            };
                            v.tube.push(out);
                            out + wind * 0.12
                        }
                    };
                    v.spin = (v.spin + w) % TAU;
                    let (sin, cos) = v.spin.sin_cos();
                    v.beat[0] += step * (p * cos - v.beat[0]);
                    v.beat[1] -= step * (p * sin + v.beat[1]);
                    v.tone[0] += step * (v.beat[0] - v.tone[0]);
                    v.tone[1] += step * (v.beat[1] - v.tone[1]);
                    v.bell[0] += bell * (p - v.bell[0]);
                    sum += (p - v.bell[0]) + 0.18 * (p - v.bell[1]);
                    v.bell[1] += 0.0015 * (p - v.bell[1]);
                }
                let y = sum / OVER as f32 * loud * share * build.level;
                peak = peak.max(y.abs());
                mix[0][i] += y * (1.0 - 0.6 * v.pan);
                mix[1][i] += y * (1.0 + 0.6 * v.pan);
            }
            let turn = (v.tone[1] * before[0] - v.tone[0] * before[1])
                .atan2(v.tone[0] * before[0] + v.tone[1] * before[1]);
            let strong = v.tone[0].hypot(v.tone[1]) > 0.01;
            if strong && blowing && v.age > 0.02 && (v.pitch - v.target).abs() < 0.05 {
                let off = (turn / (TAU * freq * dt)).clamp(-0.06, 0.06);
                let pace = if v.age < 0.3 { 0.05 } else { 0.12 };
                let pace = pace + (0.3 - pace) * deep;
                v.trim = (v.trim + off * dt / pace).clamp(-0.2, 0.2);
                if v.age > 0.15 {
                    self.trims[v.key as usize & 127] += 0.1 * (-self.trims[v.key as usize & 127] + v.trim);
                }
            }
            v.level = peak.max(v.level * 0.9);
            if !blowing && v.level < 1.0e-5 && v.age > 0.05 {
                v.active = false;
            }
        }
        let glide = 1.0 - (-dt / 0.02).exp();
        self.gain += (cfg.gain - self.gain) * glide;
        self.wet += (cfg.room - self.wet) * glide;
        for i in 0..n {
            let click = self.click.next();
            let mut out = [mix[0][i] + click, mix[1][i] + click];
            for (x, bands) in out.iter_mut().zip(&mut self.colour) {
                for band in bands {
                    *x = band.process(*x);
                }
            }
            let (mid, side) = ((out[0] + out[1]) * 0.5, (out[1] - out[0]) * 0.5 * cfg.width);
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

    fn play(engine: &mut Engine, seconds: f32) -> Vec<f32> {
        let n = (engine.sample_rate * seconds) as usize;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        engine.render(&mut l, &mut r);
        l.iter().zip(&r).map(|(a, b)| a + b).collect()
    }

    fn alike(x: &[f32], lag: f32) -> f32 {
        let near = (lag * 0.99).floor() as usize..=(lag * 1.01).ceil() as usize;
        near.map(|lag| {
            let (mut both, mut a, mut b) = (0.0f32, 0.0f32, 0.0f32);
            for i in 0..x.len() - lag {
                both += x[i] * x[i + lag];
                a += x[i] * x[i];
                b += x[i + lag] * x[i + lag];
            }
            both / (a * b).sqrt().max(1.0e-12)
        })
        .fold(-1.0, f32::max)
    }

    fn check(engine: &mut Engine, key: u8, what: &str) {
        let x = play(engine, 0.6);
        let x = &x[x.len() * 2 / 3..];
        let period = engine.sample_rate / (440.0 * 2.0f32.powf((key as f32 - 69.0) / 12.0));
        let (whole, half) = (alike(x, period), alike(x, period * 0.5));
        assert!(whole > 0.8 && half < whole * 0.985, "{what} {key}: {whole} {half}");
    }

    fn everywhere(test: impl Fn(Model, f32) + Sync) {
        std::thread::scope(|scope| {
            for model in Model::ALL {
                let test = &test;
                scope.spawn(move || [44_100.0, 48_000.0, 96_000.0].map(|rate| test(model, rate)));
            }
        });
    }

    #[test]
    fn notes_speak_in_tune() {
        everywhere(|model, rate| {
            let cfg = Settings { model, vibrato: 0.0, room: 0.0, ..Settings::default() };
            let (low, high) = model.range();
            for velocity in [0.15, 0.6, 1.0] {
                for key in (low..=high).step_by(3) {
                    let mut engine = Engine::new(rate, cfg);
                    engine.note_on(key, velocity);
                    check(&mut engine, key, &format!("{model:?} {rate} {velocity}"));
                }
            }
        });
    }

    #[test]
    fn legato_lands_on_the_note() {
        everywhere(|model, rate| {
            let cfg = Settings { model, legato: true, vibrato: 0.0, room: 0.0, ..Settings::default() };
            let (low, high) = model.range();
            let mut engine = Engine::new(rate, cfg);
            let mut last = low;
            for step in 0..14u8 {
                let key = low + (step * 11) % (high - low);
                engine.note_on(key, 0.7);
                engine.note_off(last);
                engine.note_on(key, 0.7);
                check(&mut engine, key, &format!("{model:?} {rate} from {last}"));
                assert_eq!(engine.active(), 1);
                last = key;
            }
        });
    }
}
