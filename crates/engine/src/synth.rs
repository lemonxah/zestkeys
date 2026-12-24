use crate::limit;
use crate::math::Rng;
use crate::parts::{Adsr, Ensemble, Osc, Phase, Scope, Svf, TRACE};
use crate::room::Room;
use std::f32::consts::TAU;

pub use crate::parts::Wave;

pub const FIRST_KEY: u8 = 21;
pub const LAST_KEY: u8 = 108;
const VOICES: usize = 16;
const UNISON: usize = 7;
const CONTROL: usize = 16;
const ECHO: usize = 1 << 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    Low24,
    Low12,
    Band,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Play {
    #[default]
    Poly,
    Mono,
    Legato,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Arp {
    #[default]
    Off,
    Up,
    Down,
    UpDown,
    Random,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub gain: f32,
    pub tuning: f32,
    pub wave_a: Wave,
    pub wave_b: Wave,
    pub mix: f32,
    pub interval: f32,
    pub fine: f32,
    pub width: f32,
    pub sync: bool,
    pub fm: f32,
    pub sub: f32,
    pub noise: f32,
    pub unison: u8,
    pub detune: f32,
    pub filter: Filter,
    pub cutoff: f32,
    pub resonance: f32,
    pub drive: f32,
    pub filter_env: f32,
    pub track: f32,
    pub filter_attack: f32,
    pub filter_decay: f32,
    pub filter_sustain: f32,
    pub filter_release: f32,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub velocity: f32,
    pub lfo_rate: f32,
    pub lfo_pitch: f32,
    pub lfo_filter: f32,
    pub lfo_width: f32,
    pub play: Play,
    pub glide: f32,
    pub arp: Arp,
    pub tempo: f32,
    pub octaves: u8,
    pub drift: f32,
    pub chorus: f32,
    pub echo: f32,
    pub echo_time: f32,
    pub room: f32,
    pub spread: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gain: 1.0,
            tuning: 440.0,
            wave_a: Wave::Saw,
            wave_b: Wave::Saw,
            mix: 0.5,
            interval: 0.0,
            fine: 6.0,
            width: 0.5,
            sync: false,
            fm: 0.0,
            sub: 0.2,
            noise: 0.0,
            unison: 1,
            detune: 0.3,
            filter: Filter::Low24,
            cutoff: 1800.0,
            resonance: 0.25,
            drive: 0.25,
            filter_env: 24.0,
            track: 0.4,
            filter_attack: 0.005,
            filter_decay: 0.6,
            filter_sustain: 0.3,
            filter_release: 0.4,
            attack: 0.004,
            decay: 0.6,
            sustain: 0.75,
            release: 0.3,
            velocity: 0.5,
            lfo_rate: 4.5,
            lfo_pitch: 0.0,
            lfo_filter: 0.0,
            lfo_width: 0.0,
            play: Play::Poly,
            glide: 0.0,
            arp: Arp::Off,
            tempo: 120.0,
            octaves: 1,
            drift: 0.25,
            chorus: 0.25,
            echo: 0.12,
            echo_time: 0.375,
            room: 0.15,
            spread: 0.7,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Ladder {
    s: [f32; 4],
}

impl Ladder {
    fn process(&mut self, x: f32, g: f32, k: f32, mode: Filter) -> f32 {
        let h = 1.0 / (1.0 + g);
        let c = g * h;
        let sum = ((self.s[0] * c + self.s[1]) * c + self.s[2]) * c + self.s[3];
        let u = ((x - k * sum * h) / (1.0 + k * c * c * c * c)).tanh();
        let mut y = u;
        let mut tap = [0.0; 4];
        for (s, t) in self.s.iter_mut().zip(&mut tap) {
            let v = (y - *s) * c;
            y = v + *s;
            *s = y + v;
            *t = y;
        }
        let [a, b, c, d] = tap;
        match mode {
            Filter::Low24 => d * (1.0 + 0.5 * k),
            Filter::Low12 => b * (1.0 + 0.3 * k),
            Filter::Band => (b - 2.0 * c + d) * 4.0,
            Filter::High => u - 4.0 * a + 6.0 * b - 4.0 * c + d,
        }
    }
}

struct Voice {
    key: u8,
    held: bool,
    order: u64,
    velocity: f32,
    pitch: f32,
    amp: Adsr,
    env: Adsr,
    a: [Osc; UNISON],
    b: [Osc; UNISON],
    sub: Osc,
    filters: [Ladder; 2],
    slow: [f32; 2],
    g: [f32; 2],
    steps: [[f32; UNISON]; 2],
    level: f32,
    aim: f32,
    drift: [f32; 2],
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    voices: Vec<Voice>,
    held: Vec<(u8, f32)>,
    down: [bool; 128],
    order: u64,
    lfo: f32,
    noise: Rng,
    pedal: bool,
    bend: f32,
    wheel: f32,
    touch: f32,
    tick: usize,
    beat: f32,
    place: usize,
    playing: Option<u8>,
    ensemble: Ensemble,
    echo: Vec<[f32; 2]>,
    echo_at: usize,
    echo_tone: [Svf; 2],
    room: Room<8>,
    scope: Scope,
    gain: f32,
    dc: [f32; 2],
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let mut noise = Rng::new(99);
        let mut room = Room::new(sample_rate, 0.0217, 0.0613);
        room.set_decay(0.6 + 3.0 * settings.room);
        room.set_tone(6500.0);
        Self {
            sample_rate,
            settings,
            voices: (0..VOICES)
                .map(|_| {
                    let mut osc = || Osc { phase: noise.bipolar() as f32 * 0.5 + 0.5, ..Osc::default() };
                    Voice {
                        key: 0,
                        held: false,
                        order: 0,
                        velocity: 0.0,
                        pitch: 60.0,
                        amp: Adsr::default(),
                        env: Adsr::default(),
                        a: std::array::from_fn(|_| osc()),
                        b: std::array::from_fn(|_| osc()),
                        sub: Osc::default(),
                        filters: [Ladder::default(); 2],
                        slow: [0.0; 2],
                        g: [0.1; 2],
                        steps: [[0.01; UNISON]; 2],
                        level: 0.0,
                        aim: 0.0,
                        drift: [0.0; 2],
                    }
                })
                .collect(),
            held: Vec::with_capacity(128),
            down: [false; 128],
            order: 0,
            lfo: 0.0,
            noise,
            pedal: false,
            bend: 0.0,
            wheel: 0.0,
            touch: 0.0,
            tick: 0,
            beat: 0.0,
            place: 0,
            playing: None,
            ensemble: Ensemble::new(sample_rate),
            echo: vec![[0.0; 2]; ECHO],
            echo_at: 0,
            echo_tone: [Svf::default(); 2],
            room,
            scope: Scope::new(),
            gain: settings.gain,
            dc: [0.0; 2],
        }
    }

    pub fn set(&mut self, settings: Settings) {
        let old = self.settings;
        if old.arp != settings.arp || old.play != settings.play {
            self.all_notes_off();
        }
        if old.room != settings.room {
            self.room.set_decay(0.6 + 3.0 * settings.room);
        }
        self.settings = settings;
    }

    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.amp = Adsr::default();
            v.env = Adsr::default();
            v.filters = [Ladder::default(); 2];
            v.slow = [0.0; 2];
            v.held = false;
            v.level = 0.0;
        }
        self.held.clear();
        self.down = [false; 128];
        self.playing = None;
        self.pedal = false;
        self.echo.fill([0.0; 2]);
        self.ensemble.reset();
        self.room.reset();
    }

    fn start(&mut self, key: u8, velocity: f32) {
        self.order += 1;
        let cfg = self.settings;
        let single = cfg.play != Play::Poly;
        let slot = if single {
            0
        } else {
            self.voices
                .iter()
                .enumerate()
                .min_by_key(|(_, v)| {
                    let idle = v.amp.phase == Phase::Idle;
                    (!(v.key == key && !idle), !idle, v.held, v.order)
                })
                .map_or(0, |(i, _)| i)
        };
        let recent = self.voices.iter().max_by_key(|v| v.order).map_or(key as f32, |v| v.pitch);
        let v = &mut self.voices[slot];
        let tied = cfg.play == Play::Legato && v.held && v.amp.phase != Phase::Idle;
        if cfg.glide > 0.002 {
            v.pitch = recent;
        } else {
            v.pitch = key as f32;
        }
        v.key = key;
        v.held = true;
        v.order = self.order;
        v.velocity = velocity;
        if !tied {
            v.amp.gate(true);
            v.env.gate(true);
        }
        self.tick = 0;
    }

    fn stop(&mut self, key: u8) {
        for v in self.voices.iter_mut().filter(|v| v.held && v.key == key) {
            v.held = false;
            v.amp.gate(false);
            v.env.gate(false);
        }
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(key);
        }
        self.down[key as usize & 127] = true;
        if self.held.is_empty() {
            self.beat = 0.0;
            self.place = 0;
        }
        self.held.retain(|k| k.0 != key);
        self.held.push((key, velocity));
        if self.settings.arp == Arp::Off {
            self.start(key, velocity);
        }
    }

    pub fn note_off(&mut self, key: u8) {
        self.down[key as usize & 127] = false;
        if self.pedal {
            return;
        }
        self.held.retain(|k| k.0 != key);
        if self.settings.arp != Arp::Off {
            return;
        }
        if self.settings.play != Play::Poly
            && let Some((back, velocity)) = self.held.last().copied()
        {
            if self.voices[0].key == key {
                self.start(back, velocity);
            }
            return;
        }
        self.stop(key);
    }

    pub fn sustain_pedal(&mut self, value: f32) {
        let was = self.pedal;
        self.pedal = value >= 0.5;
        if was && !self.pedal {
            for key in 0..128u8 {
                if !self.down[key as usize] && self.held.iter().any(|h| h.0 == key) {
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

    pub fn aftertouch(&mut self, value: f32) {
        self.touch = value;
    }

    pub fn all_notes_off(&mut self) {
        self.held.clear();
        self.down = [false; 128];
        self.pedal = false;
        self.playing = None;
        for v in &mut self.voices {
            v.held = false;
            v.amp.gate(false);
            v.env.gate(false);
        }
    }

    pub fn active(&self) -> usize {
        self.voices.iter().filter(|v| v.amp.phase != Phase::Idle).count()
    }

    pub fn traces(&self) -> &[[f32; TRACE]] {
        &self.scope.data
    }

    fn arpeggiate(&mut self, dt: f32) {
        let cfg = self.settings;
        if cfg.arp == Arp::Off {
            return;
        }
        if self.held.is_empty() {
            if let Some(k) = self.playing.take() {
                self.stop(k);
            }
            return;
        }
        let before = self.beat;
        self.beat -= dt * cfg.tempo / 15.0;
        if before > 0.45 && self.beat <= 0.45 && let Some(k) = self.playing.take() {
            self.stop(k);
        }
        if self.beat > 0.0 {
            return;
        }
        self.beat += 1.0;
        let n = self.held.len();
        let total = n * cfg.octaves.max(1) as usize;
        let i = match cfg.arp {
            Arp::Down => total - 1 - self.place % total,
            Arp::UpDown if total > 1 => {
                let p = self.place % (2 * total - 2);
                p.min(2 * total - 2 - p)
            }
            Arp::Random => ((self.noise.bipolar() * 0.5 + 0.5) * total as f64) as usize % total,
            _ => self.place % total,
        };
        self.place += 1;
        let rank = |k: u8| self.held.iter().filter(|o| o.0 < k).count();
        let found = self.held.iter().find(|k| rank(k.0) == i % n).copied();
        if let Some((key, velocity)) = found {
            let key = (key as usize + 12 * (i / n)).min(127) as u8;
            if let Some(k) = self.playing.replace(key) {
                self.stop(k);
            }
            self.start(key, velocity);
        }
    }

    fn control(&mut self) {
        let cfg = self.settings;
        let sr = self.sample_rate;
        let dt = CONTROL as f32 / sr;
        self.arpeggiate(dt);
        self.lfo = (self.lfo + cfg.lfo_rate * dt).fract();
        let lfo = (self.lfo * TAU).sin();
        let count = cfg.unison.clamp(1, UNISON as u8) as usize;
        let many = 1.0 / (count as f32).sqrt();
        for v in self.voices.iter_mut().filter(|v| v.amp.phase != Phase::Idle) {
            let loud = v.amp.step(dt, [cfg.attack, cfg.decay, cfg.sustain, cfg.release]);
            let env = v.env.step(
                dt,
                [cfg.filter_attack, cfg.filter_decay, cfg.filter_sustain, cfg.filter_release],
            );
            let vel = 1.0 - cfg.velocity * (1.0 - v.velocity);
            v.aim = loud * vel * vel * many;
            let slide = if cfg.glide > 0.002 { 1.0 - (-dt / (cfg.glide * 0.3)).exp() } else { 1.0 };
            v.pitch += (v.key as f32 - v.pitch) * slide;
            for d in &mut v.drift {
                *d += -*d * dt * 1.5 + self.noise.bipolar() as f32 * dt.sqrt() * 1.8;
            }
            let wobble = lfo * (cfg.lfo_pitch + self.wheel * 0.5);
            let base = v.pitch + self.bend + wobble;
            let fall = |note: f32| (cfg.tuning / sr * 2.0f32.powf((note - 69.0) / 12.0)).min(0.42);
            for u in 0..count {
                let place = if count > 1 { 2.0 * u as f32 / (count - 1) as f32 - 1.0 } else { 0.0 };
                let off = place * cfg.detune * cfg.detune * 0.55 + v.drift[0] * cfg.drift * 0.05;
                v.steps[0][u] = fall(base + off);
                let sweep = if cfg.sync { env * cfg.filter_env.max(0.0) * 0.4 } else { 0.0 };
                v.steps[1][u] = fall(
                    base + cfg.interval + sweep + cfg.fine * 0.01 - off * 0.9
                        + v.drift[1] * cfg.drift * 0.05,
                );
            }
            let push = cfg.filter_env * env * (1.0 - cfg.velocity * 0.6 * (1.0 - v.velocity));
            let turn = push
                + cfg.track * (v.pitch - 60.0)
                + 36.0 * cfg.lfo_filter * lfo
                + 24.0 * self.touch
                + v.drift[1] * cfg.drift * 0.8;
            let hz = (cfg.cutoff * 2.0f32.powf(turn / 12.0)).clamp(18.0, sr * 0.9);
            let g = Svf::tune(sr * 2.0, hz);
            v.g = [v.g[1], g];
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let cfg = self.settings;
        let count = cfg.unison.clamp(1, UNISON as u8) as usize;
        let heat = 0.35 + 3.5 * cfg.drive * cfg.drive;
        let cool = 0.62 / heat.powf(0.72);
        let k = 4.05 * cfg.resonance;
        let lfo = (self.lfo * TAU).sin();
        let width = (cfg.width + 0.42 * cfg.lfo_width * lfo).clamp(0.04, 0.96);
        let (mix_a, mix_b) = ((1.0 - cfg.mix).sqrt(), cfg.mix.sqrt());
        let back = ((cfg.echo_time * self.sample_rate) as usize).clamp(1, ECHO - 1);
        let tone = Svf::tune(self.sample_rate, 3200.0);
        let pans: [f32; UNISON] = std::array::from_fn(|u| {
            if count < 2 {
                0.0
            } else {
                let t = 2.0 * u as f32 / (count - 1) as f32 - 1.0;
                cfg.spread * if u % 2 == 0 { t } else { -t }
            }
        });
        for (l, r) in left.iter_mut().zip(right) {
            if self.tick == 0 {
                self.control();
                self.tick = CONTROL;
            }
            self.tick -= 1;
            let along = 1.0 - self.tick as f32 / CONTROL as f32;
            let hiss = self.noise.bipolar() as f32;
            let mut out = [0.0f32; 2];
            for (i, v) in self.voices.iter_mut().enumerate() {
                if v.amp.phase == Phase::Idle && v.level < 1.0e-6 {
                    continue;
                }
                let aim = if v.amp.phase == Phase::Idle { 0.0 } else { v.aim };
                v.level += (aim - v.level) * 0.02;
                let (mut x, mut y) = (0.0f32, 0.0f32);
                for u in 0..count {
                    let (sa, sb) = (v.steps[0][u], v.steps[1][u]);
                    let wrapped = v.a[u].advance(sa);
                    let first = v.a[u].read(cfg.wave_a, sa, width);
                    let depth = (6.0 * cfg.fm * cfg.fm).min(((0.42 - 2.0 * sa) / sb - 1.0).max(0.0));
                    v.b[u].advance((sb * (1.0 + depth * first)).clamp(-0.45, 0.45));
                    if cfg.sync && wrapped {
                        v.b[u].phase = v.a[u].phase * (sb / sa).min(8.0) % 1.0;
                    }
                    let second = v.b[u].read(cfg.wave_b, sb, width);
                    let s = first * mix_a + second * mix_b;
                    x += s * (1.0 - pans[u]);
                    y += s * (1.0 + pans[u]);
                }
                if cfg.fm > 0.0 {
                    let pace = (v.steps[0][0] * 2.2).min(0.5);
                    for (slow, s) in v.slow.iter_mut().zip([&mut x, &mut y]) {
                        *slow += (*s - *slow) * pace;
                        *s -= *slow;
                    }
                }
                let low = v.steps[0][0] * 0.5;
                v.sub.advance(low);
                let deep = v.sub.read(Wave::Pulse, low, 0.5) * cfg.sub * 0.8 * (count as f32).sqrt()
                    + hiss * cfg.noise * 0.7;
                let g = v.g[0] + (v.g[1] - v.g[0]) * along;
                let place = if count > 1 { 0.0 } else { cfg.spread * 0.35 * ((i % 5) as f32 * 0.5 - 1.0) };
                for (side, s) in [x + deep, y + deep].into_iter().enumerate() {
                    let f = &mut v.filters[side];
                    let s = s * heat * 0.55;
                    f.process(s, g, k, cfg.filter);
                    let z = f.process(s, g, k, cfg.filter);
                    out[side] += z * v.level * cool * if side == 0 { 1.0 - place } else { 1.0 + place };
                }
            }
            self.scope.push((out[0] + out[1]) * 0.5);
            let (cl, cr) = self.ensemble.process(out[0], out[1], 0.55);
            out[0] += (cl - out[0] * 0.3) * cfg.chorus;
            out[1] += (cr - out[1] * 0.3) * cfg.chorus;
            let old = self.echo[(self.echo_at + ECHO - back) % ECHO];
            let mut wet = [0.0; 2];
            for side in 0..2 {
                wet[side] = self.echo_tone[side].process(old[side], tone, 1.3).0;
                self.echo[self.echo_at][1 - side] = out[side] * cfg.echo + wet[side] * 0.42;
                out[side] += wet[side];
            }
            self.echo_at = (self.echo_at + 1) % ECHO;
            let (wl, wr) = self.room.process(out[0], out[1]);
            self.gain += (cfg.gain - self.gain) * 0.001;
            for (side, (sample, w)) in [(l, wl), (r, wr)].into_iter().enumerate() {
                let y = out[side] + w * cfg.room;
                self.dc[side] += 0.0008 * (y - self.dc[side]);
                *sample = limit((y - self.dc[side]) * self.gain * 0.5);
            }
        }
    }
}
