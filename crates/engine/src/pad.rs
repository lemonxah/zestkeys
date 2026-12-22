use crate::limit;
use crate::math::Rng;
use crate::parts::{Adsr, Ensemble, Osc, Phase, Scope, Svf, TRACE};
use crate::room::Room;
use std::f32::consts::TAU;

pub const FIRST_KEY: u8 = 21;
pub const LAST_KEY: u8 = 108;
const VOICES: usize = 20;
const STRINGS: usize = 6;
const PARTIALS: usize = 14;
const CONTROL: usize = 32;
const VOWELS: [[f32; 4]; 5] = [
    [320.0, 800.0, 2400.0, 3200.0],
    [430.0, 820.0, 2600.0, 3300.0],
    [720.0, 1180.0, 2700.0, 3400.0],
    [480.0, 1850.0, 2600.0, 3500.0],
    [290.0, 2250.0, 3000.0, 3700.0],
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub gain: f32,
    pub tuning: f32,
    pub warm: f32,
    pub choir: f32,
    pub glass: f32,
    pub air: f32,
    pub deep: f32,
    pub shimmer: f32,
    pub detune: f32,
    pub vowel: f32,
    pub brightness: f32,
    pub resonance: f32,
    pub opening: f32,
    pub motion: f32,
    pub motion_rate: f32,
    pub attack: f32,
    pub release: f32,
    pub velocity: f32,
    pub ensemble: f32,
    pub space: f32,
    pub decay: f32,
    pub tone: f32,
    pub width: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gain: 1.0,
            tuning: 440.0,
            warm: 0.8,
            choir: 0.25,
            glass: 0.25,
            air: 0.12,
            deep: 0.3,
            shimmer: 0.15,
            detune: 0.4,
            vowel: 0.35,
            brightness: 0.45,
            resonance: 0.15,
            opening: 0.35,
            motion: 0.5,
            motion_rate: 0.25,
            attack: 1.1,
            release: 2.5,
            velocity: 0.4,
            ensemble: 0.5,
            space: 0.5,
            decay: 5.0,
            tone: 0.55,
            width: 1.0,
        }
    }
}

struct Wander {
    now: f32,
    aim: f32,
    left: f32,
}

impl Wander {
    fn step(&mut self, dt: f32, rate: f32, noise: &mut Rng) -> f32 {
        self.left -= dt * rate;
        if self.left <= 0.0 {
            self.left = 0.6 + 0.4 * noise.bipolar() as f32;
            self.aim = noise.bipolar() as f32;
        }
        self.now += (self.aim - self.now) * (1.0 - (-dt * rate * 2.2).exp());
        self.now
    }
}

struct Partial {
    c: f32,
    s: f32,
    rc: f32,
    rs: f32,
    level: f32,
    aim: f32,
    pan: f32,
    drift: Wander,
}

struct Voice {
    key: u8,
    held: bool,
    order: u64,
    velocity: f32,
    amp: Adsr,
    age: f32,
    level: f32,
    aim: f32,
    strings: [Osc; STRINGS],
    steps: [f32; STRINGS],
    throat: [Osc; 2],
    deep: Osc,
    tone: [Svf; 2],
    formants: [[Svf; 4]; 2],
    breath: [Svf; 2],
    g: f32,
    fg: [f32; 4],
    ag: [f32; 2],
    partials: [Partial; PARTIALS],
    drift: [Wander; 3],
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    voices: Vec<Voice>,
    down: Vec<u8>,
    order: u64,
    pedal: bool,
    bend: f32,
    wheel: f32,
    tick: usize,
    noise: Rng,
    ensemble: Ensemble,
    room: Room<16>,
    cut: [f32; 2],
    scope: Scope,
    gain: f32,
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let mut noise = Rng::new(4242);
        let mut room = Room::new(sample_rate, 0.0291, 0.0997);
        room.set_decay(settings.decay);
        room.set_tone(1800.0 + 9000.0 * settings.tone);
        let voices = (0..VOICES)
            .map(|_| {
                let mut wander = || Wander {
                    now: noise.bipolar() as f32,
                    aim: noise.bipolar() as f32,
                    left: noise.bipolar().abs() as f32,
                };
                Voice {
                    key: 0,
                    held: false,
                    order: 0,
                    velocity: 0.0,
                    amp: Adsr::default(),
                    age: 0.0,
                    level: 0.0,
                    aim: 0.0,
                    strings: std::array::from_fn(|i| Osc { phase: (i as f32 * 0.37).fract(), ..Osc::default() }),
                    steps: [0.01; STRINGS],
                    throat: [Osc::default(); 2],
                    deep: Osc::default(),
                    tone: [Svf::default(); 2],
                    formants: [[Svf::default(); 4]; 2],
                    breath: [Svf::default(); 2],
                    g: 0.05,
                    fg: [0.05; 4],
                    ag: [0.05; 2],
                    partials: std::array::from_fn(|i| Partial {
                        c: 1.0,
                        s: 0.0,
                        rc: 1.0,
                        rs: 0.0,
                        level: 0.0,
                        aim: 0.0,
                        pan: ((i as f32 * 0.618).fract() - 0.5) * 1.6,
                        drift: wander(),
                    }),
                    drift: std::array::from_fn(|_| wander()),
                }
            })
            .collect();
        Self {
            sample_rate,
            settings,
            voices,
            down: Vec::with_capacity(128),
            order: 0,
            pedal: false,
            bend: 0.0,
            wheel: 0.0,
            tick: 0,
            noise,
            ensemble: Ensemble::new(sample_rate),
            room,
            cut: [0.0; 2],
            scope: Scope::new(),
            gain: settings.gain,
        }
    }

    pub fn set(&mut self, settings: Settings) {
        if self.settings.decay != settings.decay {
            self.room.set_decay(settings.decay);
        }
        if self.settings.tone != settings.tone {
            self.room.set_tone(1800.0 + 9000.0 * settings.tone);
        }
        self.settings = settings;
    }

    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.amp = Adsr::default();
            v.held = false;
            v.level = 0.0;
            v.tone = [Svf::default(); 2];
            v.formants = [[Svf::default(); 4]; 2];
            v.breath = [Svf::default(); 2];
        }
        self.down.clear();
        self.pedal = false;
        self.ensemble.reset();
        self.room.reset();
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(key);
        }
        self.down.retain(|k| *k != key);
        self.down.push(key);
        self.order += 1;
        let slot = self
            .voices
            .iter()
            .enumerate()
            .min_by_key(|(_, v)| {
                let idle = v.amp.phase == Phase::Idle;
                (!(v.key == key && !idle), !idle, v.held, v.order)
            })
            .map_or(0, |(i, _)| i);
        let v = &mut self.voices[slot];
        if v.amp.phase == Phase::Idle {
            v.age = 0.0;
            v.level = 0.0;
            for p in &mut v.partials {
                p.level = 0.0;
            }
        }
        v.key = key;
        v.held = true;
        v.order = self.order;
        v.velocity = velocity;
        v.amp.gate(true);
        self.tick = 0;
    }

    pub fn note_off(&mut self, key: u8) {
        self.down.retain(|k| *k != key);
        if self.pedal {
            return;
        }
        for v in self.voices.iter_mut().filter(|v| v.held && v.key == key) {
            v.held = false;
            v.amp.gate(false);
        }
    }

    pub fn sustain_pedal(&mut self, value: f32) {
        self.pedal = value >= 0.5;
        if !self.pedal {
            for v in self.voices.iter_mut().filter(|v| v.held && !self.down.contains(&v.key)) {
                v.held = false;
                v.amp.gate(false);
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
        self.voices.iter().filter(|v| v.amp.phase != Phase::Idle).count()
    }

    pub fn traces(&self) -> &[[f32; TRACE]] {
        &self.scope.data
    }

    fn control(&mut self) {
        let cfg = self.settings;
        let sr = self.sample_rate;
        let dt = CONTROL as f32 / sr;
        let rate = 0.15 + 4.0 * cfg.motion_rate * cfg.motion_rate;
        for v in self.voices.iter_mut().filter(|v| v.amp.phase != Phase::Idle) {
            v.age += dt;
            let env = v.amp.step(dt, [cfg.attack, 1.0, 0.92, cfg.release]);
            let vel = 1.0 - cfg.velocity * (1.0 - v.velocity);
            v.aim = env * env.sqrt() * vel * vel;
            let [m0, m1, m2] =
                std::array::from_fn(|i| v.drift[i].step(dt, rate, &mut self.noise) * cfg.motion);
            let note = v.key as f32 + self.bend;
            let hz = cfg.tuning * 2.0f32.powf((note - 69.0) / 12.0);
            for (i, s) in v.steps.iter_mut().enumerate() {
                let place = 2.0 * i as f32 / (STRINGS - 1) as f32 - 1.0;
                let off = place * (0.02 + 0.28 * cfg.detune * cfg.detune) + 0.02 * m0 * place;
                *s = (hz / sr * 2.0f32.powf(off / 12.0)).min(0.4);
            }
            let open = 1.0 - (-v.age / (0.2 + 5.0 * cfg.opening)).exp();
            let bright = (cfg.brightness + 0.45 * self.wheel) * (1.0 - 0.55 * cfg.opening * (1.0 - open));
            let cutoff = 160.0 * 80.0f32.powf(bright) * (hz / 261.0).powf(0.45) * 2.0f32.powf(1.1 * m1);
            v.g = Svf::tune(sr, cutoff);
            let place = (cfg.vowel + 0.35 * m2).clamp(0.0, 1.0) * 3.999;
            let (i, f) = (place as usize, place.fract());
            for (n, g) in v.fg.iter_mut().enumerate() {
                let centre = VOWELS[i][n] + (VOWELS[i + 1][n] - VOWELS[i][n]) * f;
                *g = Svf::tune(sr, centre * (hz / 330.0).powf(0.08));
            }
            v.ag = [Svf::tune(sr, hz * 2.0), Svf::tune(sr, hz * 4.0 * 2.0f32.powf(0.02 * m1))];
            for (i, p) in v.partials.iter_mut().enumerate() {
                let (ratio, share) = if i < 9 {
                    let n = i as f32 + 1.0;
                    (n * (1.0 + 0.0006 * n * n), cfg.glass * 0.34 / n.powf(0.9))
                } else {
                    let r = [2.0, 3.0, 4.0, 6.0, 8.0][i - 9];
                    (r * 1.0009, cfg.shimmer * [0.26, 0.17, 0.20, 0.10, 0.09][i - 9] * open)
                };
                let turn = p.drift.step(dt, rate * 1.4, &mut self.noise);
                let f = hz * ratio * (1.0 + 0.0012 * turn * cfg.motion);
                let swell = (1.0 + 0.95 * cfg.motion * turn).max(0.0);
                p.aim = if f < sr * 0.42 { share * swell } else { 0.0 };
                let w = TAU * f / sr;
                (p.rs, p.rc) = w.sin_cos();
                let fix = 1.5 - 0.5 * (p.c * p.c + p.s * p.s);
                p.c *= fix;
                p.s *= fix;
            }
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let cfg = self.settings;
        let damp = 1.6 - 1.35 * cfg.resonance;
        let pans: [f32; STRINGS] = [-0.9, 0.55, -0.25, 0.25, -0.55, 0.9];
        for (l, r) in left.iter_mut().zip(right) {
            if self.tick == 0 {
                self.control();
                self.tick = CONTROL;
            }
            self.tick -= 1;
            let hiss = [self.noise.bipolar() as f32, self.noise.bipolar() as f32];
            let mut out = [0.0f32; 2];
            for v in &mut self.voices {
                if v.amp.phase == Phase::Idle && v.level < 1.0e-6 {
                    continue;
                }
                let aim = if v.amp.phase == Phase::Idle { 0.0 } else { v.aim };
                v.level += (aim - v.level) * 0.004;
                let mut side = [0.0f32; 2];
                if cfg.warm > 0.0 {
                    for ((o, step), pan) in v.strings.iter_mut().zip(&v.steps).zip(pans) {
                        o.advance(*step);
                        let s = o.saw(*step) * 0.20 * cfg.warm;
                        side[0] += s * (1.0 - pan);
                        side[1] += s * (1.0 + pan);
                    }
                }
                let low = v.steps[2] * 0.5;
                v.deep.advance(low);
                let deep = (v.deep.phase * TAU).sin() * cfg.deep * 0.5;
                for (s, f) in side.iter_mut().zip(&mut v.tone) {
                    *s = f.process(*s, v.g, damp).0 + deep;
                }
                if cfg.choir > 0.0 {
                    for (i, s) in side.iter_mut().enumerate() {
                        let step = v.steps[1 + i * 3];
                        v.throat[i].advance(step);
                        let source = v.throat[i].saw(step) + 0.12 * hiss[i];
                        for (n, f) in v.formants[i].iter_mut().enumerate() {
                            let tight = [0.16, 0.11, 0.07, 0.07][n];
                            let band = f.process(source, v.fg[n], tight).1 * tight;
                            *s += band * [1.5, 1.25, 0.8, 0.5][n] * cfg.choir;
                        }
                    }
                }
                if cfg.air > 0.0 {
                    for (i, s) in side.iter_mut().enumerate() {
                        let band = v.breath[i].process(hiss[i], v.ag[i], 0.02).1;
                        *s += band * 0.09 * cfg.air + hiss[i] * 0.012 * cfg.air;
                    }
                }
                for p in &mut v.partials {
                    let c = p.c * p.rc - p.s * p.rs;
                    p.s = p.s * p.rc + p.c * p.rs;
                    p.c = c;
                    p.level += (p.aim - p.level) * 0.001;
                    let x = p.s * p.level;
                    side[0] += x * (1.0 - p.pan);
                    side[1] += x * (1.0 + p.pan);
                }
                out[0] += side[0] * v.level;
                out[1] += side[1] * v.level;
            }
            self.scope.push((out[0] + out[1]) * 0.4);
            let (cl, cr) = self.ensemble.process(out[0], out[1], 0.3);
            out[0] += (cl - out[0] * 0.45) * cfg.ensemble;
            out[1] += (cr - out[1] * 0.45) * cfg.ensemble;
            let mut send = out;
            for (s, c) in send.iter_mut().zip(&mut self.cut) {
                *c += 0.02 * (*s - *c);
                *s -= *c * 0.8;
            }
            let (wl, wr) = self.room.process(send[0], send[1]);
            let dry = 1.0 - 0.45 * cfg.space;
            let (a, b) = (out[0] * dry + wl * cfg.space, out[1] * dry + wr * cfg.space);
            let (mid, wide) = ((a + b) * 0.5, (a - b) * 0.5 * cfg.width);
            self.gain += (cfg.gain - self.gain) * 0.001;
            *l = limit((mid + wide) * self.gain * 0.42);
            *r = limit((mid - wide) * self.gain * 0.42);
        }
    }
}
