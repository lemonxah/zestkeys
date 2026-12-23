struct Diffuser {
    line: Vec<f32>,
    at: usize,
}

impl Diffuser {
    fn process(&mut self, x: f32) -> f32 {
        let d = self.line[self.at];
        let v = x - 0.6 * d;
        self.line[self.at] = if v.abs() < 1.0e-15 { 0.0 } else { v };
        self.at += 1;
        if self.at == self.line.len() {
            self.at = 0;
        }
        d + 0.6 * v
    }
}

pub struct Room<const N: usize> {
    lines: [Vec<f32>; N],
    at: [usize; N],
    low: [f32; N],
    cut: [f32; N],
    feedback: [f32; N],
    diffusers: [[Diffuser; 3]; 2],
    damping: f32,
    rumble: f32,
    warm: [f32; N],
    deep: [f32; N],
    warm_rate: f32,
    warmth: f32,
    seconds: f32,
    sample_rate: f32,
}

fn next_prime(mut n: usize) -> usize {
    n |= 1;
    while (3..).step_by(2).take_while(|d| d * d <= n).any(|d| n.is_multiple_of(d)) {
        n += 2;
    }
    n
}

impl<const N: usize> Room<N> {
    pub fn new(sample_rate: f32, shortest: f32, longest: f32) -> Self {
        let mut room = Self {
            lines: std::array::from_fn(|i| {
                let t = shortest * (longest / shortest).powf(i as f32 / (N - 1) as f32);
                vec![0.0; next_prime((t * sample_rate) as usize)]
            }),
            at: [0; N],
            low: [0.0; N],
            cut: [0.0; N],
            feedback: [0.0; N],
            diffusers: std::array::from_fn(|side| {
                std::array::from_fn(|i| {
                    let t = [0.0043, 0.0071, 0.0127][i] * (1.0 + 0.09 * side as f32);
                    Diffuser {
                        line: vec![0.0; next_prime((t * sample_rate) as usize)],
                        at: 0,
                    }
                })
            }),
            damping: 1.0,
            rumble: 1.0 - (-std::f32::consts::TAU * 30.0 / sample_rate).exp(),
            warm: [0.0; N],
            deep: [0.0; N],
            warm_rate: 1.0 - (-std::f32::consts::TAU * 260.0 / sample_rate).exp(),
            warmth: 1.0,
            seconds: 1.0,
            sample_rate,
        };
        room.set_decay(1.0);
        room.set_tone(4500.0);
        room
    }

    pub fn set_decay(&mut self, seconds: f32) {
        for i in 0..N {
            let t = self.lines[i].len() as f32 / self.sample_rate;
            self.feedback[i] = 10.0f32.powf(-3.0 * t / seconds);
            self.deep[i] = 10.0f32.powf(-3.0 * t / (seconds * self.warmth)) - self.feedback[i];
        }
        self.seconds = seconds;
    }

    pub fn set_warmth(&mut self, ratio: f32, floor: f32) {
        self.warmth = ratio;
        self.rumble = 1.0 - (-std::f32::consts::TAU * floor / self.sample_rate).exp();
        self.set_decay(self.seconds);
    }

    pub fn set_tone(&mut self, cutoff: f32) {
        self.damping = 1.0 - (-std::f32::consts::TAU * cutoff / self.sample_rate).exp();
    }

    pub fn reset(&mut self) {
        for l in &mut self.lines {
            l.fill(0.0);
        }
        for d in self.diffusers.iter_mut().flatten() {
            d.line.fill(0.0);
        }
        self.low = [0.0; N];
        self.cut = [0.0; N];
        self.warm = [0.0; N];
    }

    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let mut input = [l, r];
        for (x, chain) in input.iter_mut().zip(&mut self.diffusers) {
            for d in chain {
                *x = d.process(*x);
            }
        }
        let mut x = [0.0; N];
        let mut out = [0.0; 2];
        for i in 0..N {
            let tap = self.lines[i][self.at[i]];
            self.low[i] += self.damping * (tap - self.low[i]);
            self.cut[i] += self.rumble * (self.low[i] - self.cut[i]);
            let y = self.low[i] - self.cut[i];
            self.warm[i] += self.warm_rate * (y - self.warm[i]);
            x[i] = y * self.feedback[i] + self.warm[i] * self.deep[i];
            out[i % 2] += if i % 4 < 2 { x[i] } else { -x[i] };
        }
        let mut span = 1;
        while span < N {
            let mut i = 0;
            while i < N {
                for j in i..i + span {
                    let (a, b) = (x[j], x[j + span]);
                    x[j] = (a + b) * std::f32::consts::FRAC_1_SQRT_2;
                    x[j + span] = (a - b) * std::f32::consts::FRAC_1_SQRT_2;
                }
                i += span * 2;
            }
            span *= 2;
        }
        for i in 0..N {
            let v = x[i] + input[i % 2] * 0.35;
            self.lines[i][self.at[i]] = if v.abs() < 1.0e-15 { 0.0 } else { v };
            self.at[i] += 1;
            if self.at[i] == self.lines[i].len() {
                self.at[i] = 0;
            }
        }
        (out[0], out[1])
    }
}
