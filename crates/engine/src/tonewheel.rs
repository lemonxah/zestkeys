use crate::filters::Saturator;
use crate::limit;
use crate::math::Rng;
use crate::parts::Svf;
use crate::room::Room;
use std::f32::consts::TAU;

pub const BARS: usize = 9;
const WHEELS: usize = 96;
const LOWEST: i32 = 24;
const HIGHEST: i32 = 114;
const STEPS: [i32; BARS] = [-12, 7, 0, 12, 19, 24, 28, 31, 36];
const CONTROL: usize = 16;
const LINE: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub gain: f32,
    pub tuning: f32,
    pub bars: [f32; BARS],
    pub percussion: f32,
    pub third: bool,
    pub long: bool,
    pub click: f32,
    pub edge: f32,
    pub leak: f32,
    pub chorus: f32,
    pub drive: f32,
    pub rotary: f32,
    pub fast: bool,
    pub expression: f32,
    pub room: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gain: 1.0,
            tuning: 440.0,
            bars: [1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            percussion: 0.6,
            third: true,
            long: false,
            click: 0.5,
            edge: 0.0,
            leak: 0.3,
            chorus: 0.5,
            drive: 0.25,
            rotary: 1.0,
            fast: false,
            expression: 1.0,
            room: 0.15,
        }
    }
}

#[derive(Clone, Copy)]
struct Key {
    down: bool,
    age: f32,
    delay: [f32; BARS],
}

struct Rotor {
    phase: f32,
    rate: f32,
    line: Vec<f32>,
    shade: [f32; 2],
}

impl Rotor {
    fn read(&self, at: usize, delay: f32) -> f32 {
        let k = delay as usize;
        let f = delay - k as f32;
        let a = self.line[(at + LINE - k) & (LINE - 1)];
        let b = self.line[(at + LINE - k - 1) & (LINE - 1)];
        a + (b - a) * f
    }
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    keys: [Key; 128],
    c: [f32; WHEELS],
    s: [f32; WHEELS],
    rc: [f32; WHEELS],
    rs: [f32; WHEELS],
    level: [f32; WHEELS],
    aim: [f32; WHEELS],
    strike: [f32; WHEELS],
    ring: f32,
    armed: bool,
    pedal: bool,
    sustained: [bool; 128],
    tick: usize,
    at: usize,
    scan: f32,
    vibrato: Vec<f32>,
    drives: Saturator,
    split: [Svf; 2],
    rotors: [Rotor; 2],
    fast: bool,
    block: f32,
    room: Room<8>,
    rng: Rng,
    gain: f32,
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let mut room = Room::new(sample_rate, 0.0197, 0.0523);
        room.set_decay(0.9);
        room.set_tone(4800.0);
        let mut engine = Self {
            sample_rate,
            settings,
            keys: [Key { down: false, age: 0.0, delay: [0.0; BARS] }; 128],
            c: [1.0; WHEELS],
            s: [0.0; WHEELS],
            rc: [1.0; WHEELS],
            rs: [0.0; WHEELS],
            level: [0.0; WHEELS],
            aim: [0.0; WHEELS],
            strike: [0.0; WHEELS],
            ring: 0.0,
            armed: true,
            pedal: false,
            sustained: [false; 128],
            tick: 0,
            at: 0,
            scan: 0.0,
            vibrato: vec![0.0; LINE],
            drives: Saturator::default(),
            split: [Svf::default(); 2],
            rotors: [0.0, 0.4].map(|phase| Rotor { phase, rate: 0.8, line: vec![0.0; LINE], shade: [0.0; 2] }),
            fast: settings.fast,
            block: 0.0,
            room,
            rng: Rng::new(1935),
            gain: settings.gain,
        };
        engine.tune();
        engine
    }

    fn tune(&mut self) {
        for w in 0..WHEELS {
            let hz = self.settings.tuning * 2.0f32.powf((w as f32 + LOWEST as f32 - 69.0) / 12.0);
            (self.rs[w], self.rc[w]) = (TAU * hz / self.sample_rate).sin_cos();
        }
    }

    pub fn set(&mut self, settings: Settings) {
        let retune = self.settings.tuning != settings.tuning;
        if self.settings.fast != settings.fast {
            self.fast = settings.fast;
        }
        self.settings = settings;
        if retune {
            self.tune();
        }
    }

    pub fn reset(&mut self) {
        for k in &mut self.keys {
            k.down = false;
        }
        self.sustained = [false; 128];
        self.level = [0.0; WHEELS];
        self.strike = [0.0; WHEELS];
        self.ring = 0.0;
        self.pedal = false;
        self.armed = true;
        self.vibrato.fill(0.0);
        for r in &mut self.rotors {
            r.line.fill(0.0);
        }
        self.room.reset();
    }

    fn wheel(key: i32, step: i32) -> usize {
        let mut n = key + step;
        while n < LOWEST {
            n += 12;
        }
        while n > HIGHEST {
            n -= 12;
        }
        (n - LOWEST) as usize
    }

    pub fn note_on(&mut self, key: u8) {
        let quick = 0.0045 * self.settings.click;
        let k = &mut self.keys[key as usize & 127];
        k.down = true;
        k.age = 0.0;
        for d in &mut k.delay {
            *d = self.rng.bipolar().abs() as f32 * quick;
        }
        self.sustained[key as usize & 127] = false;
        if self.armed {
            self.armed = false;
            self.ring = 1.0;
            self.strike = [0.0; WHEELS];
        }
        if self.ring > 0.4 {
            let step = if self.settings.third { 19 } else { 12 };
            self.strike[Self::wheel(key as i32, step)] = 1.0;
        }
        self.tick = 0;
    }

    pub fn note_off(&mut self, key: u8) {
        if self.pedal {
            self.sustained[key as usize & 127] = true;
            return;
        }
        self.keys[key as usize & 127].down = false;
        self.armed = !self.keys.iter().any(|k| k.down);
        self.tick = 0;
    }

    pub fn sustain_pedal(&mut self, value: f32) {
        self.pedal = value >= 0.5;
        if !self.pedal {
            for (k, s) in self.keys.iter_mut().zip(&mut self.sustained) {
                if std::mem::take(s) {
                    k.down = false;
                }
            }
            self.armed = !self.keys.iter().any(|k| k.down);
        }
    }

    pub fn rotor_speed(&mut self, value: f32) {
        self.fast = if self.settings.fast { value < 0.5 } else { value >= 0.5 };
    }

    pub fn all_notes_off(&mut self) {
        self.sustain_pedal(0.0);
        for k in &mut self.keys {
            k.down = false;
        }
        self.armed = true;
    }

    pub fn is_down(&self, key: u8) -> bool {
        self.keys[key as usize & 127].down
    }

    pub fn active(&self) -> usize {
        self.keys.iter().filter(|k| k.down).count()
    }

    fn control(&mut self) {
        let cfg = self.settings;
        let dt = CONTROL as f32 / self.sample_rate;
        self.aim = [0.0; WHEELS];
        let mut down = 0;
        let pull: [f32; BARS] = std::array::from_fn(|i| {
            if cfg.bars[i] < 0.01 { 0.0 } else { 10.0f32.powf(-(1.0 - cfg.bars[i]) * 21.0 / 20.0) }
        });
        for (key, k) in self.keys.iter_mut().enumerate().filter(|(_, k)| k.down) {
            down += 1;
            for i in 0..BARS {
                if k.age >= k.delay[i] && pull[i] > 0.0 {
                    self.aim[Self::wheel(key as i32, STEPS[i])] += pull[i];
                }
            }
            k.age += dt;
        }
        self.ring *= (-dt / if cfg.long { 0.42 } else { 0.16 }).exp();
        let rob = 1.0 / (1.0 + 0.045 * (down as f32 - 1.0).max(0.0));
        for w in 0..WHEELS {
            let hum = if down > 0 { 0.0022 * cfg.leak } else { 0.0 };
            self.aim[w] = self.aim[w] * rob + hum + self.strike[w] * self.ring * cfg.percussion * 1.3;
        }
        for (r, (slow, quick, pickup)) in self.rotors.iter_mut().zip([(0.8, 6.8, 0.55), (0.67, 5.7, 1.9)]) {
            let aim = if self.fast { quick } else { slow };
            r.rate += (aim - r.rate) * (1.0 - (-dt / pickup).exp());
        }
        for (c, s) in self.c.iter_mut().zip(&mut self.s) {
            let fix = 1.5 - 0.5 * (*c * *c + *s * *s);
            *c *= fix;
            *s *= fix;
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let cfg = self.settings;
        let sr = self.sample_rate;
        let snap = 1.0 - (-1.0 / (sr * (0.0006 + 0.006 * (1.0 - cfg.click).powi(2)))).exp();
        let hard = 7.0 * cfg.edge;
        let bright = ((3200.0 / cfg.tuning).log2() * 12.0) as usize + 69 - LOWEST as usize;
        let push = 0.9 * 22.0f32.powf(cfg.drive);
        let trim = 0.32 / push.powf(0.72);
        let cross = Svf::tune(sr, 800.0);
        let ms = sr * 0.001;
        for (l, r) in left.iter_mut().zip(right) {
            if self.tick == 0 {
                self.control();
                self.tick = CONTROL;
            }
            self.tick -= 1;
            let mut parts = [0.0f32; 8];
            for w in 0..WHEELS {
                let c = self.c[w] * self.rc[w] - self.s[w] * self.rs[w];
                self.s[w] = self.s[w] * self.rc[w] + self.c[w] * self.rs[w];
                self.c[w] = c;
                self.level[w] += (self.aim[w] - self.level[w]) * snap;
                let k = if w < bright { hard } else { 0.0 };
                let x = self.s[w];
                parts[w & 7] += x * (1.0 + 0.7 * k) / (1.0 + k * x.abs()) * self.level[w];
            }
            let mut x = parts.iter().sum::<f32>() * 0.17;
            self.at = (self.at + 1) & (LINE - 1);
            self.vibrato[self.at] = x;
            if cfg.chorus > 0.0 {
                self.scan = (self.scan + 6.9 / sr).fract();
                let d = (0.05 + 0.5 * (1.0 + (self.scan * TAU).sin()) * 1.05) * ms;
                let k = d as usize;
                let a = self.vibrato[(self.at + LINE - k) & (LINE - 1)];
                let b = self.vibrato[(self.at + LINE - k - 1) & (LINE - 1)];
                x += (a + (b - a) * (d - k as f32) - x * 0.3) * cfg.chorus;
            }
            x *= cfg.expression;
            x = self.drives.process(x * push + 0.06 * cfg.drive) * trim;
            self.block += 25.0 * TAU / sr * (x - self.block);
            x -= self.block;
            let low = self.split[0].process(x, cross, 1.414).0;
            let low = self.split[1].process(low, cross, 1.414).0;
            let high = x - low;
            let mut out = [x; 2];
            if cfg.rotary > 0.0 {
                let mut spun = [0.0f32; 2];
                for (i, rotor) in self.rotors.iter_mut().enumerate() {
                    rotor.line[self.at] = if i == 0 { high } else { low };
                    rotor.phase = (rotor.phase + rotor.rate / sr).fract();
                    let (reach, dip) = if i == 0 { (0.52, 0.55) } else { (0.16, 0.30) };
                    for (side, o) in spun.iter_mut().enumerate() {
                        let turn = (rotor.phase + side as f32 * 0.36) * TAU;
                        let facing = turn.cos();
                        let y = rotor.read(self.at, (1.2 - reach * facing) * ms);
                        let open = 0.5 + 0.5 * facing;
                        rotor.shade[side] += (0.12 + 0.7 * open) * (y - rotor.shade[side]);
                        *o += (y * open + rotor.shade[side] * (1.0 - open)) * (1.0 - dip * (1.0 - open)) * 1.25;
                    }
                }
                for (o, w) in out.iter_mut().zip(spun) {
                    *o += (w - *o) * cfg.rotary;
                }
            }
            let (wl, wr) = self.room.process(out[0], out[1]);
            self.gain += (cfg.gain - self.gain) * 0.001;
            *l = limit((out[0] + wl * cfg.room) * self.gain);
            *r = limit((out[1] + wr * cfg.room) * self.gain);
        }
    }
}
