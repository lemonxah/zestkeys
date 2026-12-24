use crate::limit;
use crate::math::Rng;
use crate::parts::Svf;
use crate::room::Room;
use std::f32::consts::TAU;

pub const FIRST_KEY: u8 = 33;
pub const LAST_KEY: u8 = 96;
const VOICES: usize = 12;
const SINGERS: usize = 4;
const POLES: usize = 6;
const CONTROL: usize = 16;
const SHUT: f32 = 0.055;

type Tract = [f32; 3];

const OO: Tract = [310.0, 870.0, 2240.0];
const AH: Tract = [740.0, 1120.0, 2500.0];
const UH: Tract = [630.0, 1200.0, 2400.0];
const AE: Tract = [680.0, 1700.0, 2450.0];
const EE: Tract = [280.0, 2250.0, 3000.0];
const IH: Tract = [400.0, 1950.0, 2560.0];
const LIPS: Tract = [220.0, 760.0, 2150.0];
const TONGUE: Tract = [250.0, 1700.0, 2650.0];
const ROUND: Tract = [290.0, 610.0, 2150.0];
const SIDE: Tract = [360.0, 1050.0, 2750.0];
const HUM: Tract = [260.0, 1050.0, 2200.0];
const NOSE: Tract = [260.0, 1450.0, 2500.0];
const BACK: Tract = [260.0, 2000.0, 2400.0];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Start {
    Stop,
    Glide,
    Nasal,
    Hiss,
    Hush,
    Buzz,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Fade,
    Shut,
    Nasal,
}

struct Syllable {
    start: Start,
    place: Tract,
    vowels: [Tract; 2],
    turn: f32,
    length: f32,
    end: End,
}

const fn say(start: Start, place: Tract, vowels: [Tract; 2], turn: f32, length: f32, end: End) -> Syllable {
    Syllable { start, place, vowels, turn, length, end }
}

pub const WORDS: [&str; 16] = [
    "Doo", "Loo", "Mmm", "Daa", "Noo", "Bah", "Wah", "Dwee", "Shoo", "Doot", "Dat", "Bap", "Skeet", "Zat", "Wow",
    "Bop",
];

const SYLLABLES: [Syllable; 16] = [
    say(Start::Stop, TONGUE, [OO, OO], 0.2, 0.0, End::Fade),
    say(Start::Glide, SIDE, [OO, OO], 0.2, 0.0, End::Fade),
    say(Start::Nasal, HUM, [HUM, HUM], 0.2, 0.0, End::Fade),
    say(Start::Stop, TONGUE, [AH, UH], 0.3, 0.0, End::Nasal),
    say(Start::Nasal, NOSE, [OO, OO], 0.2, 0.0, End::Fade),
    say(Start::Stop, LIPS, [AH, AH], 0.3, 0.0, End::Fade),
    say(Start::Glide, ROUND, [AH, UH], 0.4, 0.0, End::Fade),
    say(Start::Glide, ROUND, [EE, EE], 0.05, 0.0, End::Fade),
    say(Start::Hush, BACK, [OO, OO], 0.2, 0.0, End::Fade),
    say(Start::Stop, TONGUE, [OO, OO], 0.2, 0.17, End::Shut),
    say(Start::Stop, TONGUE, [AE, AE], 0.1, 0.20, End::Shut),
    say(Start::Stop, LIPS, [AE, AE], 0.1, 0.20, End::Shut),
    say(Start::Hiss, BACK, [IH, EE], 0.05, 0.20, End::Shut),
    say(Start::Buzz, TONGUE, [AE, AE], 0.1, 0.21, End::Shut),
    say(Start::Glide, ROUND, [AH, OO], 0.20, 0.42, End::Fade),
    say(Start::Stop, LIPS, [AH, AH], 0.06, 0.19, End::Shut),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Style {
    #[default]
    Scat,
    Shuffle,
    Doo,
    Bah,
    Dat,
    Wow,
    Hum,
}

fn words(style: Style) -> [&'static [usize]; 3] {
    match style {
        Style::Scat | Style::Shuffle => [&[0, 5, 1, 3, 4, 0, 8, 2], &[0, 5, 7, 3, 6, 8], &[10, 11, 9, 13, 12, 15, 14]],
        Style::Doo => [&[0, 1, 0, 4], &[0, 0, 7], &[9]],
        Style::Bah => [&[5], &[5, 6], &[11, 15]],
        Style::Dat => [&[3], &[3], &[10]],
        Style::Wow => [&[6], &[6], &[14]],
        Style::Hum => [&[2], &[2, 4], &[4, 3]],
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub style: Style,
    pub octave: i8,
    pub gain: f32,
    pub tuning: f32,
    pub hard: f32,
    pub punch: f32,
    pub size: f32,
    pub singers: u8,
    pub spread: f32,
    pub vibrato: f32,
    pub scoop: f32,
    pub breath: f32,
    pub growl: f32,
    pub bright: f32,
    pub length: f32,
    pub release: f32,
    pub velocity: f32,
    pub width: f32,
    pub room: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            style: Style::Scat,
            octave: -1,
            gain: 1.0,
            tuning: 440.0,
            hard: 0.72,
            punch: 0.6,
            size: 0.65,
            singers: 1,
            spread: 0.4,
            vibrato: 0.4,
            scoop: 0.5,
            breath: 0.35,
            growl: 0.2,
            bright: 0.5,
            length: 1.0,
            release: 0.14,
            velocity: 0.6,
            width: 1.0,
            room: 0.22,
        }
    }
}

struct Voice {
    key: u8,
    order: u64,
    on: bool,
    held: bool,
    ending: f32,
    word: usize,
    force: f32,
    hard: bool,
    linked: bool,
    age: f32,
    phase: [f32; SINGERS],
    steps: [f32; SINGERS],
    drift: [f32; SINGERS],
    tract: Tract,
    g: [f32; POLES],
    damp: [f32; POLES],
    poles: [[Svf; POLES]; 2],
    level: [f32; 2],
    aim: [f32; 2],
    noise: [f32; 2],
    noise_aim: f32,
    noise_g: f32,
    fric: [Svf; 2],
    tilt: [f32; 2],
    dull: f32,
    open: f32,
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    voices: Vec<Voice>,
    down: Vec<u8>,
    order: u64,
    turns: [usize; 3],
    glow: [f32; WORDS.len()],
    pedal: bool,
    bend: f32,
    wheel: f32,
    sway: f32,
    tick: usize,
    rng: Rng,
    room: Room<8>,
    block: [[f32; 2]; 2],
    gain: f32,
}

fn blep(t: f32, step: f32) -> f32 {
    if t < step {
        let x = t / step;
        2.0 * x - x * x - 1.0
    } else if t > 1.0 - step {
        let x = (t - 1.0) / step;
        x * x + 2.0 * x + 1.0
    } else {
        0.0
    }
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let mut rng = Rng::new(808);
        let voices = (0..VOICES)
            .map(|_| Voice {
                key: 0,
                order: 0,
                on: false,
                held: false,
                ending: -1.0,
                word: 0,
                force: 0.0,
                hard: false,
                linked: false,
                age: 0.0,
                phase: std::array::from_fn(|_| rng.bipolar().abs() as f32),
                steps: [0.0; SINGERS],
                drift: [0.0; SINGERS],
                tract: OO,
                g: [0.1; POLES],
                damp: [0.2; POLES],
                poles: [[Svf::default(); POLES]; 2],
                level: [0.0; 2],
                aim: [0.0; 2],
                noise: [0.0; 2],
                noise_aim: 0.0,
                noise_g: 0.2,
                fric: [Svf::default(); 2],
                tilt: [0.0; 2],
                dull: 0.2,
                open: 0.6,
            })
            .collect();
        let mut room = Room::new(sample_rate, 0.0213, 0.0571);
        room.set_decay(0.6 + 2.4 * settings.room);
        room.set_tone(5500.0);
        Self {
            sample_rate,
            settings,
            voices,
            down: Vec::with_capacity(32),
            order: 0,
            turns: [0; 3],
            glow: [0.0; WORDS.len()],
            pedal: false,
            bend: 0.0,
            wheel: 0.0,
            sway: 0.0,
            tick: 0,
            rng,
            room,
            block: [[0.0; 2]; 2],
            gain: settings.gain,
        }
    }

    pub fn set(&mut self, settings: Settings) {
        if self.settings.room != settings.room {
            self.room.set_decay(0.6 + 2.4 * settings.room);
        }
        self.settings = settings;
    }

    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.on = false;
            v.held = false;
            v.level = [0.0; 2];
            v.poles = [[Svf::default(); POLES]; 2];
            v.fric = [Svf::default(); 2];
        }
        self.down.clear();
        self.pedal = false;
        self.room.reset();
        self.glow = [0.0; WORDS.len()];
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(key);
        }
        let cfg = self.settings;
        let hard = velocity > cfg.hard;
        let layer = if hard { 2 } else { (velocity >= cfg.hard * 0.65) as usize };
        let list = words(cfg.style)[layer];
        let turn = if cfg.style == Style::Shuffle {
            (self.rng.bipolar().abs() * list.len() as f64) as usize
        } else {
            self.turns[layer]
        };
        self.turns[layer] += 1;
        let word = list[turn % list.len()];
        let linked = !hard && !self.down.is_empty();
        self.down.retain(|k| *k != key);
        self.down.push(key);
        self.order += 1;
        let slot = self
            .voices
            .iter()
            .enumerate()
            .min_by_key(|(_, v)| (!(v.key == key && v.on), v.on, v.held, v.order))
            .map_or(0, |(i, _)| i);
        let v = &mut self.voices[slot];
        if !v.on {
            v.poles = [[Svf::default(); POLES]; 2];
            v.fric = [Svf::default(); 2];
            v.level = [0.0; 2];
            v.noise = [0.0; 2];
        }
        v.key = key;
        v.order = self.order;
        v.on = true;
        v.held = true;
        v.ending = -1.0;
        v.word = word;
        v.force = velocity;
        v.hard = hard;
        v.linked = linked;
        v.age = 0.0;
        v.tract = SYLLABLES[word].place;
        self.glow[word] = 0.35 + 0.65 * velocity;
        self.tick = 0;
    }

    pub fn note_off(&mut self, key: u8) {
        self.down.retain(|k| *k != key);
        if self.pedal {
            return;
        }
        for v in self.voices.iter_mut().filter(|v| v.held && v.key == key) {
            v.held = false;
        }
    }

    pub fn sustain_pedal(&mut self, value: f32) {
        self.pedal = value >= 0.5;
        if !self.pedal {
            for v in self.voices.iter_mut().filter(|v| v.held && !self.down.contains(&v.key)) {
                v.held = false;
            }
        }
    }

    pub fn pitch_bend(&mut self, value: f32) {
        self.bend = value * 2.0;
    }

    pub fn mod_wheel(&mut self, value: f32) {
        self.wheel = value;
    }

    pub fn all_notes_off(&mut self) {
        self.down.clear();
        self.sustain_pedal(0.0);
    }

    pub fn active(&self) -> usize {
        self.voices.iter().filter(|v| v.on).count()
    }

    pub fn word(&self, i: usize) -> f32 {
        self.glow[i]
    }

    fn control(&mut self) {
        let cfg = self.settings;
        let sr = self.sample_rate;
        let dt = CONTROL as f32 / sr;
        self.sway = (self.sway + 5.6 * dt).fract();
        for g in &mut self.glow {
            *g *= (-dt / 0.35).exp();
        }
        for v in self.voices.iter_mut().filter(|v| v.on) {
            let w = &SYLLABLES[v.word];
            v.age += dt;
            let brisk = if v.hard { 0.6 } else if v.linked { 1.5 } else { 1.0 };
            let opening = match w.start {
                Start::Stop => 0.026,
                Start::Buzz => 0.030,
                Start::Glide => 0.045,
                Start::Nasal => 0.05,
                Start::Hiss => 0.075,
                Start::Hush => 0.06,
            } * brisk
                + if w.start == Start::Buzz { 0.03 } else { 0.0 };
            let sung = v.age - opening;
            let length = if v.hard && w.length > 0.0 { w.length * cfg.length } else { f32::MAX };
            if v.ending < 0.0 && ((!v.held && sung > 0.05) || sung > length) {
                v.ending = 0.0;
            }
            if v.ending >= 0.0 {
                v.ending += dt;
            }
            let turning = (sung / w.turn.max(0.02)).clamp(0.0, 1.0);
            let turning = turning * turning * (3.0 - 2.0 * turning);
            let closing = v.ending >= 0.0 && w.end != End::Fade;
            let shut = if w.place == LIPS { LIPS } else { TONGUE };
            let speed = if sung < 0.0 {
                0.006
            } else if closing {
                0.012
            } else {
                match w.start {
                    Start::Glide => 0.045 * brisk,
                    _ => 0.026 * brisk,
                }
            };
            let ease = 1.0 - (-dt / speed).exp();
            for i in 0..3 {
                let vowel = w.vowels[0][i] + (w.vowels[1][i] - w.vowels[0][i]) * turning;
                let aim = if sung < 0.0 {
                    w.place[i]
                } else if closing {
                    if w.end == End::Nasal { NOSE[i] } else { shut[i] }
                } else {
                    vowel
                };
                v.tract[i] += (aim - v.tract[i]) * ease;
            }
            let note = v.key as f32 + 12.0 * cfg.octave as f32;
            let height = (note - 50.0) / 46.0;
            let scale = (1.18 - 0.36 * cfg.size) * (1.0 + 0.16 * height.clamp(-0.3, 1.0));
            let scoop = cfg.scoop * if v.hard { 2.6 } else if v.linked { 1.4 } else { 0.8 };
            let rise = -scoop * (-(v.age) / if v.hard { 0.028 } else { 0.055 }).exp();
            let fall = if v.hard && v.ending >= 0.0 { -7.0 * cfg.scoop * v.ending } else { 0.0 };
            let late = ((sung - 0.25) / 0.5).clamp(0.0, 1.0);
            let depth = (cfg.vibrato * late * 0.55 + self.wheel * 0.7).min(1.2);
            let pitch = note + self.bend + rise + fall + depth * (self.sway * TAU).sin();
            let hz = cfg.tuning * 2.0f32.powf((pitch - 69.0) / 12.0);
            for (i, (s, d)) in v.steps.iter_mut().zip(&mut v.drift).enumerate() {
                *d += (self.rng.bipolar() as f32 * 0.35 - *d) * (dt * 14.0).min(1.0);
                let place = [0.0, -1.0, 0.8, 0.45][i] * cfg.spread * 0.28;
                *s = (hz / sr * 2.0f32.powf((place + *d * 0.12) / 12.0)).min(0.3);
            }
            let widths = [70.0, 90.0, 130.0, 200.0, 260.0, 340.0];
            for i in 0..POLES {
                let mut f = if i < 3 { v.tract[i] } else { [3350.0, 3850.0, 4900.0][i - 3] } * scale;
                if i == 0 {
                    f = f.max(hz * 1.02);
                }
                let nasal = (sung < 0.0 && w.start == Start::Nasal) || (closing && w.end == End::Nasal) || w.vowels[0] == HUM;
                let width = widths[i] * if nasal { 2.6 } else { 1.0 };
                v.g[i] = Svf::tune(sr, f);
                v.damp[i] = (width / f).clamp(0.03, 0.8);
            }
            let force = 1.0 - cfg.velocity * (1.0 - v.force);
            let body = force * force * if v.hard { 1.0 + 0.5 * cfg.punch } else { 0.9 };
            let bloom = if v.hard { 1.0 } else { 0.55 + 0.45 * (sung / 0.12).clamp(0.0, 1.0) };
            let voiced = if sung < 0.0 {
                match w.start {
                    Start::Stop => 0.22,
                    Start::Glide => 0.55,
                    Start::Nasal => 0.45,
                    Start::Buzz => 0.35,
                    Start::Hiss | Start::Hush => 0.0,
                }
            } else {
                bloom
            };
            let out = if v.ending >= 0.0 {
                match w.end {
                    End::Shut => (-v.ending / 0.009).exp(),
                    End::Nasal => 0.5 * (-v.ending / (0.05 + cfg.release * 0.6)).exp(),
                    End::Fade => (-v.ending * 4.0 / cfg.release.max(0.02)).exp(),
                }
            } else {
                1.0
            };
            let even = (v.tract[0] / 560.0).clamp(0.3, 1.0).powf(-0.75);
            v.aim[0] = voiced * body * out * even;
            let hiss = if sung < 0.0 {
                match w.start {
                    Start::Hiss => if sung < -0.012 { 0.5 } else { 0.0 },
                    Start::Hush => 0.4,
                    Start::Buzz => 0.22,
                    _ => 0.0,
                }
            } else if sung < 0.012 && matches!(w.start, Start::Stop | Start::Hiss) {
                0.5 + 0.7 * cfg.punch
            } else {
                0.0
            };
            let snap = w.end == End::Shut && (SHUT..SHUT + 0.016).contains(&v.ending);
            v.noise_aim = if snap { (0.45 + 0.5 * cfg.punch) * body } else { hiss * body * out };
            let place = match w.start {
                _ if snap => if shut == LIPS { 1100.0 } else { 4200.0 },
                Start::Hiss if sung < 0.0 => 6200.0,
                Start::Buzz => 5600.0,
                Start::Hush => 2900.0,
                _ if w.place == LIPS => 900.0,
                _ if w.place == BACK => 2300.0,
                _ => 3800.0,
            };
            v.noise_g = Svf::tune(sr, place);
            let press = v.force * 0.7 + if v.hard { 0.3 } else { 0.0 };
            let cutoff = 700.0 * 14.0f32.powf((0.55 * press + 0.75 * cfg.bright).min(1.1));
            v.dull = 1.0 - (-TAU * cutoff / sr).exp();
            v.open = 0.78 - 0.34 * press;
            if v.ending >= 0.0 && out < 1.0e-3 && (w.end != End::Shut || v.ending > SHUT + 0.03) {
                v.on = false;
                v.held = false;
            }
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let cfg = self.settings;
        let singers = (cfg.singers as usize).clamp(1, SINGERS);
        let share = 1.0 / (singers as f32).powf(0.6);
        for (l, r) in left.iter_mut().zip(right) {
            if self.tick == 0 {
                self.control();
                self.tick = CONTROL;
            }
            self.tick -= 1;
            let mut out = [0.0f32; 2];
            for v in &mut self.voices {
                if !v.on && v.level[0] < 1.0e-5 {
                    continue;
                }
                let aim = if v.on { [v.aim[0], v.noise_aim] } else { [0.0; 2] };
                for ((now, aim), rate) in v.level.iter_mut().zip(aim).zip([0.010, 0.03]) {
                    *now += (aim - *now) * rate * 48_000.0 / self.sample_rate;
                }
                let mut source = [0.0f32; 2];
                let growl = if v.hard { cfg.growl } else { 0.0 };
                for i in 0..singers {
                    let step = v.steps[i];
                    v.phase[i] += step * 0.5;
                    v.phase[i] -= v.phase[i].floor();
                    let double = v.phase[i] * 2.0;
                    let p = double.fract();
                    let rough = 1.0 - growl * if double >= 1.0 { 0.6 } else { 0.0 };
                    let q = p / v.open;
                    let mut x = if q < 1.0 { 2.0 * q - 3.0 * q * q } else { 0.0 };
                    x += 0.5 * blep((p - v.open + 1.0).fract(), step);
                    x *= rough;
                    let airy = self.rng.bipolar() as f32 * cfg.breath * 0.35 * if q < 1.0 { q } else { 0.12 };
                    let pan = [0.0, -0.8, 0.8, 0.3][i] * if singers == 1 { 0.0 } else { 1.0 };
                    let x = (x + airy) * share;
                    source[0] += x * (1.0 - pan);
                    source[1] += x * (1.0 + pan);
                }
                let white = self.rng.bipolar() as f32;
                let mono = singers == 1;
                let mut last = 0.0;
                for side in 0..2 {
                    if side == 1 && mono {
                        out[1] += last;
                        break;
                    }
                    v.tilt[side] += v.dull * (source[side] - v.tilt[side]);
                    let mut x = v.tilt[side] * v.level[0];
                    for i in 0..POLES {
                        x = v.poles[side][i].process(x, v.g[i], v.damp[i]).0;
                    }
                    let f = v.fric[side].process(white, v.noise_g, 0.55).1 * v.level[1] * 0.55;
                    last = x + f;
                    out[side] += last;
                }
            }
            for (o, b) in out.iter_mut().zip(&mut self.block) {
                b[0] += 70.0 * TAU / self.sample_rate * (*o - b[0]);
                *o -= b[0];
            }
            let (wl, wr) = self.room.process(out[0], out[1]);
            let (a, b) = (out[0] + wl * cfg.room, out[1] + wr * cfg.room);
            let (mid, side) = ((a + b) * 0.5, (a - b) * 0.5 * cfg.width);
            self.gain += (cfg.gain - self.gain) * 0.001;
            *l = limit((mid + side) * self.gain * 0.14);
            *r = limit((mid - side) * self.gain * 0.19);
        }
    }
}
