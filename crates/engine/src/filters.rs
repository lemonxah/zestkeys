use std::f32::consts::TAU;

#[derive(Clone, Copy, Default)]
pub struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    fn load(&mut self, b: [f32; 3], a: [f32; 3]) {
        self.b = b.map(|x| x / a[0]);
        self.a = [a[1] / a[0], a[2] / a[0]];
    }

    fn angle(sr: f32, f: f32, q: f32) -> (f32, f32) {
        let w = TAU * f.min(sr * 0.45) / sr;
        (w.cos(), w.sin() / (2.0 * q))
    }

    pub fn low_pass(&mut self, sr: f32, f: f32, q: f32) {
        let (c, a) = Self::angle(sr, f, q);
        self.load([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + a, -2.0 * c, 1.0 - a]);
    }

    pub fn high_pass(&mut self, sr: f32, f: f32, q: f32) {
        let (c, a) = Self::angle(sr, f, q);
        self.load([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0], [1.0 + a, -2.0 * c, 1.0 - a]);
    }

    pub fn peak(&mut self, sr: f32, f: f32, q: f32, db: f32) {
        let (c, a) = Self::angle(sr, f, q);
        let g = 10.0f32.powf(db / 40.0);
        self.load(
            [1.0 + a * g, -2.0 * c, 1.0 - a * g],
            [1.0 + a / g, -2.0 * c, 1.0 - a / g],
        );
    }

    pub fn clear(&mut self) {
        self.z = [0.0; 2];
    }

    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        if self.z[0].abs() < 1.0e-18 {
            self.z[0] = 0.0;
        }
        if self.z[1].abs() < 1.0e-18 {
            self.z[1] = 0.0;
        }
        y
    }
}

#[derive(Clone, Copy, Default)]
pub struct Saturator {
    last: f64,
    area: f64,
}

impl Saturator {
    pub fn process(&mut self, x: f32) -> f32 {
        let x = x as f64;
        let area = x.abs() + (1.0 + (-2.0 * x.abs()).exp()).ln() - std::f64::consts::LN_2;
        let d = x - self.last;
        let y = if d.abs() < 1.0e-4 {
            ((x + self.last) * 0.5).tanh()
        } else {
            (area - self.area) / d
        };
        self.last = x;
        self.area = area;
        y as f32
    }
}
