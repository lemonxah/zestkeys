use crate::limit;
use std::f32::consts::{PI, TAU};

pub const FIRST_KEY: u8 = 21;
pub const LAST_KEY: u8 = 108;
pub const TRACE: usize = 256;
const CLOCK: f64 = 985_248.0;
const CHIPS: usize = 4;
const OVER: usize = 4;
const TAPS: usize = 64;
const ECHO: usize = 1 << 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Chip {
    #[default]
    Mos6581,
    Mos8580,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Wave {
    Triangle,
    Saw,
    #[default]
    Pulse,
    Noise,
    TriangleSaw,
    TrianglePulse,
    SawPulse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Play {
    #[default]
    Poly,
    Arpeggio,
    Solo,
    Stack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Chord {
    #[default]
    Off,
    Octave,
    Fifth,
    Major,
    Minor,
    Seventh,
    Diminished,
    Wide,
}

impl Chord {
    fn steps(self) -> &'static [f32] {
        match self {
            Chord::Off => &[0.0],
            Chord::Octave => &[0.0, 12.0],
            Chord::Fifth => &[0.0, 7.0, 12.0],
            Chord::Major => &[0.0, 4.0, 7.0],
            Chord::Minor => &[0.0, 3.0, 7.0],
            Chord::Seventh => &[0.0, 4.0, 7.0, 10.0],
            Chord::Diminished => &[0.0, 3.0, 6.0, 9.0],
            Chord::Wide => &[0.0, 7.0, 12.0, 16.0, 24.0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    Off,
    Low,
    Band,
    High,
    Notch,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub chip: Chip,
    pub chips: u8,
    pub play: Play,
    pub wave: Wave,
    pub gain: f32,
    pub tuning: f32,
    pub width: f32,
    pub sweep: f32,
    pub sweep_rate: f32,
    pub sync: bool,
    pub ring: bool,
    pub ratio: f32,
    pub detune: f32,
    pub attack: u8,
    pub decay: u8,
    pub sustain: u8,
    pub release: u8,
    pub bug: bool,
    pub velocity: f32,
    pub chord: Chord,
    pub chord_speed: u8,
    pub frames: u8,
    pub tick: u8,
    pub slide: f32,
    pub slide_time: u8,
    pub vibrato: f32,
    pub vibrato_rate: f32,
    pub vibrato_delay: f32,
    pub glide: f32,
    pub filter: Filter,
    pub cutoff: f32,
    pub resonance: u8,
    pub drive: f32,
    pub filter_env: f32,
    pub filter_decay: f32,
    pub filter_lfo: f32,
    pub filter_rate: f32,
    pub spread: f32,
    pub echo: f32,
    pub echo_time: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            chip: Chip::Mos6581,
            chips: 2,
            play: Play::Poly,
            wave: Wave::Pulse,
            gain: 1.0,
            tuning: 440.0,
            width: 0.35,
            sweep: 0.5,
            sweep_rate: 0.8,
            sync: false,
            ring: false,
            ratio: 7.0,
            detune: 8.0,
            attack: 1,
            decay: 9,
            sustain: 9,
            release: 7,
            bug: false,
            velocity: 0.4,
            chord: Chord::Off,
            chord_speed: 1,
            frames: 1,
            tick: 0,
            slide: 0.0,
            slide_time: 4,
            vibrato: 0.15,
            vibrato_rate: 6.0,
            vibrato_delay: 0.35,
            glide: 0.0,
            filter: Filter::Off,
            cutoff: 0.5,
            resonance: 8,
            drive: 0.3,
            filter_env: 0.0,
            filter_decay: 0.3,
            filter_lfo: 0.0,
            filter_rate: 0.6,
            spread: 0.6,
            echo: 0.12,
            echo_time: 0.24,
        }
    }
}

const PERIODS: [u16; 16] = [
    9, 32, 63, 95, 149, 220, 267, 313, 392, 977, 1954, 3126, 3907, 11720, 19532, 31251,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Attack,
    Decay,
    Release,
}

struct Envelope {
    level: u8,
    stage: Stage,
    rate: u16,
    divider: u8,
    frozen: bool,
    period: u16,
    sustain: u8,
    periods: [u16; 3],
}

impl Envelope {
    fn new() -> Self {
        Self {
            level: 0,
            stage: Stage::Release,
            rate: 0,
            divider: 0,
            frozen: true,
            period: 9,
            sustain: 0,
            periods: [9; 3],
        }
    }

    fn set(&mut self, a: u8, d: u8, s: u8, r: u8) {
        self.periods = [a, d, r].map(|x| PERIODS[x as usize & 15]);
        self.sustain = (s & 15) * 17;
        self.pick();
    }

    fn pick(&mut self) {
        self.period = self.periods[self.stage as usize];
    }

    fn gate(&mut self, on: bool, bug: bool) {
        self.stage = if on { Stage::Attack } else { Stage::Release };
        if on {
            self.frozen = false;
            if !bug {
                self.rate = 0;
                self.divider = 0;
            }
        } else if !bug {
            self.rate = 0;
        }
        self.pick();
    }

    #[inline(always)]
    fn clock(&mut self) {
        self.rate = (self.rate + 1) & 0x7fff;
        if self.rate != self.period {
            return;
        }
        self.rate = 0;
        if self.stage != Stage::Attack {
            self.divider += 1;
            let slow = match self.level {
                94..=255 => 1,
                55..=93 => 2,
                27..=54 => 4,
                15..=26 => 8,
                7..=14 => 16,
                _ => 30,
            };
            if self.divider < slow {
                return;
            }
        }
        self.divider = 0;
        if self.frozen {
            return;
        }
        match self.stage {
            Stage::Attack => {
                self.level = self.level.saturating_add(1);
                if self.level == 255 {
                    self.stage = Stage::Decay;
                    self.pick();
                }
            }
            Stage::Decay => {
                if self.level > self.sustain {
                    self.level -= 1;
                }
            }
            Stage::Release => self.level = self.level.saturating_sub(1),
        }
        if self.level == 0 && self.stage != Stage::Attack {
            self.frozen = true;
        }
    }
}

struct Voice {
    phase: u32,
    step: u32,
    other: u32,
    other_step: u32,
    shift: u32,
    pulse: u32,
    wave: Wave,
    sync: bool,
    ring: bool,
    env: Envelope,
    gain: f32,
    last: f32,
}

impl Voice {
    fn new(i: u32) -> Self {
        Self {
            phase: 0x55_5555,
            step: 0,
            other: 0,
            other_step: 0,
            shift: 0x7f_fff8 ^ (i * 0x1357),
            pulse: 0x800,
            wave: Wave::Pulse,
            sync: false,
            ring: false,
            env: Envelope::new(),
            gain: 1.0,
            last: 0.0,
        }
    }

    #[inline(always)]
    fn clock(&mut self, dacs: &Dacs) -> f32 {
        self.env.clock();
        let before = self.phase;
        self.phase = (self.phase + self.step) & 0xff_ffff;
        if self.sync || self.ring {
            let was = self.other;
            self.other = (self.other + self.other_step) & 0xff_ffff;
            if self.sync && was & 0x80_0000 == 0 && self.other & 0x80_0000 != 0 {
                self.phase = 0;
            }
        }
        if before & 0x08_0000 == 0 && self.phase & 0x08_0000 != 0 {
            let bit = ((self.shift >> 22) ^ (self.shift >> 17)) & 1;
            self.shift = ((self.shift << 1) & 0x7f_ffff) | bit;
        }
        if self.env.level == 0 {
            self.last = 0.0;
            return 0.0;
        }
        let saw = || self.phase >> 12;
        let triangle = || {
            let turn = if self.ring { self.phase ^ self.other } else { self.phase };
            let up = if turn & 0x80_0000 != 0 { !self.phase } else { self.phase };
            (up >> 11) & 0xffe
        };
        let pulse = || if self.phase >> 12 >= self.pulse { 0xfff } else { 0 };
        let pull = |x: u32| if dacs.old { x & (x << 1) & 0xfff } else { x & ((x << 1) | (x >> 1)) & 0xfff };
        let bits = match self.wave {
            Wave::Triangle => triangle(),
            Wave::Saw => saw(),
            Wave::Pulse => pulse(),
            Wave::Noise => {
                let s = self.shift;
                (s >> 20 & 1) << 11
                    | (s >> 18 & 1) << 10
                    | (s >> 14 & 1) << 9
                    | (s >> 11 & 1) << 8
                    | (s >> 9 & 1) << 7
                    | (s >> 5 & 1) << 6
                    | (s >> 2 & 1) << 5
                    | (s & 1) << 4
            }
            Wave::TriangleSaw => pull(triangle() & saw()),
            Wave::TrianglePulse => pull(triangle()) & pulse(),
            Wave::SawPulse => pull(saw()) & pulse(),
        };
        let out = dacs.wave[bits as usize & 0xfff] * dacs.level[self.env.level as usize] * self.gain;
        self.last = out;
        out
    }
}

struct Dacs {
    old: bool,
    wave: Box<[f32]>,
    level: Box<[f32]>,
}

fn ladder(bits: usize, leg: f64, terminated: bool, bipolar: bool) -> Box<[f32]> {
    let share: Vec<f64> = (0..bits)
        .map(|on| {
            let (mut v, mut r) = (0.0, if terminated { leg } else { f64::INFINITY });
            for k in 0..bits {
                let source = if k == on { 1.0 } else { 0.0 };
                if r.is_infinite() {
                    v = source;
                    r = leg;
                } else {
                    v = (v * leg + source * r) / (r + leg);
                    r = r * leg / (r + leg);
                }
                if k + 1 < bits {
                    r += 1.0;
                }
            }
            v
        })
        .collect();
    let full: f64 = share.iter().sum();
    (0..1usize << bits)
        .map(|x| {
            let sum: f64 = (0..bits).filter(|b| x >> b & 1 == 1).map(|b| share[b]).sum();
            let y = sum / full;
            (if bipolar { y * 2.0 - 1.0 } else { y }) as f32
        })
        .collect()
}

impl Dacs {
    fn new(old: bool) -> Self {
        let leg = if old { 2.2 } else { 2.0 };
        Self { old, wave: ladder(12, leg, !old, true), level: ladder(8, leg, !old, false) }
    }
}

struct Sid {
    voices: [Voice; 3],
    low: f32,
    band: f32,
    w: f32,
    damp: f32,
    drive: f32,
    mode: Filter,
    left: f32,
    held: f32,
    fir: [f32; TAPS],
    at: usize,
    sleep: bool,
    age: f32,
}

#[inline(always)]
fn squash(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

impl Sid {
    fn new() -> Self {
        Self {
            voices: std::array::from_fn(|i| Voice::new(i as u32)),
            low: 0.0,
            band: 0.0,
            w: 0.01,
            damp: 1.0,
            drive: 1.0,
            mode: Filter::Off,
            left: 0.0,
            held: 0.0,
            fir: [0.0; TAPS],
            at: 0,
            sleep: true,
            age: 0.0,
        }
    }

    #[inline(always)]
    fn clock(&mut self, dacs: &Dacs) -> f32 {
        let mut x = 0.0;
        for v in &mut self.voices {
            x += v.clock(dacs);
        }
        if self.mode == Filter::Off {
            return x;
        }
        let x = x * self.drive;
        let (high, w) = if dacs.old {
            let bent = self.w * (1.0 + 0.45 * squash(self.low * 0.7) * self.drive.min(1.6));
            (squash((x - self.low - self.damp * self.band) * 0.45) / 0.45, bent)
        } else {
            (x - self.low - self.damp * self.band, self.w)
        };
        self.band += w * high;
        self.low += w * self.band;
        if dacs.old {
            self.band = squash(self.band * 0.3) / 0.3;
        }
        let y = match self.mode {
            Filter::Low => self.low,
            Filter::Band => self.band,
            Filter::High => high,
            _ => self.low + high,
        };
        y / self.drive.sqrt()
    }

    fn sample(&mut self, dacs: &Dacs, span: f32, kernel: &[f32; TAPS]) -> f32 {
        for _ in 0..OVER {
            let mut need = span;
            let mut sum = 0.0;
            if self.left > 0.0 {
                let part = self.left.min(need);
                sum += self.held * part;
                self.left -= part;
                need -= part;
            }
            while need > 0.0 {
                self.held = self.clock(dacs);
                let part = need.min(1.0);
                sum += self.held * part;
                self.left = 1.0 - part;
                need -= part;
            }
            self.at = (self.at + 1) % TAPS;
            self.fir[self.at] = sum / span;
        }
        let (tail, head) = self.fir.split_at(self.at + 1);
        head.iter().chain(tail).zip(kernel).map(|(a, b)| a * b).sum()
    }
}

struct Slot {
    key: u8,
    held: bool,
    sounding: bool,
    order: u64,
    frame: u32,
    pitch: f32,
    velocity: f32,
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    dacs: [Dacs; 2],
    chips: Vec<Sid>,
    slots: Vec<Slot>,
    kernel: [f32; TAPS],
    held: Vec<u8>,
    down: [bool; 128],
    order: u64,
    countdown: f32,
    clock: f32,
    pedal: bool,
    bend: f32,
    wheel: f32,
    echo: Vec<[f32; 2]>,
    echo_at: usize,
    echo_tone: [f32; 2],
    dc: [f32; 2],
    treble: [f32; 2],
    traces: [[f32; TRACE]; 3],
    trace_at: usize,
    trace_skip: usize,
    trace_last: f32,
    trace_wait: usize,
    gain: f32,
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let mut kernel = [0.0; TAPS];
        for (i, k) in kernel.iter_mut().enumerate() {
            let x = i as f32 - (TAPS as f32 - 1.0) / 2.0;
            let cut = 0.84 / OVER as f32;
            let sinc = (PI * cut * x).sin() / (PI * x);
            let t = TAU * (i as f32 + 0.5) / TAPS as f32;
            *k = sinc * (0.42 - 0.5 * t.cos() + 0.08 * (2.0 * t).cos());
        }
        let sum: f32 = kernel.iter().sum();
        Self {
            sample_rate,
            settings,
            dacs: [Dacs::new(true), Dacs::new(false)],
            chips: (0..CHIPS).map(|_| Sid::new()).collect(),
            slots: (0..CHIPS * 3)
                .map(|_| Slot {
                    key: 0,
                    held: false,
                    sounding: false,
                    order: 0,
                    frame: 0,
                    pitch: 60.0,
                    velocity: 1.0,
                })
                .collect(),
            kernel: kernel.map(|k| k / sum),
            held: Vec::with_capacity(128),
            down: [false; 128],
            order: 0,
            countdown: 0.0,
            clock: 0.0,
            pedal: false,
            bend: 0.0,
            wheel: 0.0,
            echo: vec![[0.0; 2]; ECHO],
            echo_at: 0,
            echo_tone: [0.0; 2],
            dc: [0.0; 2],
            treble: [0.0; 2],
            traces: [[0.0; TRACE]; 3],
            trace_at: 0,
            trace_skip: 0,
            trace_last: 0.0,
            trace_wait: 0,
            gain: settings.gain,
        }
    }

    pub fn set(&mut self, settings: Settings) {
        if settings.play != self.settings.play || settings.chips != self.settings.chips {
            self.all_notes_off();
        }
        self.settings = settings;
    }

    pub fn reset(&mut self) {
        for (i, c) in self.chips.iter_mut().enumerate() {
            *c = Sid::new();
            c.voices[0].shift ^= i as u32 * 77;
        }
        for s in &mut self.slots {
            s.held = false;
            s.sounding = false;
        }
        self.held.clear();
        self.down = [false; 128];
        self.echo.fill([0.0; 2]);
        self.pedal = false;
        self.dc = [0.0; 2];
        self.treble = [0.0; 2];
    }

    fn chips(&self) -> usize {
        (self.settings.chips as usize).clamp(1, CHIPS)
    }

    fn trigger(&mut self, slot: usize, key: u8, velocity: f32, fresh: bool) {
        self.order += 1;
        let cfg = self.settings;
        let s = &mut self.slots[slot];
        if !s.sounding || cfg.glide < 0.002 {
            s.pitch = key as f32;
        }
        s.key = key;
        s.held = true;
        s.sounding = true;
        s.order = self.order;
        s.velocity = velocity;
        if fresh {
            s.frame = 0;
            let chip = &mut self.chips[slot / 3];
            chip.sleep = false;
            chip.age = 0.0;
            let v = &mut chip.voices[slot % 3];
            v.env.set(cfg.attack, cfg.decay, cfg.sustain, cfg.release);
            v.env.gate(true, cfg.bug);
        }
        self.program(slot);
    }

    fn quiet(&mut self, slot: usize) {
        let s = &mut self.slots[slot];
        if s.held {
            s.held = false;
            self.chips[slot / 3].voices[slot % 3].env.gate(false, self.settings.bug);
        }
    }

    fn choose(&self, key: u8) -> usize {
        (0..self.chips() * 3)
            .min_by_key(|i| {
                let s = &self.slots[*i];
                (!(s.sounding && s.key == key), s.held, s.sounding, s.order)
            })
            .unwrap_or(0)
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(key);
        }
        self.down[key as usize & 127] = true;
        let first = self.held.is_empty();
        self.held.retain(|k| *k != key);
        self.held.push(key);
        match self.settings.play {
            Play::Poly => {
                let slot = self.choose(key);
                self.trigger(slot, key, velocity, true);
            }
            Play::Arpeggio => {
                if first {
                    self.trigger(0, key, velocity, true);
                }
            }
            Play::Solo => self.trigger(0, key, velocity, first),
            Play::Stack => {
                let chip = (0..self.chips())
                    .min_by_key(|c| {
                        let s = &self.slots[c * 3];
                        (!(s.sounding && s.key == key), s.held, s.sounding, s.order)
                    })
                    .unwrap_or(0);
                for v in 0..3 {
                    self.trigger(chip * 3 + v, key, velocity, true);
                }
            }
        }
    }

    pub fn note_off(&mut self, key: u8) {
        self.down[key as usize & 127] = false;
        if self.pedal {
            return;
        }
        self.held.retain(|k| *k != key);
        match self.settings.play {
            Play::Arpeggio => {
                if self.held.is_empty() {
                    self.quiet(0);
                }
            }
            Play::Solo => match self.held.last().copied() {
                Some(back) => {
                    let v = self.slots[0].velocity;
                    self.trigger(0, back, v, false);
                }
                None => self.quiet(0),
            },
            _ => {
                for i in 0..self.slots.len() {
                    if self.slots[i].held && self.slots[i].key == key {
                        self.quiet(i);
                    }
                }
            }
        }
    }

    pub fn sustain_pedal(&mut self, value: f32) {
        let was = self.pedal;
        self.pedal = value >= 0.5;
        if was && !self.pedal {
            for key in 0..128u8 {
                if !self.down[key as usize] && self.held.contains(&key) {
                    self.note_off(key);
                }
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
        self.held.clear();
        self.down = [false; 128];
        self.pedal = false;
        for i in 0..self.slots.len() {
            self.quiet(i);
        }
    }

    pub fn active(&self) -> usize {
        self.slots.iter().filter(|s| s.sounding).count()
    }

    pub fn traces(&self) -> &[[f32; TRACE]] {
        &self.traces
    }

    fn program(&mut self, slot: usize) {
        let cfg = self.settings;
        let rate = 50.0 * cfg.frames.max(1) as f32;
        let s = &mut self.slots[slot];
        if !s.sounding {
            return;
        }
        let pace = cfg.chord_speed.max(1) as u32;
        let beat = (s.frame / pace) as usize;
        let mut goal = s.key as f32;
        if cfg.play == Play::Arpeggio && !self.held.is_empty() {
            let place = beat % self.held.len();
            let low = |k: &u8| self.held.iter().filter(|o| *o < k).count();
            if let Some(k) = self.held.iter().find(|k| low(k) == place) {
                goal = *k as f32;
            }
            s.pitch = goal;
        }
        if cfg.glide > 0.002 {
            s.pitch += (goal - s.pitch) * (1.0 - (-1.0 / (cfg.glide * rate * 0.4)).exp());
        } else {
            s.pitch = goal;
        }
        let steps = cfg.chord.steps();
        let time = s.frame as f32 / rate;
        let grow = ((time - cfg.vibrato_delay) * 5.0).clamp(0.0, 1.0);
        let swing = {
            let t = (time * cfg.vibrato_rate).fract();
            4.0 * (t - 0.5).abs() - 1.0
        };
        let vibrato = (cfg.vibrato * grow + self.wheel) * swing;
        let slide = cfg.slide * (1.0 - s.frame as f32 / cfg.slide_time.max(1) as f32).max(0.0);
        let layer = slot % 3;
        let stack = if cfg.play == Play::Stack {
            [0.0, cfg.detune, -cfg.detune][layer] * 0.01
        } else {
            0.0
        };
        let note = s.pitch + steps[beat % steps.len()] + vibrato + slide + self.bend + stack;
        let register = |note: f32| {
            let hz = cfg.tuning as f64 * 2.0f64.powf((note as f64 - 69.0) / 12.0);
            (hz * 16_777_216.0 / CLOCK).round().clamp(0.0, 72_000.0) as u32
        };
        let partner = [cfg.ratio, 12.0].map(|r| register(note + r)).into_iter().find(|step| *step < 65_535).unwrap_or(0);
        let noisy = s.frame < cfg.tick as u32;
        let turn = (time * cfg.sweep_rate + layer as f32 * 0.31).fract();
        let sweep = 4.0 * (turn - 0.5).abs() - 1.0;
        let duty = (cfg.width + 0.45 * cfg.sweep * sweep).clamp(0.02, 0.98);
        let v = &mut self.chips[slot / 3].voices[layer];
        v.env.set(cfg.attack, cfg.decay, cfg.sustain, cfg.release);
        v.step = if noisy { register(note.max(84.0)) } else { register(note) };
        v.wave = if noisy { Wave::Noise } else { cfg.wave };
        v.pulse = 0xfff - (duty * 4095.0) as u32;
        v.sync = cfg.sync && !noisy;
        v.ring = cfg.ring && !noisy;
        if cfg.sync {
            v.other_step = v.step;
            let sway = if cfg.filter_lfo > 0.0 { 0.0 } else { 5.0 * cfg.sweep * sweep };
            v.step = register(note + cfg.ratio + sway);
        } else {
            v.other_step = partner;
        }
        v.gain = 1.0 - cfg.velocity * (1.0 - s.velocity);
        if !s.held && v.env.level == 0 {
            s.sounding = false;
        }
        s.frame += 1;
    }

    fn frame(&mut self) {
        let cfg = self.settings;
        let rate = 50.0 * cfg.frames.max(1) as f32;
        for i in 0..self.slots.len() {
            self.program(i);
        }
        self.clock += 1.0 / rate;
        let turn = (self.clock * cfg.filter_rate).fract();
        let lfo = 4.0 * (turn - 0.5).abs() - 1.0;
        for (i, c) in self.chips.iter_mut().enumerate() {
            let busy = self.slots[i * 3..i * 3 + 3].iter().any(|s| s.sounding);
            c.sleep = !busy && c.low.abs() + c.band.abs() < 1.0e-4 && c.age > 0.1;
            let fall = (-c.age / cfg.filter_decay.max(0.01)).exp();
            let place = cfg.cutoff + cfg.filter_env * fall + 0.35 * cfg.filter_lfo * lfo;
            let register = (place.clamp(0.0, 1.0) * 2047.0).round();
            let hz = match cfg.chip {
                Chip::Mos6581 => 220.0 + 17_800.0 / (1.0 + (-(register - 1150.0) / 170.0).exp()),
                Chip::Mos8580 => 30.0 + 6.1 * register,
            };
            c.w = TAU * hz / CLOCK as f32;
            let r = cfg.resonance.min(15) as f32;
            c.damp = match cfg.chip {
                Chip::Mos6581 => 1.0 / (0.707 + 1.25 * r / 15.0),
                Chip::Mos8580 => 2.0f32.powf((4.0 - r) / 8.0),
            };
            c.drive = 0.35 + 2.4 * cfg.drive * cfg.drive;
            c.mode = cfg.filter;
            c.age += 1.0 / rate;
        }
    }

    fn scope(&mut self) {
        self.trace_skip += 1;
        if self.trace_skip < 3 {
            return;
        }
        self.trace_skip = 0;
        let now = self.chips[0].voices[0].last;
        if self.trace_at >= TRACE {
            self.trace_wait += 1;
            if (self.trace_last <= 0.0 && now > 0.0) || self.trace_wait > 900 {
                self.trace_at = 0;
                self.trace_wait = 0;
            }
        }
        self.trace_last = now;
        if self.trace_at < TRACE {
            for (lane, t) in self.traces.iter_mut().enumerate() {
                t[self.trace_at] = self.chips.iter().map(|c| c.voices[lane].last).sum::<f32>() * 0.7;
            }
            self.trace_at += 1;
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let cfg = self.settings;
        let count = self.chips();
        let span = (CLOCK / (self.sample_rate as f64 * OVER as f64)) as f32;
        let every = self.sample_rate / (50.0 * cfg.frames.max(1) as f32);
        let scale = 0.21;
        let bright = 1.0 - (-TAU * 15_000.0 / self.sample_rate).exp();
        let slow = 16.0 * TAU / self.sample_rate;
        let back = ((cfg.echo_time * self.sample_rate) as usize).clamp(1, ECHO - 1);
        for (l, r) in left.iter_mut().zip(right) {
            self.countdown -= 1.0;
            if self.countdown <= 0.0 {
                self.countdown += every;
                self.frame();
            }
            let mut out = [0.0f32; 2];
            for (i, c) in self.chips.iter_mut().enumerate() {
                if c.sleep {
                    continue;
                }
                let y = c.sample(&self.dacs[cfg.chip as usize], span, &self.kernel);
                let place = if count == 1 { 0.0 } else { [-0.8, 0.8, -0.35, 0.35][i] * cfg.spread };
                out[0] += y * (1.0 - place).min(1.0);
                out[1] += y * (1.0 + place).min(1.0);
            }
            self.scope();
            let old = self.echo[(self.echo_at + ECHO - back) % ECHO];
            self.gain += (cfg.gain - self.gain) * 0.001;
            for side in 0..2 {
                self.dc[side] += slow * (out[side] - self.dc[side]);
                self.treble[side] += bright * (out[side] - self.dc[side] - self.treble[side]);
                let dry = self.treble[side] * scale;
                self.echo_tone[side] += 0.35 * (old[side] - self.echo_tone[side]);
                let wet = self.echo_tone[side];
                self.echo[self.echo_at][1 - side] = dry * cfg.echo + wet * 0.45;
                out[side] = limit((dry + wet) * self.gain);
            }
            self.echo_at = (self.echo_at + 1) % ECHO;
            *l = out[0];
            *r = out[1];
        }
    }
}
