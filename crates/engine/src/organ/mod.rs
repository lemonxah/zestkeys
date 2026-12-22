mod stops;

use crate::kernels::{self, BLOCK, LANES, V};
use crate::limit;
use crate::math::{Rng, curve};
use crate::room::Room;
use std::f64::consts::TAU;
pub use stops::{DIVISIONS, Division, Pipe, Pitch, STOPS, Stop};

pub const FIRST_KEY: u8 = 36;
pub const LAST_KEY: u8 = 96;
pub const KEYS: usize = 61;
pub const PEDAL_KEYS: usize = 32;
const HARMONICS: usize = 40;
const CHUNKS: usize = HARMONICS / LANES;
const POOL: usize = 640;
const NONE: u16 = u16::MAX;
const OUTPUT: f32 = 0.055;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Temperament {
    #[default]
    Equal,
    Vallotti,
    Werckmeister,
    Kirnberger,
    Meantone,
}

impl Temperament {
    fn cents(self) -> [f64; 12] {
        match self {
            Temperament::Equal => [0.0; 12],
            Temperament::Vallotti => [
                5.9, 0.0, 2.0, 3.9, -2.0, 7.8, -2.0, 3.9, 2.0, 0.0, 5.9, -3.9,
            ],
            Temperament::Werckmeister => [
                11.7, 2.0, 3.9, 5.9, 2.0, 9.8, 0.0, 7.8, 3.9, 0.0, 7.8, 3.9,
            ],
            Temperament::Kirnberger => [
                10.3, 0.5, 3.4, 4.4, -3.4, 8.3, 0.5, 6.8, 2.4, 0.0, 6.3, -1.5,
            ],
            Temperament::Meantone => [
                10.3, -13.7, 3.4, 20.5, -3.4, 13.7, -10.3, 6.8, -17.1, 0.0, 17.1, -6.8,
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub stops: [bool; STOPS.len()],
    pub levels: [f32; STOPS.len()],
    pub gain: f32,
    pub tuning: f32,
    pub temperament: Temperament,
    pub brightness: f32,
    pub scale: f32,
    pub reed: f32,
    pub chiff: f32,
    pub speech: f32,
    pub detune: f32,
    pub breath: f32,
    pub action: f32,
    pub wind: f32,
    pub tremulant: [bool; 3],
    pub tremulant_rate: f32,
    pub tremulant_depth: f32,
    pub expression: f32,
    pub width: f32,
    pub room: f32,
    pub decay: f32,
    pub warmth: f32,
    pub swell_to_great: bool,
    pub positive_to_great: bool,
    pub swell_to_positive: bool,
    pub great_to_pedal: bool,
    pub swell_to_pedal: bool,
    pub swell_octave: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            stops: std::array::from_fn(|i| STOPS[i].default),
            levels: [0.0; STOPS.len()],
            gain: 1.0,
            tuning: 440.0,
            temperament: Temperament::Equal,
            brightness: 0.0,
            scale: 0.0,
            reed: 0.0,
            chiff: 1.0,
            speech: 1.0,
            detune: 1.0,
            breath: 1.0,
            action: 0.5,
            wind: 0.35,
            tremulant: [false; 3],
            tremulant_rate: 5.2,
            tremulant_depth: 0.5,
            expression: 1.0,
            width: 1.0,
            room: 0.45,
            decay: 3.2,
            warmth: 0.5,
            swell_to_great: false,
            positive_to_great: false,
            swell_to_positive: false,
            great_to_pedal: false,
            swell_to_pedal: false,
            swell_octave: false,
        }
    }
}

impl Settings {
    fn same_pipes(&self, o: &Settings) -> bool {
        self.tuning == o.tuning
            && self.temperament == o.temperament
            && self.brightness == o.brightness
            && self.scale == o.scale
            && self.reed == o.reed
            && self.chiff == o.chiff
            && self.speech == o.speech
            && self.detune == o.detune
    }

    fn same_action(&self, o: &Settings) -> bool {
        self.stops == o.stops
            && self.swell_to_great == o.swell_to_great
            && self.positive_to_great == o.positive_to_great
            && self.swell_to_positive == o.swell_to_positive
            && self.great_to_pedal == o.great_to_pedal
            && self.swell_to_pedal == o.swell_to_pedal
            && self.swell_octave == o.swell_octave
    }
}

#[derive(Clone, Copy)]
struct Rank {
    stop: usize,
    index: usize,
}

#[derive(Clone)]
struct Voicing {
    freq: f32,
    chunks: usize,
    amp: [V; CHUNKS],
    chiff: [V; CHUNKS],
    rate: [V; CHUNKS],
    release: f32,
    chiff_fall: f32,
    air: f32,
    pan: f32,
}

struct Speaking {
    active: bool,
    on: bool,
    pipe: usize,
    division: usize,
    stop: usize,
    chunks: usize,
    re: [V; CHUNKS],
    im: [V; CHUNKS],
    gain: [V; CHUNKS],
    chiff: f32,
    drift: f32,
    fade: f32,
}

#[derive(Clone, Copy)]
struct Wind {
    pressure: f32,
    speed: f32,
    draw: f32,
    noise: f32,
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    ranks: Vec<Rank>,
    pipes: Vec<Voicing>,
    rebuild: usize,
    playing: Vec<u16>,
    pool: Vec<Speaking>,
    held: [[bool; KEYS]; 4],
    sounding: [[bool; KEYS]; 4],
    stale: bool,
    wind: [Wind; 4],
    phase: f32,
    shutter: f32,
    box_low: [f32; 2],
    noise: Rng,
    noise_low: [f32; 2],
    noise_high: [f32; 2],
    click: f32,
    click_low: f32,
    room: Room<16>,
    gain: f32,
    wet: f32,
}

fn flue(n: f64, freq: f64, slope: f64, radius: f64) -> f64 {
    let cutoff = 343.0 / (TAU * radius) * 0.75;
    n.powf(-slope) / (1.0 + (n * freq / cutoff).powi(2)).powf(1.1)
}

fn bump(f: f64, centre: f64, octaves: f64) -> f64 {
    (-((f / centre).log2() / octaves).powi(2)).exp()
}

fn harmonic(pipe: Pipe, n: usize, freq: f64, cfg: &Settings) -> f64 {
    let x = n as f64;
    let odd = n % 2 == 1;
    let bright = cfg.brightness as f64;
    let radius = |scale: f64, halves: f64| {
        let steps = 12.0 * (freq * halves / 65.4).log2();
        0.0778 * 2.0f64.powf((scale + cfg.scale as f64 - steps) / 16.0)
    };
    match pipe {
        Pipe::Open { slope, scale } => flue(x, freq, slope - 0.5 * bright, radius(scale, 1.0)),
        Pipe::Stopped { slope, scale, chimney } => {
            let base = flue(x, freq, slope - 0.5 * bright, radius(scale, 2.0) * 0.8);
            let window = 1.0 + chimney * 3.0 * bump(x, 5.0, 0.5);
            if odd { base * window } else { base * 0.06 }
        }
        Pipe::Conical { slope, formant } => {
            let f = x * freq;
            let slope = slope - 0.4 * cfg.reed as f64;
            let body = 0.35 + 1.6 * bump(f, formant * (freq / 260.0).powf(0.25), 1.3);
            let start = 1.0 - 0.45 * (-(x - 1.0)).exp();
            x.powf(-slope) * body * start / (1.0 + (f / 5200.0).powi(2))
        }
        Pipe::Cylindrical { slope, formant } => {
            let f = x * freq;
            let slope = slope - 0.4 * cfg.reed as f64;
            let even = 0.12 + 0.5 * (1.0 - (-(x / 9.0)).exp());
            let body = 0.4 + 1.8 * bump(f, formant, 0.8) + 0.7 * bump(f, formant * 3.4, 0.5);
            x.powf(-slope) * body * if odd { 1.0 } else { even } / (1.0 + (f / 4800.0).powi(2))
        }
    }
}

fn hearing(f: f64) -> f64 {
    let f2 = f * f;
    let a = 12194.0f64.powi(2) * f2 * f2
        / ((f2 + 20.6f64.powi(2))
            * ((f2 + 107.7f64.powi(2)) * (f2 + 737.9f64.powi(2))).sqrt()
            * (f2 + 12194.0f64.powi(2)));
    a.powf(0.45)
}

fn voice(rank: Rank, key: usize, cfg: &Settings, sample_rate: f32) -> Voicing {
    let stop = &STOPS[rank.stop];
    let midi = key + FIRST_KEY as usize;
    let mut rng = Rng::new((rank.stop * 1000 + rank.index * 100 + key + 17) as u64);
    let ratio = match stop.pitch {
        Pitch::Unison(r) => r,
        Pitch::Mixture(table, _) => table[(key / 12).min(5)][rank.index],
    };
    let cents = cfg.temperament.cents()[midi % 12]
        + stop.cents
        + 1.1 * cfg.detune as f64 * rng.gauss().clamp(-2.0, 2.0);
    let mut freq =
        cfg.tuning as f64 * 2.0f64.powf((midi as f64 - 69.0) / 12.0 + cents / 1200.0) * ratio;
    while freq > 8400.0 {
        freq *= 0.5;
    }
    let dt = 1.0 / sample_rate as f64;
    let limit = (0.45 / dt).min(15_000.0);
    let reed = matches!(stop.pipe, Pipe::Conical { .. } | Pipe::Cylindrical { .. });
    let count = ((limit / freq) as usize).clamp(1, HARMONICS);
    let mut amp = [V::default(); CHUNKS];
    let mut chiff = [V::default(); CHUNKS];
    let mut rate = [V::default(); CHUNKS];
    let mut power = 0.0;
    let mut raw = [0.0f64; HARMONICS];
    for (i, slot) in raw.iter_mut().take(count).enumerate() {
        let n = i + 1;
        let wobble = 10.0f64.powf(1.3 * rng.gauss().clamp(-2.0, 2.0) / 20.0);
        *slot = harmonic(stop.pipe, n, freq, cfg) * wobble;
        power += (*slot * hearing(n as f64 * freq)).powi(2);
    }
    let compass = curve(&[(36.0, 1.5), (60.0, 0.0), (96.0, -3.5)], midi as f64);
    let level = 10.0f64.powf((stop.level + compass + 0.6 * rng.gauss()) / 20.0) / power.sqrt();
    let period = 1.0 / freq;
    let speech = cfg.speech as f64;
    let attack = if reed {
        (4.0 * period).clamp(0.006, 0.045)
    } else {
        (7.0 * period).clamp(0.007, 0.11)
    } * speech;
    let accent = match stop.pipe {
        Pipe::Stopped { .. } => [0.1, 0.05, 1.0, 0.05, 0.5, 0.0, 0.2],
        _ => [0.05, 1.0, 0.6, 0.3, 0.15, 0.1, 0.05],
    };
    for i in 0..count {
        let (c, l) = (i / LANES, i % LANES);
        let n = (i + 1) as f64;
        amp[c].0[l] = (raw[i] * level) as f32;
        let a = accent.get(i).copied().unwrap_or(0.0);
        chiff[c].0[l] = (a * raw[0] * level * stop.chiff * cfg.chiff as f64 * 0.55) as f32;
        let tau = if reed { attack } else { attack / n.powf(0.35) };
        rate[c].0[l] = (dt / tau) as f32;
    }
    let side = if key % 2 == 0 { -1.0 } else { 1.0 };
    let spread = 0.12 + 0.28 * (1.0 - key as f64 / KEYS as f64);
    Voicing {
        freq: freq as f32,
        chunks: count.div_ceil(LANES),
        amp,
        chiff,
        rate,
        release: (dt / (6.0 * period).clamp(0.012, 0.07)) as f32,
        chiff_fall: (dt / (9.0 * period).clamp(0.012, 0.06)) as f32,
        air: (0.02 * (freq / 260.0).powf(-0.6) * level * raw[0]).min(1.0) as f32,
        pan: (side * spread + 0.06 * rng.bipolar()) as f32,
    }
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let mut ranks = Vec::new();
        for (stop, s) in STOPS.iter().enumerate() {
            let count = match s.pitch {
                Pitch::Unison(_) => 1,
                Pitch::Mixture(_, n) => n,
            };
            ranks.extend((0..count).map(|index| Rank { stop, index }));
        }
        let pipes: Vec<Voicing> = ranks
            .iter()
            .flat_map(|r| (0..KEYS).map(|k| voice(*r, k, &settings, sample_rate)))
            .collect();
        let count = pipes.len();
        let z = [V::default(); CHUNKS];
        let mut engine = Self {
            sample_rate,
            settings,
            ranks,
            pipes,
            rebuild: count,
            playing: vec![NONE; count],
            pool: (0..POOL)
                .map(|_| Speaking {
                    active: false,
                    on: false,
                    pipe: 0,
                    division: 0,
                    stop: 0,
                    chunks: 0,
                    re: z,
                    im: z,
                    gain: z,
                    chiff: 0.0,
                    drift: 0.0,
                    fade: 1.0,
                })
                .collect(),
            held: [[false; KEYS]; 4],
            sounding: [[false; KEYS]; 4],
            stale: false,
            wind: [Wind { pressure: 1.0, speed: 0.0, draw: 0.0, noise: 0.0 }; 4],
            phase: 0.0,
            shutter: settings.expression,
            box_low: [0.0; 2],
            noise: Rng::new(4242),
            noise_low: [0.0; 2],
            noise_high: [0.0; 2],
            click: 0.0,
            click_low: 0.0,
            room: Room::new(sample_rate, 0.041, 0.137),
            gain: settings.gain,
            wet: settings.room,
        };
        engine.tune_room();
        engine
    }

    fn tune_room(&mut self) {
        self.room.set_decay(self.settings.decay);
        self.room.set_tone(9000.0 * 0.12f32.powf(self.settings.warmth));
    }

    pub fn reset(&mut self) {
        for s in &mut self.pool {
            s.active = false;
        }
        self.playing.fill(NONE);
        self.held = [[false; KEYS]; 4];
        self.sounding = [[false; KEYS]; 4];
        self.wind = [Wind { pressure: 1.0, speed: 0.0, draw: 0.0, noise: 0.0 }; 4];
        self.click = 0.0;
        self.room.reset();
    }

    pub fn set(&mut self, settings: Settings) {
        if !self.settings.same_pipes(&settings) {
            self.rebuild = 0;
        }
        if !self.settings.same_action(&settings) {
            self.stale = true;
        }
        let room = self.settings.decay != settings.decay || self.settings.warmth != settings.warmth;
        self.settings = settings;
        if room {
            self.tune_room();
        }
    }

    fn index(division: Division, key: u8) -> Option<usize> {
        let k = key.checked_sub(FIRST_KEY)? as usize;
        let top = if division == Division::Pedal { PEDAL_KEYS } else { KEYS };
        (k < top).then_some(k)
    }

    pub fn note_on(&mut self, division: Division, key: u8) {
        if let Some(k) = Self::index(division, key) {
            self.held[division as usize][k] = true;
            self.stale = true;
            self.click = (self.click + 0.35).min(1.0);
        }
    }

    pub fn note_off(&mut self, division: Division, key: u8) {
        if let Some(k) = Self::index(division, key) {
            if self.held[division as usize][k] {
                self.held[division as usize][k] = false;
                self.stale = true;
                self.click = (self.click + 0.2).min(1.0);
            }
        }
    }

    pub fn all_notes_off(&mut self) {
        self.held = [[false; KEYS]; 4];
        self.stale = true;
    }

    pub fn is_sounding(&self, division: Division, k: usize) -> bool {
        self.sounding[division as usize][k]
    }

    pub fn pressure(&self, division: Division) -> f32 {
        self.wind[division as usize].pressure
    }

    pub fn active_pipes(&self) -> usize {
        self.pool.iter().filter(|s| s.active).count()
    }

    fn sync(&mut self) {
        self.stale = false;
        let c = &self.settings;
        let [great, swell, positive, pedal] = self.held;
        let mut on = [great, swell, positive, pedal];
        for k in 0..KEYS {
            on[0][k] |= c.great_to_pedal && pedal[k];
            let to_positive = positive[k] || (c.positive_to_great && on[0][k]);
            on[2][k] = to_positive;
            on[1][k] |= (c.swell_to_great && on[0][k])
                || (c.swell_to_positive && positive[k])
                || (c.swell_to_pedal && pedal[k]);
        }
        if c.swell_octave {
            for k in (12..KEYS).rev() {
                on[1][k] |= on[1][k - 12];
            }
        }
        self.sounding = on;
        for r in 0..self.ranks.len() {
            let stop = self.ranks[r].stop;
            let division = STOPS[stop].division as usize;
            for k in 0..KEYS {
                let pipe = r * KEYS + k;
                let want = c.stops[stop] && on[division][k];
                let slot = self.playing[pipe];
                if slot != NONE {
                    let s = &mut self.pool[slot as usize];
                    if want && !s.on {
                        s.chiff = 1.0;
                    }
                    s.on = want;
                } else if want {
                    let Some(free) = self.pool.iter().position(|s| !s.active) else {
                        continue;
                    };
                    self.playing[pipe] = free as u16;
                    let s = &mut self.pool[free];
                    s.active = true;
                    s.on = true;
                    s.pipe = pipe;
                    s.division = division;
                    s.stop = stop;
                    s.chunks = self.pipes[pipe].chunks;
                    s.gain = [V::default(); CHUNKS];
                    s.chiff = 1.0;
                    s.drift = 0.0;
                    s.fade = 1.0;
                    let mut seed = (pipe as u32).wrapping_mul(2_654_435_761) | 1;
                    for c in 0..CHUNKS {
                        for l in 0..LANES {
                            seed ^= seed << 13;
                            seed ^= seed >> 17;
                            seed ^= seed << 5;
                            let phase = seed as f32 / u32::MAX as f32 * std::f32::consts::TAU;
                            let (b, a) = phase.sin_cos();
                            s.re[c].0[l] = a;
                            s.im[c].0[l] = b;
                        }
                    }
                }
            }
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            self.block(l, r);
        }
    }

    fn blow(&mut self, dt: f32) {
        let c = &self.settings;
        self.phase = (self.phase + c.tremulant_rate * dt).fract();
        let swing = (self.phase * std::f32::consts::TAU).sin();
        for (d, w) in self.wind.iter_mut().enumerate() {
            let sag = (w.draw * 0.0035 * c.wind).min(0.18);
            let spring = 30.0f32;
            let pull = (1.0 - sag - w.pressure) * spring * spring - w.speed * spring * 0.55;
            w.speed += pull * dt;
            w.pressure += w.speed * dt;
            if d < 3 && c.tremulant[d] {
                let target = swing * 0.16 * c.tremulant_depth;
                w.noise += (target - w.noise) * (dt / 0.02).min(1.0);
            } else {
                w.noise -= w.noise * (dt / 0.05).min(1.0);
            }
            w.draw = 0.0;
        }
    }

    fn block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        if self.stale {
            self.sync();
        }
        for _ in 0..12 {
            if self.rebuild >= self.pipes.len() {
                break;
            }
            let rank = self.ranks[self.rebuild / KEYS];
            self.pipes[self.rebuild] =
                voice(rank, self.rebuild % KEYS, &self.settings, self.sample_rate);
            self.rebuild += 1;
        }
        let dt = n as f32 / self.sample_rate;
        self.blow(dt);
        let cfg = self.settings;
        let levels: [f32; STOPS.len()] =
            std::array::from_fn(|i| 10.0f32.powf(cfg.levels[i] / 20.0));

        let mut open = [[0.0f32; BLOCK]; 2];
        let mut boxed = [[0.0f32; BLOCK]; 2];
        let mut air = [0.0f32; 2];
        for s in self.pool.iter_mut().filter(|s| s.active) {
            let p = &self.pipes[s.pipe];
            let w = &mut self.wind[s.division];
            let pressure = (w.pressure + w.noise).clamp(0.3, 1.5);
            w.draw += (260.0 / p.freq).sqrt().min(4.0);
            s.drift += -s.drift * dt * 3.0 + self.noise.bipolar() as f32 * dt.sqrt() * 0.0006 * cfg.detune;
            let bend = 1.0 + 0.055 * (pressure - 1.0) + s.drift;
            let theta = std::f32::consts::TAU * p.freq * bend / self.sample_rate;
            let (base_i, base_r) = theta.sin_cos();
            let mut cr = [V::default(); CHUNKS];
            let mut ci = [V::default(); CHUNKS];
            let (mut a, mut b) = (base_r, base_i);
            for c in 0..s.chunks {
                for l in 0..LANES {
                    cr[c].0[l] = a;
                    ci[c].0[l] = b;
                    let na = a * base_r - b * base_i;
                    b = a * base_i + b * base_r;
                    a = na;
                }
            }
            let loud = pressure * levels[s.stop];
            let lean = pressure - 1.0;
            let flutter = 0.035 * cfg.breath;
            let mut next = s.gain;
            let mut peak = 0.0f32;
            for c in 0..s.chunks {
                for l in 0..LANES {
                    let g = s.gain[c].0[l];
                    let v = if s.on {
                        let order = (c * LANES + l) as f32;
                        let tilt = (1.0 + lean * order * 0.25).clamp(0.2, 2.5);
                        let target = loud * tilt * p.amp[c].0[l] + levels[s.stop] * s.chiff * p.chiff[c].0[l];
                        g + (target - g) * (p.rate[c].0[l] * n as f32).min(1.0)
                    } else {
                        g * (1.0 - (p.release * n as f32).min(0.9))
                    };
                    next[c].0[l] = v;
                    peak = peak.max(v.abs());
                }
            }
            s.chiff *= 1.0 - (p.chiff_fall * n as f32).min(0.9);
            let mut played = next;
            if flutter > 0.0 && s.on {
                for lane in played[..s.chunks].iter_mut() {
                    let r = self.noise.bipolar() as f32;
                    let q = self.noise.bipolar() as f32;
                    for l in 0..LANES {
                        let mixed = if l % 2 == 0 { r } else { q };
                        let sign = if l % 4 < 2 { 1.0 } else { -1.0 };
                        lane.0[l] *= 1.0 + flutter * mixed * sign;
                    }
                }
            }
            let mut out = [0.0f32; BLOCK];
            kernels::tones(
                &mut s.re[..s.chunks],
                &mut s.im[..s.chunks],
                &cr[..s.chunks],
                &ci[..s.chunks],
                &s.gain[..s.chunks],
                &played[..s.chunks],
                &mut out[..n],
            );
            s.gain = played;
            if !s.on && peak < 1.0e-6 {
                s.active = false;
                self.playing[s.pipe] = NONE;
                continue;
            }
            let pan = p.pan * cfg.width;
            let (gl, gr) = (0.5 * (1.0 - pan), 0.5 * (1.0 + pan));
            let swell = s.division == Division::Swell as usize;
            let bus = if swell { &mut boxed } else { &mut open };
            for i in 0..n {
                bus[0][i] += out[i] * gl;
                bus[1][i] += out[i] * gr;
            }
            if s.on {
                air[swell as usize] += p.air * levels[s.stop];
            }
        }

        let hiss = 1.0 - (-std::f32::consts::TAU * 4200.0 / self.sample_rate).exp();
        let floor = 1.0 - (-std::f32::consts::TAU * 700.0 / self.sample_rate).exp();
        for (b, bus) in [&mut open, &mut boxed].into_iter().enumerate() {
            let amount = (air[b] * cfg.breath * 4.0).min(0.6);
            if amount <= 0.0 {
                continue;
            }
            for i in 0..n {
                let white = self.noise.bipolar() as f32;
                self.noise_low[b] += hiss * (white - self.noise_low[b]);
                self.noise_high[b] += floor * (self.noise_low[b] - self.noise_high[b]);
                let x = (self.noise_low[b] - self.noise_high[b]) * amount;
                bus[0][i] += x;
                bus[1][i] += x * 0.8;
            }
        }

        let sr = self.sample_rate;
        let glide = 1.0 - (-dt / 0.03).exp();
        self.shutter += (cfg.expression - self.shutter) * glide;
        self.gain += (cfg.gain - self.gain) * glide;
        self.wet += (cfg.room - self.wet) * glide;
        let shade = 1.0 - (-std::f32::consts::TAU * 500.0 * 32.0f32.powf(self.shutter) / sr).exp();
        let through = 0.13 + 0.87 * self.shutter.powf(1.5);
        let fall = (-1.0 / (0.012 * sr)).exp();
        for i in 0..n {
            let mut out = [0.0f32; 2];
            self.click *= fall;
            self.click_low += 0.12 * (self.noise.bipolar() as f32 - self.click_low);
            let knock = self.click_low * self.click * cfg.action * 0.8;
            for c in 0..2 {
                self.box_low[c] += shade * (boxed[c][i] - self.box_low[c]);
                out[c] = open[c][i] + self.box_low[c] * through + knock;
            }
            let (wl, wr) = self.room.process(out[0], out[1]);
            let dry = 1.0 - 0.45 * self.wet;
            left[i] = limit((out[0] * dry + wl * self.wet) * self.gain * OUTPUT);
            right[i] = limit((out[1] * dry + wr * self.wet) * self.gain * OUTPUT);
        }
        if self.click < 1.0e-6 {
            self.click = 0.0;
        }
    }
}
