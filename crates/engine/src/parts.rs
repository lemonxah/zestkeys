use std::f32::consts::{PI, TAU};

pub const TRACE: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Wave {
    #[default]
    Saw,
    Pulse,
    Triangle,
    Sine,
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

#[derive(Clone, Copy, Default)]
pub struct Osc {
    pub phase: f32,
    pub smooth: f32,
}

impl Osc {
    pub fn advance(&mut self, step: f32) -> bool {
        self.phase += step;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
            return true;
        }
        false
    }

    pub fn saw(&self, step: f32) -> f32 {
        2.0 * self.phase - 1.0 - blep(self.phase, step)
    }

    pub fn read(&mut self, wave: Wave, step: f32, width: f32) -> f32 {
        let pulse = |width: f32| {
            let half = (self.phase + 1.0 - width).fract();
            let edge = blep(self.phase, step) - blep(half, step);
            (if self.phase < width { 1.0 } else { -1.0 }) + edge - (2.0 * width - 1.0)
        };
        match wave {
            Wave::Saw => self.saw(step),
            Wave::Pulse => pulse(width),
            Wave::Triangle => {
                let square = pulse(0.5);
                self.smooth += 4.0 * step * square - self.smooth * step * 0.05;
                self.smooth
            }
            Wave::Sine => (self.phase * TAU).sin(),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Attack,
    Decay,
    Release,
}

#[derive(Clone, Copy, Default)]
pub struct Adsr {
    pub phase: Phase,
    pub level: f32,
}

impl Adsr {
    pub fn gate(&mut self, on: bool) {
        if on {
            self.phase = Phase::Attack;
        } else if self.phase != Phase::Idle {
            self.phase = Phase::Release;
        }
    }

    pub fn step(&mut self, dt: f32, shape: [f32; 4]) -> f32 {
        let [a, d, s, r] = shape;
        match self.phase {
            Phase::Idle => self.level = 0.0,
            Phase::Attack => {
                self.level += (1.25 - self.level) * (1.0 - (-dt * 1.61 / a.max(0.0008)).exp());
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.phase = Phase::Decay;
                }
            }
            Phase::Decay => self.level += (s - self.level) * (1.0 - (-dt * 4.0 / d.max(0.002)).exp()),
            Phase::Release => {
                self.level *= (-dt * 5.0 / r.max(0.004)).exp();
                if self.level < 3.0e-5 {
                    self.level = 0.0;
                    self.phase = Phase::Idle;
                }
            }
        }
        self.level
    }
}

#[derive(Clone, Copy, Default)]
pub struct Svf {
    a: f32,
    b: f32,
}

impl Svf {
    pub fn tune(sr: f32, hz: f32) -> f32 {
        (PI * (hz / sr).clamp(0.0001, 0.46)).tan()
    }

    pub fn process(&mut self, x: f32, g: f32, damp: f32) -> (f32, f32) {
        let high = (x - (damp + g) * self.a - self.b) / (1.0 + g * (g + damp));
        let band = g * high + self.a;
        self.a = g * high + band;
        let low = g * band + self.b;
        self.b = g * band + low;
        (low, band)
    }
}

pub struct Ensemble {
    line: Vec<[f32; 2]>,
    at: usize,
    phase: f32,
    sample_rate: f32,
}

impl Ensemble {
    pub fn new(sample_rate: f32) -> Self {
        Self { line: vec![[0.0; 2]; 8192], at: 0, phase: 0.0, sample_rate }
    }

    pub fn reset(&mut self) {
        self.line.fill([0.0; 2]);
    }

    pub fn process(&mut self, l: f32, r: f32, rate: f32) -> (f32, f32) {
        self.at = (self.at + 1) & 8191;
        self.line[self.at] = [l, r];
        self.phase = (self.phase + rate / self.sample_rate).fract();
        let ms = self.sample_rate * 0.001;
        let mut out = [0.0; 2];
        for i in 0..3 {
            let t = (self.phase + i as f32 / 3.0) * TAU;
            let sway = t.sin() + 0.18 * (t * 9.0).sin();
            for (side, o) in out.iter_mut().enumerate() {
                let turn = if side == 0 { sway } else { -sway };
                let d = (11.0 + 2.6 * i as f32 + 3.2 * turn) * ms;
                let k = d as usize;
                let f = d - k as f32;
                let a = self.line[(self.at + 8192 - k) & 8191][side];
                let b = self.line[(self.at + 8191 - k) & 8191][side];
                *o += (a + (b - a) * f) * 0.5;
            }
        }
        (out[0], out[1])
    }
}

pub struct Scope {
    pub data: [[f32; TRACE]; 1],
    at: usize,
    skip: usize,
    wait: usize,
    last: f32,
}

impl Scope {
    pub fn new() -> Self {
        Self { data: [[0.0; TRACE]; 1], at: 0, skip: 0, wait: 0, last: 0.0 }
    }

    pub fn push(&mut self, x: f32) {
        self.skip += 1;
        if self.skip < 4 {
            return;
        }
        self.skip = 0;
        if self.at >= TRACE {
            self.wait += 1;
            if (self.last <= 0.0 && x > 0.0) || self.wait > 700 {
                self.at = 0;
                self.wait = 0;
            }
        }
        self.last = x;
        if self.at < TRACE {
            self.data[0][self.at] = x;
            self.at += 1;
        }
    }
}
