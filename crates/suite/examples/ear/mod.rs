pub const RATE: f32 = 48_000.0;
pub const SPAN: usize = 16_384;
const FINE: usize = 4;

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        let turns: Vec<(f32, f32)> = (0..half)
            .map(|k| {
                let a = -std::f64::consts::TAU * k as f64 / len as f64;
                (a.cos() as f32, a.sin() as f32)
            })
            .collect();
        for start in (0..n).step_by(len) {
            for (k, (c, s)) in turns.iter().enumerate() {
                let (a, b) = (start + k, start + k + half);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                re[a] += x;
                im[a] += y;
            }
        }
        len *= 2;
    }
}

fn likeness(x: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let size = SPAN * 2 * FINE;
    let (mut re, mut im) = (vec![0.0f32; SPAN * 2], vec![0.0f32; SPAN * 2]);
    let mean = x.iter().sum::<f32>() / x.len() as f32;
    for (i, v) in x.iter().enumerate() {
        re[i] = (v - mean) * (std::f32::consts::PI * (i as f32 + 0.5) / SPAN as f32).sin().powi(2);
    }
    fft(&mut re, &mut im);
    let (mut pr, mut pi) = (vec![0.0f32; size], vec![0.0f32; size]);
    for k in (18.0 * SPAN as f32 * 2.0 / RATE) as usize..SPAN {
        let p = re[k] * re[k] + im[k] * im[k];
        pr[k] = p;
        pr[size - k] = p;
    }
    let power = pr[..SPAN].to_vec();
    fft(&mut pr, &mut pi);
    let zero = pr[0].max(1.0e-20);
    let most = (RATE / 12.0) as usize * FINE;
    let r = (0..most)
        .map(|k| {
            let t = k as f32 / (SPAN * FINE) as f32;
            let tau = std::f32::consts::TAU * t;
            let fade = (1.0 - t) * (2.0 / 3.0 + tau.cos() / 3.0) + tau.sin() / std::f32::consts::TAU;
            pr[k] / zero / fade.max(0.05)
        })
        .collect();
    (r, power)
}

pub fn pitch(x: &[f32]) -> (f32, f32) {
    let (r, power) = likeness(x);
    let first = (1..r.len()).find(|k| r[*k] < 0.0).unwrap_or(1);
    let peaks: Vec<usize> = (first.max(8 * FINE)..r.len() - 1).filter(|k| r[*k] > r[k - 1] && r[*k] >= r[k + 1]).collect();
    let top = peaks.iter().map(|k| r[*k]).fold(0.0, f32::max);
    let Some(k) = peaks.into_iter().find(|k| r[*k] > 0.92 * top) else { return (0.0, 0.0) };
    let k = settle(&r, &power, k);
    let (a, b, c) = (r[k - 1], r[k], r[k + 1]);
    let bend = a - 2.0 * b + c;
    let shift = if bend.abs() > 1.0e-9 { 0.5 * (a - c) / bend } else { 0.0 };
    (RATE * FINE as f32 / (k as f32 + shift), b)
}

fn settle(r: &[f32], power: &[f32], k: usize) -> usize {
    for (part, least) in [(2usize, 0.07f32), (3, 0.15)] {
        let base = (RATE * FINE as f32) / (k * part) as f32;
        if base < 25.0 || k * part * 34 / 33 + 1 >= r.len() {
            continue;
        }
        let strength = |h: usize| {
            let at = base * h as f32 * (SPAN * 2) as f32 / RATE;
            let wide = (at * 0.015).clamp(2.0, at / h as f32 * 0.25);
            let band = (at - wide) as usize..=((at + wide) as usize + 1).min(power.len() - 1);
            power[band].iter().cloned().fold(0.0, f32::max).sqrt()
        };
        let count = ((RATE * 0.45 / base) as usize).min(12);
        let own: Vec<f32> = (1..=count).map(strength).collect();
        let top = own.iter().cloned().fold(0.0, f32::max);
        let extra = own.iter().enumerate().filter(|(i, v)| (i + 1) % part != 0 && **v > top * least).count();
        if extra >= 2 {
            let near = k * part * 32 / 33..=k * part * 34 / 33;
            return near.max_by(|a, b| r[*a].total_cmp(&r[*b])).unwrap();
        }
    }
    k
}
