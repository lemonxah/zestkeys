use crate::body::{Body, Shape};
use crate::filters::{Biquad, Saturator};
use crate::kernels::{self, BLOCK, LANES, V};
use crate::limit;
use crate::math::{Rng, log_curve};
use crate::parts::Svf;
use crate::room::Room;
use std::f64::consts::{PI, TAU};

pub const FIRST_KEY: u8 = 28;
pub const BASS_FIRST: u8 = 23;
pub const BASS_LAST: u8 = 67;
pub const LAST_KEY: u8 = 96;
pub const OPEN: [u8; 6] = [40, 45, 50, 55, 59, 64];
const NONE: u8 = 240;
pub const BASS: [u8; 6] = [28, 33, 38, 43, NONE, NONE];
pub const BASS_FIVE: [u8; 6] = [23, 28, 33, 38, 43, NONE];
const PARTIALS: usize = 64;
const CHUNKS: usize = PARTIALS * 2 / LANES;
const SCALE_CM: f64 = 65.0;
const ACOUSTIC: f32 = 1.6;
const FRETS: u8 = 22;
const GATHER: f32 = 0.024;
const HAMMER_REACH: i32 = 4;
const SLIDE_REACH: i32 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Model {
    #[default]
    Steel,
    Nylon,
    Electric,
    Bass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Hand {
    #[default]
    Fingers,
    Pick,
    Slap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Fingers,
    Lead,
    Strum,
    Rhythm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stroke {
    #[default]
    Down,
    Up,
    Alternate,
    Keys,
}

pub const PATTERNS: [(&str, &str); 12] = [
    ("Campfire", "D...D.u...u.D.u."),
    ("Straight Eighths", "D.u.d.u.D.u.d.u."),
    ("Pop Ballad", "D.......D...D.u."),
    ("Driving Rock", "D.d.d.d.D.d.d.d."),
    ("Palm Chug", "m.m.m.m.m.m.m.D."),
    ("Funk Sixteenths", "Dxxux.xuxxDxu.xu"),
    ("Offbeat Skank", "..x.U.x...x.U.x."),
    ("Country Bass", "b...D.u.B...D.u."),
    ("Waltz", "b...D...D.u."),
    ("Fingerpicked", "b.3.2.1.B.2.1.3."),
    ("Arpeggio Up Down", "b.4.3.2.1.2.3.4."),
    ("Bossa", "b..e..e.B.e..e.."),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub model: Model,
    pub hand: Hand,
    pub five: bool,
    pub fretless: bool,
    pub mode: Mode,
    pub fretting: bool,
    pub voicing: bool,
    pub stroke: Stroke,
    pub pattern: u8,
    pub tempo: f32,
    pub swing: f32,
    pub slide: f32,
    pub squeak: f32,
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

impl Settings {
    fn open(&self) -> [u8; 6] {
        match (self.model, self.five) {
            (Model::Bass, true) => BASS_FIVE,
            (Model::Bass, false) => BASS,
            _ => OPEN,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            model: Model::Steel,
            hand: Hand::Fingers,
            five: false,
            fretless: false,
            mode: Mode::Fingers,
            fretting: true,
            voicing: true,
            stroke: Stroke::Down,
            pattern: 0,
            tempo: 110.0,
            swing: 0.0,
            slide: 0.11,
            squeak: 0.5,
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
    from: f32,
    along: f32,
    pitch: f32,
    smooth: bool,
}

impl Ringing {
    fn offset(&self) -> f32 {
        if self.along >= 1.0 {
            return 0.0;
        }
        let left = self.from * (1.0 - self.along);
        if self.smooth {
            return left;
        }
        let fret = left.round();
        let rest = left - fret;
        fret + rest * (2.0 * rest).abs().powi(3)
    }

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
            from: 0.0,
            along: 1.0,
            pitch: 60.0,
            smooth: false,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Touch {
    Pick,
    Hammer,
    Pull,
    Slide,
}

#[derive(Clone, Copy)]
struct Pending {
    key: u8,
    velocity: f32,
    wait: i32,
    touch: Touch,
    mute: f32,
}

#[derive(Clone, Copy)]
struct Down {
    key: u8,
    velocity: f32,
    string: Option<usize>,
    age: i32,
}

#[derive(Clone, Copy, Default)]
struct Squeak {
    left: f32,
    length: f32,
    pitch: f32,
    level: f32,
    phase: f32,
    band: Svf,
}

struct Strand {
    now: Ringing,
    old: Ringing,
    key: u8,
    fret: u8,
    held: bool,
    pending: Option<Pending>,
    scrape: f32,
    rest: f32,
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
    down: Vec<Down>,
    squeaks: [Squeak; 2],
    hand: f32,
    gather: i32,
    shape: [Option<u8>; 6],
    force: f32,
    lifted: bool,
    running: bool,
    clock: f32,
    step: usize,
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
        around: &[0.965, 0.988, 1.012, 1.036],
        passes: 3,
        most: None,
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
        around: &[0.965, 0.988, 1.012, 1.036],
        passes: 3,
        most: None,
    }
}

impl Strand {
    fn sung(&self) -> f32 {
        self.now.pitch + self.now.offset()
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
                rest: 9.0,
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
            down: Vec::with_capacity(32),
            squeaks: [Squeak::default(); 2],
            hand: 2.0,
            gather: -1,
            shape: [None; 6],
            force: 0.7,
            lifted: false,
            running: false,
            clock: 0.0,
            step: 0,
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
        if s.model == Model::Bass {
            self.tilt.high_pass(sr, 24.0 + 60.0 * s.drive, 0.7);
            self.stack[0].peak(sr, 80.0, 0.6, s.bass);
            self.stack[1].peak(sr, 550.0, 0.6, s.middle);
            self.stack[2].peak(sr, 2600.0, 0.5, s.treble);
            self.block_dc.high_pass(sr, 18.0, 0.7);
            self.cab[0].high_pass(sr, 38.0, 0.8);
            self.cab[1].peak(sr, 90.0, 1.0, 2.5);
            self.cab[2].peak(sr, 380.0, 0.8, -3.0);
            self.cab[3].peak(sr, 1900.0, 0.9, 2.5);
            self.cab[4].low_pass(sr, 5200.0, 0.7);
        }
        self.room.set_decay(0.4 + 2.2 * s.room);
        self.room.set_tone(5200.0);
    }

    pub fn range(&self) -> (u8, u8) {
        let open = self.settings.open();
        let top = open.iter().rev().find(|o| **o != NONE).copied().unwrap_or(open[0]);
        (open[0], top + FRETS)
    }

    pub fn set(&mut self, settings: Settings) {
        if self.settings == settings {
            return;
        }
        let turned = self.settings.mode != settings.mode || self.settings.open() != settings.open();
        self.settings = settings;
        self.wire();
        if turned {
            self.all_notes_off();
        }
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
        self.squeaks = [Squeak::default(); 2];
        self.silence();
    }

    fn silence(&mut self) {
        self.down.clear();
        self.gather = -1;
        self.shape = [None; 6];
        self.running = false;
        self.lifted = false;
    }

    fn reach(low: i32) -> i32 {
        if low >= 9 { 6 } else if low >= 5 { 5 } else { 4 }
    }

    fn fits(frets: &[Option<i32>; 6]) -> bool {
        let pressed = || frets.iter().flatten().copied().filter(|f| *f > 0);
        match (pressed().min(), pressed().max()) {
            (Some(low), Some(high)) => high - low <= Self::reach(low),
            _ => true,
        }
    }

    fn effort(&self, frets: &[Option<i32>; 6]) -> f32 {
        let mut cost = 0.0;
        let (mut low, mut high) = (99, 0);
        for f in frets.iter().flatten().copied() {
            cost += 0.12 * f as f32 + if f > 15 { 1.5 } else { 0.0 };
            if f > 0 {
                low = low.min(f);
                high = high.max(f);
                cost += 0.35;
            }
        }
        if low < 99 {
            cost += 0.45 * (high - low) as f32 + 0.3 * (low as f32 - self.hand).abs();
        }
        cost
    }

    fn search(
        &self,
        notes: &[(u8, Option<usize>)],
        frets: &mut [Option<i32>; 6],
        order: &mut [usize; 6],
        at: usize,
        extra: f32,
        best: &mut (f32, [usize; 6]),
    ) {
        let open = self.settings.open();
        if at == notes.len() {
            let cost = extra + self.effort(frets);
            if cost < best.0 {
                *best = (cost, *order);
            }
            return;
        }
        let (key, fixed) = notes[at];
        for i in 0..6 {
            if frets[i].is_some() || fixed.is_some_and(|f| f != i) {
                continue;
            }
            let fret = key as i32 - open[i] as i32;
            if !(0..=FRETS as i32).contains(&fret) {
                continue;
            }
            frets[i] = Some(fret);
            if Self::fits(frets) {
                order[at] = i;
                let s = &self.strands[i];
                let ringing = if s.now.chunks > 0 && !s.held && s.key != key {
                    0.6 + (s.now.energy.sqrt() * 2.0).min(2.0)
                } else {
                    0.0
                };
                let crossed = notes[..at].iter().zip(order.iter()).any(|(n, o)| (n.0 < key) != (*o < i));
                let crossing = if crossed { 1.2 } else { 0.0 };
                self.search(notes, frets, order, at + 1, extra + ringing + crossing, best);
            }
            frets[i] = None;
        }
    }

    fn finger(&mut self, key: u8) -> Option<usize> {
        let open = self.settings.open();
        let settled = (0.07 * self.sample_rate) as i32;
        let mut notes = [(0u8, None); 6];
        let mut count = 0;
        for d in &self.down {
            let Some(i) = d.string else { continue };
            if self.strands[i].key != d.key {
                continue;
            }
            if count == 5 {
                return None;
            }
            notes[count] = (d.key, (d.age > settled).then_some(i));
            count += 1;
        }
        notes[count] = (key, None);
        let mut best = (f32::MAX, [0; 6]);
        self.search(&notes[..=count], &mut [None; 6], &mut [0; 6], 0, 0.0, &mut best);
        if best.0 == f32::MAX {
            return None;
        }
        for n in 0..count {
            let (note, to) = (notes[n].0, best.1[n]);
            let Some(from) = self.strands.iter().position(|s| s.held && s.key == note) else { continue };
            if from == to {
                continue;
            }
            let (a, b) = (from.min(to), from.max(to));
            let (x, y) = self.strands.split_at_mut(b);
            std::mem::swap(&mut x[a], &mut y[0]);
            for d in &mut self.down {
                d.string = match d.string {
                    Some(i) if i == a => Some(b),
                    Some(i) if i == b => Some(a),
                    other => other,
                };
            }
            for i in [a, b] {
                self.strands[i].fret = self.strands[i].key.saturating_sub(open[i]);
            }
        }
        Some(best.1[count])
    }

    fn over(&self, key: u8, reach: i32) -> Option<usize> {
        let open = self.settings.open();
        let mut frets = [None; 6];
        for (f, s) in frets.iter_mut().zip(&self.strands) {
            if s.held {
                *f = Some(s.fret as i32);
            }
        }
        (0..6)
            .filter(|i| {
                let s = &self.strands[*i];
                let step = key as i32 - s.key as i32;
                let mut next = frets;
                next[*i] = Some(key as i32 - open[*i] as i32);
                s.held
                    && step > 0
                    && step <= reach
                    && key as i32 - open[*i] as i32 <= FRETS as i32
                    && Self::fits(&next)
            })
            .min_by_key(|i| key - self.strands[*i].key)
    }

    fn steal(&self, key: u8) -> usize {
        let open = self.settings.open();
        (0..6)
            .filter(|i| key >= open[*i] && key - open[*i] <= FRETS + 2)
            .min_by_key(|i| (self.strands[*i].held, key - open[*i]))
            .unwrap_or(if key < open[0] { 0 } else { open.iter().filter(|o| **o != NONE).count() - 1 })
    }

    fn play(&mut self, i: usize, key: u8, velocity: f32, wait: f32, touch: Touch, mute: f32) {
        let s = &mut self.strands[i];
        s.pending = Some(Pending {
            key,
            velocity,
            wait: (wait * self.sample_rate) as i32,
            touch,
            mute,
        });
        s.held = true;
        s.key = key;
    }

    pub fn note_on(&mut self, key: u8, velocity: f32) {
        let open = self.settings.open();
        if velocity <= 0.0 {
            return self.note_off(key);
        }
        let mode = self.settings.mode;
        if matches!(mode, Mode::Strum | Mode::Rhythm) {
            if key < open[0] {
                return self.trigger(key, velocity);
            }
            if self.down.is_empty() {
                self.force = 0.0;
            }
            self.down.retain(|d| d.key != key);
            self.enlist(key, velocity, None);
            self.force = self.force.max(velocity);
            self.gather = (GATHER * self.sample_rate) as i32;
            return;
        }
        self.down.retain(|d| d.key != key);
        if mode == Mode::Lead {
            self.lead(key, velocity);
            return;
        }
        let strict = self.settings.fretting;
        let mut touch = Touch::Pick;
        let place = self.finger(key).or_else(|| {
            let on = self.over(key, HAMMER_REACH);
            if on.is_some() {
                touch = Touch::Hammer;
            }
            on
        });
        let place = place.or_else(|| (!strict).then(|| self.steal(key)));
        self.enlist(key, velocity, place);
        if let Some(i) = place {
            self.play(i, key, velocity, 0.0, touch, 0.0);
        }
    }

    fn enlist(&mut self, key: u8, velocity: f32, string: Option<usize>) {
        if self.down.len() < 32 {
            self.down.push(Down { key, velocity, string, age: 0 });
        }
    }

    fn lead(&mut self, key: u8, velocity: f32) {
        let open = self.settings.open();
        let current = self.down.iter().rev().find_map(|d| {
            d.string.filter(|i| self.strands[*i].held && self.strands[*i].key == d.key)
        });
        if let Some(i) = current {
            let step = key as i32 - self.strands[i].key as i32;
            let fret = key as i32 - open[i] as i32;
            if (0..=FRETS as i32).contains(&fret) && step.abs() <= SLIDE_REACH && step != 0 {
                let touch = if step.abs() > HAMMER_REACH && step >= -8 {
                    Touch::Slide
                } else if step > 0 {
                    Touch::Hammer
                } else {
                    Touch::Pull
                };
                self.enlist(key, velocity, Some(i));
                self.play(i, key, velocity, 0.0, touch, 0.0);
                return;
            }
        }
        let place = (0..6)
            .filter(|i| key >= open[*i] && key - open[*i] <= FRETS)
            .min_by_key(|i| {
                let fret = (key - open[*i]) as f32;
                ((fret - self.hand - 1.0).abs() * 10.0) as i32 + if fret > 17.0 { 30 } else { 0 }
            })
            .unwrap_or_else(|| self.steal(key));
        for (n, s) in self.strands.iter_mut().enumerate() {
            if n != place {
                s.held = false;
            }
        }
        self.enlist(key, velocity, Some(place));
        self.play(place, key, velocity, 0.0, Touch::Pick, 0.0);
    }

    pub fn note_off(&mut self, key: u8) {
        let Some(at) = self.down.iter().position(|d| d.key == key) else { return };
        let gone = self.down.remove(at);
        if matches!(self.settings.mode, Mode::Strum | Mode::Rhythm) {
            if self.down.is_empty() {
                self.lifted = true;
            }
            return;
        }
        let Some(i) = gone.string else { return };
        if self.strands[i].key != key {
            return;
        }
        let under = self
            .down
            .iter()
            .filter(|d| d.string == Some(i))
            .max_by_key(|d| if self.settings.mode == Mode::Lead { -d.age } else { d.key as i32 })
            .copied();
        if let Some(back) = under {
            let step = back.key as i32 - key as i32;
            let touch = if step >= 0 {
                Touch::Hammer
            } else if (-8..-HAMMER_REACH).contains(&step) {
                Touch::Slide
            } else {
                Touch::Pull
            };
            self.play(i, back.key, back.velocity.min(gone.velocity), 0.0, touch, 0.0);
            return;
        }
        let s = &mut self.strands[i];
        s.held = false;
        if !self.pedal {
            s.scrape += 0.12;
        }
    }

    fn voice(&mut self) {
        let open = self.settings.open();
        let mut keys = [0u8; 12];
        let mut count = 0;
        for d in &self.down {
            if count < 12 {
                keys[count] = d.key;
                count += 1;
            }
        }
        let keys = &mut keys[..count];
        keys.sort_unstable();
        self.shape = [None; 6];
        if keys.is_empty() {
            return;
        }
        let mut wanted = 0u16;
        for k in keys.iter() {
            wanted |= 1 << (k % 12);
        }
        if self.settings.voicing && wanted.count_ones() >= 2 {
            if let Some(shape) = self.grip(wanted, keys[0] % 12) {
                self.shape = shape;
            }
            return;
        }
        let mut frets = [None; 6];
        for k in keys.iter() {
            let place = (0..6)
                .filter(|i| {
                    let fret = *k as i32 - open[*i] as i32;
                    let mut next = frets;
                    next[*i] = Some(fret);
                    frets[*i].is_none() && (0..=FRETS as i32).contains(&fret) && Self::fits(&next)
                })
                .min_by_key(|i| {
                    let fret = *k as i32 - open[*i] as i32;
                    fret + if fret > 0 { (fret - self.hand as i32).abs() } else { 0 }
                });
            if let Some(i) = place {
                frets[i] = Some(*k as i32 - open[i] as i32);
                self.shape[i] = Some(*k);
            }
        }
    }

    fn grip(&self, wanted: u16, root: u8) -> Option<[Option<u8>; 6]> {
        let open = self.settings.open();
        let mut best = (f32::MAX, None);
        for place in 0..=12i32 {
            let mut choice = [[-1i32; 4]; 6];
            for (i, row) in choice.iter_mut().enumerate() {
                let mut n = 0;
                let low = place <= 3;
                let first = if place == 0 { 1 } else { place };
                for f in (if low { 0..1 } else { 0..0 }).chain(first..first + 4) {
                    if n < 4 && open[i] != NONE && wanted & (1 << ((open[i] as i32 + f) % 12)) != 0 {
                        row[n] = f;
                        n += 1;
                    }
                }
            }
            for bass in 0..4 {
                let mut frets = [-1i32; 6];
                self.fill(&choice, bass, bass, root, wanted, place, &mut frets, &mut best);
            }
        }
        best.1
    }

    fn fill(
        &self,
        choice: &[[i32; 4]; 6],
        bass: usize,
        at: usize,
        root: u8,
        wanted: u16,
        place: i32,
        frets: &mut [i32; 6],
        best: &mut (f32, Option<[Option<u8>; 6]>),
    ) {
        let open = self.settings.open();
        if at == 6 {
            let mut heard = 0u16;
            let (mut fingers, mut barre, mut loose, mut sum) = (0, 0, 0, 0);
            for i in bass..6 {
                if frets[i] < 0 {
                    continue;
                }
                heard |= 1 << ((open[i] as i32 + frets[i]) % 12);
                sum += frets[i];
                match frets[i] {
                    0 => loose += 1,
                    f if f == place => barre += 1,
                    _ => fingers += 1,
                }
            }
            fingers += (barre > 0) as i32;
            let muddled = barre > 2 && loose > 0;
            if fingers > 4 || muddled {
                return;
            }
            let missing = (wanted & !heard).count_ones() as f32;
            let pressed = || frets[bass..].iter().copied().filter(|f| *f > 0);
            let span = pressed().max().unwrap_or(0) - pressed().min().unwrap_or(0);
            let sounding = frets[bass..].iter().filter(|f| **f >= 0).count() as f32;
            let cost = 14.0 * missing - 2.6 * sounding - 0.5 * loose as f32
                + 0.45 * fingers as f32
                + 0.10 * sum as f32
                + 1.3 * (span - 1).max(0) as f32
                + 0.22 * (place as f32 - self.hand).abs().min(6.0)
                + 0.25 * place as f32;
            if cost < best.0 {
                *best = (
                    cost,
                    Some(std::array::from_fn(|i| {
                        (i >= bass && frets[i] >= 0).then(|| (open[i] as i32 + frets[i]) as u8)
                    })),
                );
            }
            return;
        }
        let mut any = false;
        for f in choice[at] {
            if f < 0 || (at == bass && (open[at] as i32 + f) % 12 != root as i32) {
                continue;
            }
            any = true;
            frets[at] = f;
            self.fill(choice, bass, at + 1, root, wanted, place, frets, best);
        }
        frets[at] = -1;
        if !any && at > bass {
            self.fill(choice, bass, at + 1, root, wanted, place, frets, best);
        }
    }

    fn strum(&mut self, up: bool, force: f32, mute: f32, strings: std::ops::Range<usize>) {
        let strings = if self.shape[strings.clone()].iter().any(Option::is_some) { strings } else { 0..6 };
        let gap = self.settings.strum * 0.001 * if up { 0.8 } else { 1.0 };
        let count = self.shape[strings.clone()].iter().flatten().count();
        let mut nth = 0;
        for n in 0..6 {
            let i = if up { 5 - n } else { n };
            if !strings.contains(&i) {
                continue;
            }
            let Some(key) = self.shape[i] else {
                self.strands[i].held = false;
                self.strands[i].pending = None;
                continue;
            };
            let along = nth as f32 / (count.max(2) - 1) as f32;
            let wait = gap * nth as f32 * (1.0 - 0.18 * along) + 0.0012 * self.noise.bipolar().abs() as f32;
            let lean = if up { 0.86 + 0.14 * (1.0 - along) } else { 0.9 + 0.1 * (1.0 - along) };
            let force = (force * lean * (1.0 + 0.05 * self.noise.bipolar() as f32)).clamp(0.05, 1.0);
            self.play(i, key, force, wait, Touch::Pick, mute);
            nth += 1;
        }
    }

    fn pick(&mut self, i: usize, force: f32, mute: f32) {
        if let Some(key) = self.shape[i] {
            self.play(i, key, force, 0.0, Touch::Pick, mute);
        }
    }

    fn trigger(&mut self, key: u8, velocity: f32) {
        self.lifted = false;
        match key % 12 {
            0 | 1 => self.strum(false, velocity, 0.0, 0..6),
            2 | 3 => self.strum(true, velocity, 0.0, 0..6),
            4 => self.strum(false, velocity, 1.0, 0..6),
            5 | 6 => self.strum(false, velocity, 0.45, 0..6),
            7 | 8 => self.strum(false, velocity, 0.0, 0..3),
            9 | 10 => self.strum(true, velocity, 0.0, 3..6),
            _ => {
                for s in &mut self.strands {
                    s.held = false;
                    s.scrape += 0.1;
                }
            }
        }
    }

    fn chord(&mut self) {
        self.voice();
        self.lifted = false;
        if self.settings.mode == Mode::Rhythm {
            if !self.running {
                self.running = true;
                self.clock = 0.0;
                self.step = 0;
            }
            return;
        }
        let up = match self.settings.stroke {
            Stroke::Down => false,
            Stroke::Up => true,
            Stroke::Alternate => {
                self.step += 1;
                self.step.is_multiple_of(2)
            }
            Stroke::Keys => return,
        };
        self.strum(up, self.force, 0.0, 0..6);
    }

    fn beat(&mut self, samples: usize) {
        if !self.running {
            return;
        }
        self.clock -= samples as f32 / self.sample_rate;
        if self.clock > 0.0 {
            return;
        }
        if self.lifted {
            self.running = false;
            self.lifted = false;
            for s in &mut self.strands {
                s.held = false;
            }
            return;
        }
        let (_, steps) = PATTERNS[(self.settings.pattern as usize).min(PATTERNS.len() - 1)];
        let steps = steps.as_bytes();
        let at = self.step % steps.len();
        let length = 15.0 / self.settings.tempo.max(20.0);
        let lean = if self.step % 4 < 2 { 1.0 } else { -1.0 };
        self.clock += length * (1.0 + 0.34 * self.settings.swing * lean);
        self.step += 1;
        let f = self.force;
        let low = self.shape.iter().position(|s| s.is_some()).unwrap_or(0);
        match steps[at] {
            b'D' => self.strum(false, f, 0.0, 0..6),
            b'd' => self.strum(false, f * 0.78, 0.0, 0..6),
            b'U' => self.strum(true, f, 0.0, 2..6),
            b'u' => self.strum(true, f * 0.72, 0.0, 1..6),
            b'x' => self.strum(self.step.is_multiple_of(2), f * 0.7, 1.0, 1..6),
            b'm' => self.strum(false, f * 0.9, 0.5, 0..3),
            b'b' => self.pick(low, f, 0.0),
            b'B' => {
                let next = (low + 1..6).find(|i| self.shape[*i].is_some()).unwrap_or(low);
                self.pick(next, f * 0.92, 0.0);
            }
            b'e' => {
                for i in 3..6 {
                    self.pick(i, f * 0.7, 0.0);
                }
            }
            c @ b'1'..=b'6' => self.pick(6 - (c - b'0') as usize, f * 0.75, 0.0),
            _ => {}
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
        self.silence();
        for s in &mut self.strands {
            s.held = false;
            s.pending = None;
        }
    }

    pub fn string(&self, i: usize) -> f32 {
        let s = &self.strands[i];
        let least = if s.held && s.now.chunks > 0 { 0.4 } else { 0.0 };
        let glow = (s.now.energy.sqrt() * 4.0).clamp(least, 0.98);
        s.fret as f32 + glow
    }

    pub fn strings(&self) -> usize {
        self.settings.open().iter().filter(|o| **o != NONE).count()
    }

    pub fn active(&self) -> usize {
        self.strands.iter().filter(|s| s.now.chunks > 0).count()
    }

    fn slide_hand(&mut self, i: usize, key: u8) {
        let open = self.settings.open();
        let s = &self.strands[i];
        let fret = key.saturating_sub(open[i]);
        if fret == 0 {
            return;
        }
        let (from, to) = (s.fret as f32, fret as f32);
        let travel = (to - from).abs();
        self.hand += (to - self.hand) * if (to - self.hand).abs() > 3.0 { 0.8 } else { 0.25 };
        if (i > 2 && self.settings.model != Model::Bass) || s.fret == 0 || travel < 1.0 || s.rest > 1.4 {
            return;
        }
        let at = |n: f32| SCALE_CM as f32 * (1.0 - 2.0f32.powf(-n / 12.0));
        let cm = (at(to) - at(from)).abs();
        let length = (0.035 + 0.006 * cm).min(0.16);
        let winding = [900.0, 1050.0, 1250.0, 1400.0, 1500.0, 1600.0][i]
            * if self.settings.model == Model::Bass { 0.75 } else { 1.0 };
        let quiet = if self.squeaks[0].left <= 0.0 { 0 } else { 1 };
        let level = self.settings.squeak * (0.35 + 0.65 * (cm / 14.0).min(1.0));
        self.squeaks[quiet] = Squeak {
            left: length,
            length,
            pitch: winding * (0.9 + 0.9 * (cm / length / 160.0).min(1.6)),
            level: level * (0.8 + 0.2 * self.noise.bipolar() as f32),
            ..Squeak::default()
        };
    }

    fn squeal(&mut self, out: &mut [f32], amount: f32) {
        let dt = 1.0 / self.sample_rate;
        for q in self.squeaks.iter_mut().filter(|q| q.left > 0.0) {
            for x in out.iter_mut() {
                q.left -= dt;
                if q.left <= 0.0 {
                    break;
                }
                let along = 1.0 - q.left / q.length;
                let speed = (along * std::f32::consts::PI).sin();
                let hiss = self.noise.bipolar() as f32;
                let pitch = q.pitch * (0.45 + 0.55 * speed);
                q.phase = (q.phase + pitch * dt * (1.0 + 0.25 * hiss)).fract();
                let tone = (q.phase * std::f32::consts::TAU).sin();
                let g = Svf::tune(self.sample_rate, pitch * 1.9);
                let rasp = q.band.process(hiss, g, 0.5).1;
                *x += (0.35 * tone * (0.6 + 0.4 * hiss) + 0.7 * rasp) * speed * speed * q.level * amount;
            }
        }
    }

    fn pluck(&mut self, i: usize, p: Pending) {
        let open = self.settings.open();
        let Pending { key, velocity, mute, .. } = p;
        let quiet = self.strands[i].now.chunks == 0 || self.strands[i].now.energy < 1.0e-7;
        let leap = (key as f32 - self.strands[i].sung()).abs() > SLIDE_REACH as f32;
        let touch = if quiet || leap { Touch::Pick } else { p.touch };
        self.slide_hand(i, key);
        let cfg = &self.settings;
        let sr = self.sample_rate as f64;
        let dt = 1.0 / sr;
        let s = &mut self.strands[i];
        let step = key as f32 - s.sung();
        std::mem::swap(&mut s.now, &mut s.old);
        s.fret = key.saturating_sub(open[i]);
        s.rest = 0.0;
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
            Model::Bass => (0.42, 6.0e-4, 5.0e-7, 9.0e-5),
        };
        let bass = cfg.model == Model::Bass;
        let scale = if bass { 86.0 } else { SCALE_CM };
        let wound = if bass {
            [1.5, 1.35, 1.2, 1.0, 0.9, 0.9][i]
        } else if i < 3 { 1.6 } else { 1.0 };
        let b = (stiff * wound * 2.0f64.powf(fret / 6.0)).min(0.01);
        let tired = 0.35 + 3.2 * (cfg.age as f64).powf(1.4);
        let register = log_curve(&[(23.0, 0.65), (40.0, 0.8), (64.0, 1.2), (88.0, 3.2)], midi);
        let mute = (cfg.mute as f64).powi(2) + 1.6 * (mute as f64).powi(2);
        let sounding = scale * 2.0f64.powf(-fret / 12.0);
        let cm = 2.0 + 24.0 * cfg.position as f64;
        let (strength, dull, carry) = match touch {
            Touch::Pick => (1.0, 1.0, 0.0),
            Touch::Hammer => (0.42, 0.42, 0.55),
            Touch::Pull => (0.5, 0.6, 0.4),
            Touch::Slide => (0.10, 0.4, 0.86),
        };
        let place = (cm / sounding).clamp(0.02, 0.5) * (1.0 + 0.03 * self.noise.bipolar());
        let v = velocity as f64;
        let (snap, soft) = match (bass, cfg.hand) {
            (true, Hand::Fingers) => (0.0, 0.42),
            (true, Hand::Pick) => (0.0, 1.0),
            (true, Hand::Slap) => (1.0, 1.1),
            _ => (0.0, 1.0),
        };
        let snap = snap * v.powf(1.5) * if touch == Touch::Pick { 1.0 } else { 0.0 };
        let bright = dull * soft * 650.0 * 26.0f64.powf(cfg.attack as f64) * (0.45 + 0.9 * v);
        let loud = strength * 10.0f64.powf((v - 1.0) * (10.0 + 32.0 * cfg.dynamics as f64) / 20.0);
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
            let mut clank = 0.0;
            if bass {
                let front = (x * PI * (15.5 / sounding).min(0.5)).sin();
                let rear = (x * PI * (7.0 / sounding).min(0.5)).sin();
                let heard = 1.9 * (front * (1.0 - blend) + 1.5 * rear * blend);
                a *= heard;
                let q = f / 2600.0;
                clank = 0.055 * snap * loud * heard * q / (1.0 + q * q) * (x * 2.399).sin();
            }
            let wobble = (0.35 * self.noise.gauss()).exp();
            let finger = if cfg.fretless && fret > 0.0 { 1.3 + 0.0012 * f } else { 0.0 };
            let decay = finger + (loss * register * wobble + (drag * f + heat * f * f) * tired)
                / cfg.sustain as f64
                + mute * (14.0 + 0.045 * f);
            for (share, rate, cents) in [(0.78, 1.25, 0.0), (0.30, 0.42, 0.35)] {
                let w = TAU * f * 2.0f64.powf(cents / 1200.0) * dt;
                let g = (-decay * rate * dt).exp();
                let (c, l) = (k / LANES, k % LANES);
                r.base_r[c].0[l] = (g * w.cos()) as f32;
                r.base_i[c].0[l] = (g * w.sin()) as f32;
                r.turn[c].0[l] = w as f32;
                let struck = a * share + if cents > 0.0 { 0.0 } else { clank };
                let kept = if k / LANES < s.old.chunks { carry as f32 } else { 0.0 };
                r.re[c].0[l] = struck as f32 + kept * s.old.re[c].0[l];
                r.im[c].0[l] = kept * s.old.im[c].0[l];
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
        r.pitch = key as f32;
        r.smooth = cfg.fretless;
        r.energy = 1.0;
        r.stretch = (0.0045 * loud * loud) as f32;
        (r.from, r.along) = if touch == Touch::Slide { (-step, 0.0) } else { (0.0, 1.0) };
        s.scrape += match touch {
            Touch::Pick => velocity * velocity * (0.25 + 0.5 * cfg.attack),
            Touch::Hammer => 0.10 * velocity,
            _ => 0.05 * velocity,
        };
        if carry > 0.0 {
            s.old.chunks = 0;
        }
    }

    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            self.block(l, r);
        }
    }

    fn block(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len();
        let dt = n as f32 / self.sample_rate;
        for d in &mut self.down {
            d.age = d.age.saturating_add(n as i32);
        }
        if self.gather >= 0 {
            self.gather -= n as i32;
            if self.gather < 0 {
                self.chord();
            }
        }
        if self.lifted && !self.running {
            self.lifted = false;
            for s in &mut self.strands {
                s.held = false;
            }
        }
        self.beat(n);
        for i in 0..6 {
            self.strands[i].rest += dt;
            if let Some(p) = &mut self.strands[i].pending {
                p.wait -= n as i32;
                if p.wait <= 0 {
                    let p = *p;
                    self.strands[i].pending = None;
                    self.pluck(i, p);
                }
            }
        }
        let cfg = self.settings;
        let electric = matches!(cfg.model, Model::Electric | Model::Bass);
        self.phase = (self.phase + 5.3 * dt).fract();
        let depth = (cfg.vibrato + self.wheel).min(1.5) * 0.35;
        let semis = self.bend + depth * (self.phase * std::f32::consts::TAU).sin();
        let glide_step = dt / cfg.slide.max(0.01);

        let mut mix = [0.0f32; BLOCK];
        let mut noisy = 0.0;
        let stop = (-38.0 / self.sample_rate).exp();
        let cut = (-900.0 / self.sample_rate).exp();
        for s in &mut self.strands {
            let free = s.held || self.pedal;
            let bend = 2.0f32.powf((semis + s.now.offset()) / 12.0) - 1.0;
            s.now.along = (s.now.along + glide_step).min(1.0);
            s.now.render(bend, if free { 1.0 } else { stop }, &mut mix[..n]);
            s.now.stretch *= (-dt / 0.07).exp();
            s.old.render(2.0f32.powf(semis / 12.0) - 1.0, cut, &mut mix[..n]);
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

        let wound = match cfg.model {
            Model::Steel => 0.055,
            Model::Nylon => 0.035,
            Model::Electric => 0.012,
            Model::Bass if cfg.fretless => 0.004,
            Model::Bass => 0.014,
        };
        self.squeal(&mut mix[..n], wound * cfg.noise.min(1.5));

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
