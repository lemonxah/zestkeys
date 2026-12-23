mod board;
mod calibration;
mod case;
mod tone;
mod voice;

use crate::kernels::{self, BLOCK, BUSES, Halo};
use crate::limit;
use crate::math::Rng;
use crate::room::Room;
use board::Board;
use voice::Voice;

pub const FIRST_KEY: u8 = 21;
pub const LAST_KEY: u8 = 108;
pub const KEYS: usize = 88;

const OUTPUT: f32 = 0.105;
const CEILING: f32 = 0.78;
const THUMP: f32 = 2.0;
const STRUCTURE: f32 = 0.5;
const BRUSH: f32 = 0.9;
const TREAD: f32 = 1.8;
const LANDING: f32 = 0.5;
const SYMPATHY: f32 = 1.2;
const REAR: f32 = 4.0;
const SHINE: f32 = 12.0;
const GROWL: f32 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mics {
    pub across: f32,
    pub along: f32,
    pub height: f32,
    pub spacing: f32,
}

impl Default for Mics {
    fn default() -> Self {
        Self {
            across: 0.1,
            along: -0.2,
            height: 0.9,
            spacing: 0.7,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub gain: f32,
    pub hardness: f32,
    pub brightness: f32,
    pub dynamics: f32,
    pub strike: f32,
    pub detune: f32,
    pub sustain: f32,
    pub size: f32,
    pub tuning: f32,
    pub resonance: f32,
    pub duplex: f32,
    pub body: f32,
    pub noise: f32,
    pub pedal: f32,
    pub width: f32,
    pub room: f32,
    pub mics: Mics,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gain: 1.0,
            hardness: 0.0,
            brightness: 0.5,
            dynamics: 0.5,
            strike: 1.0,
            detune: 1.0,
            sustain: 1.0,
            size: 0.7,
            tuning: 440.0,
            resonance: 1.0,
            duplex: 1.0,
            body: 0.7,
            noise: 1.0,
            pedal: 1.0,
            width: 1.0,
            room: 0.32,
            mics: Mics::default(),
        }
    }
}

impl Settings {
    fn same_strings(&self, o: &Settings) -> bool {
        self.strike == o.strike
            && self.detune == o.detune
            && self.brightness == o.brightness
            && self.sustain == o.sustain
            && self.size == o.size
            && self.tuning == o.tuning
    }
}

pub struct Engine {
    sample_rate: f32,
    settings: Settings,
    voices: Vec<Voice>,
    dirty: [bool; KEYS],
    held: [bool; KEYS],
    latched: [bool; KEYS],
    pedal: f32,
    soft: bool,
    sostenuto: bool,
    board: Board,
    halos: Vec<Halo>,
    lifted: f32,
    rustle: f32,
    tread: f32,
    felt: [f32; 2],
    wood: [f32; 2],
    case: case::Case,
    room: Room<8>,
    direct: [[f32; 2]; 2],
    thump: f32,
    thump_low: [f32; 2],
    noise: Rng,
    smooth: Settings,
    ride: f32,
    under_shine: [f32; 2],
}

impl Engine {
    pub fn new(sample_rate: f32, settings: Settings) -> Self {
        let board = Board::new(sample_rate, settings.mics);
        let mut voices: Vec<Voice> = (0..KEYS)
            .map(|k| Voice::new(k + FIRST_KEY as usize))
            .collect();
        let mut halos: Vec<Halo> = (0..KEYS).map(|_| Halo::new()).collect();
        for (k, (v, h)) in voices.iter_mut().zip(&mut halos).enumerate() {
            v.gain = 10.0f32.powf(calibration::KEY_DB[k] / 20.0);
            v.build(&settings, sample_rate, &board, h);
        }
        let mut room = Room::new(sample_rate, 0.0231, 0.0611);
        room.set_decay(0.5 + 2.2 * settings.room);
        room.set_warmth(1.6, 16.0);
        room.set_tone(10_000.0);
        Self {
            sample_rate,
            settings,
            voices,
            dirty: [false; KEYS],
            held: [false; KEYS],
            latched: [false; KEYS],
            pedal: 0.0,
            soft: false,
            sostenuto: false,
            board,
            halos,
            lifted: 0.0,
            rustle: 0.0,
            tread: 0.0,
            felt: [0.0; 2],
            wood: [0.0; 2],
            case: case::Case::new(sample_rate),
            room,
            direct: [[0.0; 2]; 2],
            thump: 0.0,
            thump_low: [0.0; 2],
            noise: Rng::new(99),
            smooth: settings,
            ride: 1.0,
            under_shine: [0.0; 2],
        }
    }

    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.reset();
        }
        self.board.reset();
        for h in &mut self.halos {
            (h.re, h.im, h.energy) = (Default::default(), Default::default(), 0.0);
        }
        self.rustle = 0.0;
        self.tread = 0.0;
        self.felt = [0.0; 2];
        self.wood = [0.0; 2];
        self.lifted = 0.0;
        self.room.reset();
        self.case.reset();
        self.held = [false; KEYS];
        self.latched = [false; KEYS];
        self.pedal = 0.0;
        self.soft = false;
        self.sostenuto = false;
        self.direct = [[0.0; 2]; 2];
        self.thump = 0.0;
        self.thump_low = [0.0; 2];
        self.ride = 1.0;
        self.under_shine = [0.0; 2];
    }

    pub fn set(&mut self, settings: Settings) {
        if !self.settings.same_strings(&settings) {
            self.dirty = [true; KEYS];
        }
        if self.settings.room != settings.room {
            self.room.set_decay(0.5 + 2.2 * settings.room);
        }
        self.board.aim(settings.mics);
        self.settings = settings;
    }

    fn index(key: u8) -> Option<usize> {
        (FIRST_KEY..=LAST_KEY)
            .contains(&key)
            .then(|| (key - FIRST_KEY) as usize)
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        let Some(k) = Self::index(key) else { return };
        if velocity <= 0.0 {
            self.note_off(key);
            return;
        }
        self.held[k] = true;
        if self.dirty[k] {
            self.voices[k].build(&self.settings, self.sample_rate, &self.board, &mut self.halos[k]);
            self.dirty[k] = false;
        }
        let range = 4.0f32.powf(1.0 + 2.0 * self.settings.dynamics);
        let touch = 1.0 + 0.015 * self.noise.bipolar() as f32;
        let speed = 5.5 * range.powf(velocity.min(1.0) - 1.0) * touch;
        self.voices[k].strike(speed, self.soft);
        self.case.strike(k as f32 / (KEYS - 1) as f32, (speed / 5.5).powf(1.1));
        let weight = 0.2 + 0.8 * (k as f32 / 24.0).min(1.0);
        self.thump = (self.thump + 0.16 * weight * velocity * velocity).min(0.6);
    }

    pub fn note_off(&mut self, key: u8) {
        let Some(k) = Self::index(key) else { return };
        if self.held[k] {
            self.held[k] = false;
            self.thump = (self.thump + 0.02).min(0.6);
        }
    }

    pub fn sustain_pedal(&mut self, value: f32) {
        self.pedal = value.clamp(0.0, 1.0);
    }

    pub fn soft_pedal(&mut self, value: f32) {
        self.soft = value >= 0.5;
    }

    pub fn sostenuto_pedal(&mut self, value: f32) {
        let down = value >= 0.5;
        if down && !self.sostenuto {
            self.latched = self.held;
        } else if !down {
            self.latched = [false; KEYS];
        }
        self.sostenuto = down;
    }

    pub fn all_notes_off(&mut self) {
        self.held = [false; KEYS];
        self.latched = [false; KEYS];
        self.pedal = 0.0;
    }

    pub fn level(&self, k: usize) -> f32 {
        self.voices[k].level
    }

    pub fn is_held(&self, k: usize) -> bool {
        self.held[k]
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active()).count()
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            self.block(l, r);
        }
    }

    fn block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        if let Some(k) = self.dirty.iter().position(|d| *d) {
            self.voices[k].build(&self.settings, self.sample_rate, &self.board, &mut self.halos[k]);
            self.dirty[k] = false;
        }

        self.board.step();

        let dt = 1.0 / self.sample_rate;
        let glide = 1.0 - (-(n as f32) * dt / 0.02).exp();
        let from = self.smooth;
        let to = self.settings;
        let mix = |a: f32, b: f32| if (b - a).abs() < 1.0e-5 { b } else { a + (b - a) * glide };
        self.smooth = Settings {
            gain: mix(from.gain, to.gain),
            hardness: to.hardness,
            brightness: mix(from.brightness, to.brightness),
            resonance: mix(from.resonance, to.resonance),
            duplex: mix(from.duplex, to.duplex),
            body: mix(from.body, to.body),
            noise: mix(from.noise, to.noise),
            pedal: mix(from.pedal, to.pedal),
            width: mix(from.width, to.width),
            room: mix(from.room, to.room),
            ..to
        };
        let cfg = self.smooth;

        let lift = ((self.pedal - 0.25) / 0.5).clamp(0.0, 1.0);
        let lift = lift * lift * (3.0 - 2.0 * lift);
        let hardness = 8.0f32.powf(cfg.hardness);
        let lively = 1.0 - cfg.brightness;
        let shine = 10.0f32.powf(cfg.brightness * SHINE / 20.0) - 1.0;
        let split = 1.0 - (-std::f32::consts::TAU * 1300.0 * dt).exp();

        self.rustle = (self.rustle + (lift - self.lifted).max((self.lifted - lift) * LANDING)).min(1.0);
        self.lifted = lift;

        let mut buses = [[0.0f32; BLOCK]; BUSES];
        let mut bridge = [0.0f32; BLOCK];
        for (k, (v, h)) in self.voices.iter_mut().zip(&mut self.halos).enumerate() {
            let up = self.held[k] || self.latched[k];
            v.move_damper(if up { 0.0 } else { 1.0 - lift }, n, h);
            let mut knock = [0.0f32; BLOCK];
            v.render(&mut knock[..n], hardness, lively, GROWL);
            h.own = v.own;
            v.level += h.energy.sqrt();
            let place = k as f32 / (KEYS - 1) as f32 * (BUSES - 1) as f32;
            let bus = (place as usize).min(BUSES - 2);
            let t = place - bus as f32;
            for s in 0..n {
                bridge[s] += v.own[s] + knock[s] * cfg.noise * STRUCTURE;
                let x = v.own[s] + knock[s] * cfg.noise;
                buses[bus][s] += x * (1.0 - t);
                buses[bus + 1][s] += x * t;
            }
        }
        if self.rustle.max(self.tread) > 1.0e-5 {
            let tau = std::f32::consts::TAU;
            let calm = (-dt / 0.055).exp();
            let swell = 1.0 - (-dt / 0.012).exp();
            let felt = 1.0 - (-tau * 260.0 * dt).exp();
            let wood = 1.0 - (-tau * 85.0 * dt).exp();
            let even = (self.sample_rate / 48_000.0).sqrt() * cfg.pedal;
            for s in 0..n {
                self.rustle *= calm;
                self.tread += swell * (self.rustle - self.tread);
                let x = self.noise.bipolar() as f32 * self.tread * even;
                self.felt[0] += felt * (x - self.felt[0]);
                self.felt[1] += felt * (self.felt[0] - self.felt[1]);
                self.wood[0] += wood * (x - self.wood[0]);
                self.wood[1] += wood * (self.wood[0] - self.wood[1]);
                bridge[s] += self.felt[1] * BRUSH;
                buses[0][s] += self.wood[1] * TREAD * 0.5;
                buses[1][s] += self.wood[1] * TREAD;
                buses[2][s] += self.wood[1] * TREAD * 0.5;
            }
        } else {
            self.felt = [0.0; 2];
            self.wood = [0.0; 2];
        }

        let fall = (-dt / 0.022).exp();
        let soften = 1.0 - (-std::f32::consts::TAU * 380.0 * dt).exp();
        for s in 0..n {
            self.thump *= fall;
            if self.thump < 1.0e-6 {
                self.thump = 0.0;
                self.thump_low = [0.0; 2];
                break;
            }
            self.thump_low[0] += soften * (self.noise.bipolar() as f32 - self.thump_low[0]);
            self.thump_low[1] += soften * (self.thump_low[0] - self.thump_low[1]);
            let x = self.thump_low[1] * self.thump * cfg.noise * THUMP;
            bridge[s] += x * STRUCTURE;
            buses[0][s] += x * 0.4;
            buses[1][s] += x;
            buses[2][s] += x * 0.7;
        }

        kernels::couple(&mut self.halos, &bridge[..n], cfg.resonance * SYMPATHY, cfg.duplex * REAR, &mut buses);

        let mut bl = [0.0f32; BLOCK];
        let mut br = [0.0f32; BLOCK];
        self.board.render(&buses, &mut bl[..n], &mut br[..n]);

        self.case.render(cfg.noise, &mut bl[..n], &mut br[..n]);

        const PAN: [f32; BUSES] = [0.68, 0.58, 0.44, 0.34];
        let press = 1.0 - (-dt / 0.0008).exp();
        let recover = 1.0 - (-dt / 0.18).exp();
        let high = 1.0 - (-std::f32::consts::TAU * 350.0 * dt).exp();
        let low = 1.0 - (-std::f32::consts::TAU * 7000.0 * dt).exp();
        for s in 0..n {
            let mut dry = [0.0f32; 2];
            for (j, pan) in PAN.iter().enumerate() {
                dry[0] += buses[j][s] * pan;
                dry[1] += buses[j][s] * (1.0 - pan);
            }
            for (d, z) in dry.iter_mut().zip(&mut self.direct) {
                z[0] += high * (*d - z[0]);
                z[1] += low * (*d - z[0] - z[1]);
                *d = z[1] * (1.0 - cfg.body) * 0.9;
            }
            let l = bl[s] * cfg.body + dry[0];
            let r = br[s] * cfg.body + dry[1];
            let mut lit = [l, r];
            for (x, z) in lit.iter_mut().zip(&mut self.under_shine) {
                *z += split * (*x - *z);
                *x += (*x - *z) * shine;
            }
            let [l, r] = lit;
            let mid = (l + r) * 0.5;
            let side = (l - r) * 0.5 * cfg.width;
            let (l, r) = (mid + side, mid - side);
            let (wl, wr) = self.room.process(l, r);
            let wet = cfg.room * 0.9;
            let l = (l + wl * wet) * cfg.gain * OUTPUT;
            let r = (r + wr * wet) * cfg.gain * OUTPUT;
            let room = CEILING / l.abs().max(r.abs()).max(CEILING);
            let speed = if room < self.ride { press } else { recover };
            self.ride += speed * (room - self.ride);
            left[s] = limit(l * self.ride);
            right[s] = limit(r * self.ride);
        }
    }
}
