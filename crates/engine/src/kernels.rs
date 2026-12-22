pub const LANES: usize = 8;
pub const BLOCK: usize = 32;
const FLUSH: f32 = 1.0e-20;

#[derive(Clone, Copy, Default)]
#[repr(C, align(32))]
pub struct V(pub [f32; LANES]);

impl V {
    #[inline(always)]
    pub fn splat(x: f32) -> Self {
        V([x; LANES])
    }

    #[inline(always)]
    pub fn sum(self) -> f32 {
        self.0.iter().sum()
    }
}

macro_rules! lane_op {
    ($tr:ident, $f:ident, $op:tt) => {
        impl std::ops::$tr for V {
            type Output = V;
            #[inline(always)]
            fn $f(self, o: V) -> V {
                let mut r = self;
                for i in 0..LANES {
                    r.0[i] = self.0[i] $op o.0[i];
                }
                r
            }
        }
    };
}

lane_op!(Add, add, +);
lane_op!(Sub, sub, -);
lane_op!(Mul, mul, *);

#[inline(always)]
fn flushed(re: V, im: V) -> (V, V, f32) {
    let e = re * re + im * im;
    let mut r = re;
    let mut i = im;
    for l in 0..LANES {
        let keep = e.0[l] > FLUSH;
        r.0[l] = if keep { re.0[l] } else { 0.0 };
        i.0[l] = if keep { im.0[l] } else { 0.0 };
    }
    (r, i, e.sum())
}

macro_rules! dispatch {
    ($name:ident, $imp:ident, ($($a:ident : $t:ty),*) $(-> $ret:ty)?) => {
        pub fn $name($($a: $t),*) $(-> $ret)? {
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2,fma")]
                unsafe fn wide($($a: $t),*) $(-> $ret)? {
                    $imp($($a),*)
                }
                if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                    return unsafe { wide($($a),*) };
                }
            }
            $imp($($a),*)
        }
    };
}

#[inline(always)]
fn ring_imp(re: &mut [V], im: &mut [V], cr: &[V], ci: &[V], out: &mut [f32]) -> f32 {
    let n = out.len().min(BLOCK);
    let m = re.len();
    let (im, cr, ci) = (&mut im[..m], &cr[..m], &ci[..m]);
    let mut acc = [V::default(); BLOCK];
    let mut energy = 0.0;
    for c in 0..m {
        let (mut r, mut i) = (re[c], im[c]);
        let (a, b) = (cr[c], ci[c]);
        for slot in acc[..n].iter_mut() {
            let nr = r * a - i * b;
            i = r * b + i * a;
            r = nr;
            *slot = *slot + i;
        }
        let (r, i, e) = flushed(r, i);
        re[c] = r;
        im[c] = i;
        energy += e;
    }
    for (o, a) in out.iter_mut().zip(&acc) {
        *o += a.sum();
    }
    energy
}

dispatch!(ring, ring_imp, (re: &mut [V], im: &mut [V], cr: &[V], ci: &[V], out: &mut [f32]) -> f32);

#[inline(always)]
fn drive_imp(
    re: &mut [V],
    im: &mut [V],
    cr: &[V],
    ci: &[V],
    gain: &[V],
    input: &[f32],
    out: &mut [f32],
) -> f32 {
    let n = out.len().min(BLOCK).min(input.len());
    let m = re.len();
    let (im, cr, ci, gain) = (&mut im[..m], &cr[..m], &ci[..m], &gain[..m]);
    let mut acc = [V::default(); BLOCK];
    let mut energy = 0.0;
    for c in 0..m {
        let (mut r, mut i) = (re[c], im[c]);
        let (a, b, g) = (cr[c], ci[c], gain[c]);
        for s in 0..n {
            let nr = r * a - i * b + g * V::splat(input[s]);
            i = r * b + i * a;
            r = nr;
            acc[s] = acc[s] + r;
        }
        let (r, i, e) = flushed(r, i);
        re[c] = r;
        im[c] = i;
        energy += e;
    }
    for (o, a) in out.iter_mut().zip(&acc) {
        *o += a.sum();
    }
    energy
}

dispatch!(drive, drive_imp, (re: &mut [V], im: &mut [V], cr: &[V], ci: &[V], gain: &[V], input: &[f32], out: &mut [f32]) -> f32);

#[inline(always)]
fn kick_imp(
    re: &mut [V],
    im: &mut [V],
    fr: &[V],
    fi: &[V],
    br: &[V],
    bi: &[V],
    phi: &[V],
    impulse: f32,
) -> f32 {
    let m = re.len();
    let (im, fr, fi) = (&mut im[..m], &fr[..m], &fi[..m]);
    let (br, bi, phi) = (&br[..m], &bi[..m], &phi[..m]);
    let j = V::splat(impulse);
    let mut y = V::default();
    for c in 0..m {
        let r = re[c] + br[c] * j;
        let i = im[c] + bi[c] * j;
        re[c] = r * fr[c] - i * fi[c];
        im[c] = r * fi[c] + i * fr[c];
        y = y + im[c] * phi[c];
    }
    y.sum()
}

dispatch!(kick, kick_imp, (re: &mut [V], im: &mut [V], fr: &[V], fi: &[V], br: &[V], bi: &[V], phi: &[V], impulse: f32) -> f32);

#[inline(always)]
fn dot_imp(a: &[V], b: &[V]) -> f32 {
    let mut s = V::default();
    for (x, y) in a.iter().zip(b) {
        s = s + *x * *y;
    }
    s.sum()
}

dispatch!(dot, dot_imp, (a: &[V], b: &[V]) -> f32);

#[inline(always)]
fn total_imp(a: &[V]) -> f32 {
    let mut s = V::default();
    for x in a {
        s = s + *x;
    }
    s.sum()
}

dispatch!(total, total_imp, (a: &[V]) -> f32);

#[inline(always)]
fn damp_imp(cr: &mut [V], ci: &mut [V], br: &[V], bi: &[V], rate: &[V], amount: f32) {
    let m = cr.len();
    let (ci, br, bi, rate) = (&mut ci[..m], &br[..m], &bi[..m], &rate[..m]);
    for c in 0..m {
        let x = rate[c] * V::splat(amount);
        let g = V::splat(1.0) - x + x * x * V::splat(0.5);
        cr[c] = br[c] * g;
        ci[c] = bi[c] * g;
    }
}

dispatch!(damp, damp_imp, (cr: &mut [V], ci: &mut [V], br: &[V], bi: &[V], rate: &[V], amount: f32));

pub const BUSES: usize = 4;

#[inline(always)]
fn board_imp(
    re: &mut [V],
    im: &mut [V],
    cr: &[V],
    ci: &[V],
    gin: &[[V; BUSES]],
    gout: &[[V; 4]],
    input: &[[f32; BLOCK]; BUSES],
    left: &mut [f32],
    right: &mut [f32],
) {
    let n = left.len().min(BLOCK);
    let m = re.len();
    let (im, cr, ci) = (&mut im[..m], &cr[..m], &ci[..m]);
    let (gin, gout) = (&gin[..m], &gout[..m]);
    let mut al = [V::default(); BLOCK];
    let mut ar = [V::default(); BLOCK];
    for c in 0..m {
        let (mut r, mut i) = (re[c], im[c]);
        let (a, b, g, o) = (cr[c], ci[c], gin[c], gout[c]);
        for s in 0..n {
            let x = g[0] * V::splat(input[0][s])
                + g[1] * V::splat(input[1][s])
                + g[2] * V::splat(input[2][s])
                + g[3] * V::splat(input[3][s]);
            let nr = r * a - i * b + x;
            i = r * b + i * a;
            r = nr;
            al[s] = al[s] + r * o[0] - i * o[1];
            ar[s] = ar[s] + r * o[2] - i * o[3];
        }
        let (r, i, _) = flushed(r, i);
        re[c] = r;
        im[c] = i;
    }
    for s in 0..n {
        left[s] += al[s].sum();
        right[s] += ar[s].sum();
    }
}

dispatch!(board, board_imp, (re: &mut [V], im: &mut [V], cr: &[V], ci: &[V], gin: &[[V; BUSES]], gout: &[[V; 4]], input: &[[f32; BLOCK]; BUSES], left: &mut [f32], right: &mut [f32]));

#[inline(always)]
fn tones_imp(
    re: &mut [V],
    im: &mut [V],
    cr: &[V],
    ci: &[V],
    from: &[V],
    to: &[V],
    out: &mut [f32],
) {
    let n = out.len().min(BLOCK);
    let m = re.len();
    let (im, cr, ci) = (&mut im[..m], &cr[..m], &ci[..m]);
    let (from, to) = (&from[..m], &to[..m]);
    let step = V::splat(1.0 / n.max(1) as f32);
    let mut acc = [V::default(); BLOCK];
    for c in 0..m {
        let (mut r, mut i) = (re[c], im[c]);
        let (a, b) = (cr[c], ci[c]);
        let mut g = from[c];
        let d = (to[c] - g) * step;
        for slot in acc[..n].iter_mut() {
            let nr = r * a - i * b;
            i = r * b + i * a;
            r = nr;
            g = g + d;
            *slot = *slot + i * g;
        }
        let fix = V::splat(1.5) - (r * r + i * i) * V::splat(0.5);
        re[c] = r * fix;
        im[c] = i * fix;
    }
    for (o, a) in out.iter_mut().zip(&acc) {
        *o += a.sum();
    }
}

dispatch!(tones, tones_imp, (re: &mut [V], im: &mut [V], cr: &[V], ci: &[V], from: &[V], to: &[V], out: &mut [f32]));

#[inline(always)]
fn bend_imp(cr: &mut [V], ci: &mut [V], br: &[V], bi: &[V], turn: &[V], amount: f32, gain: f32) {
    let m = cr.len();
    let (ci, br, bi, turn) = (&mut ci[..m], &br[..m], &bi[..m], &turn[..m]);
    let g = V::splat(gain);
    for c in 0..m {
        let mut x = turn[c] * V::splat(amount);
        for l in 0..LANES {
            x.0[l] = x.0[l].clamp(-1.3, 1.3);
        }
        let q = x * x;
        let cos = V::splat(1.0) - q * V::splat(0.5) + q * q * (V::splat(1.0 / 24.0) - q * V::splat(1.0 / 720.0));
        let sin = x * (V::splat(1.0) - q * V::splat(1.0 / 6.0) + q * q * (V::splat(1.0 / 120.0) - q * V::splat(1.0 / 5040.0)));
        cr[c] = (br[c] * cos - bi[c] * sin) * g;
        ci[c] = (br[c] * sin + bi[c] * cos) * g;
    }
}

dispatch!(bend, bend_imp, (cr: &mut [V], ci: &mut [V], br: &[V], bi: &[V], turn: &[V], amount: f32, gain: f32));

pub const HALO: usize = 4;

pub struct Halo {
    pub re: [V; HALO],
    pub im: [V; HALO],
    pub rot_r: [V; HALO],
    pub rot_i: [V; HALO],
    pub reach: [V; HALO],
    pub back: [V; HALO],
    pub shared: [V; HALO],
    pub local: [V; HALO],
    pub own: [f32; BLOCK],
    pub from: usize,
    pub to: usize,
    pub bus: usize,
    pub lean: f32,
    pub energy: f32,
}

impl Halo {
    pub fn new() -> Self {
        let z = [V::default(); HALO];
        Self {
            re: z,
            im: z,
            rot_r: z,
            rot_i: z,
            reach: z,
            back: z,
            shared: z,
            local: z,
            own: [0.0; BLOCK],
            from: 0,
            to: 0,
            bus: 0,
            lean: 0.0,
            energy: 0.0,
        }
    }
}

#[inline(always)]
fn couple_imp(
    halos: &mut [Halo],
    bridge: &[f32],
    strings: f32,
    duplex: f32,
    out: &mut [[f32; BLOCK]; BUSES],
) {
    let amount = [strings, strings, strings, duplex];
    let mut load = 0.0;
    let mut give = [0.0f32; BUSES];
    for h in halos.iter() {
        for c in h.from..h.to {
            load += (h.reach[c] * h.back[c]).sum();
            let g = h.back[c].sum() * amount[c];
            give[h.bus] += g * (1.0 - h.lean);
            give[h.bus + 1] += g * h.lean;
        }
    }
    let ease = 1.0 / (1.0 + load);
    let mut pull = 0.0f32;
    for (s, x) in bridge.iter().enumerate() {
        let mut motion = V::default();
        let mut acc = [V::default(); BUSES];
        let shared = V::splat(*x);
        let last = V::splat(pull);
        for h in halos.iter_mut() {
            let own = V::splat(h.own[s]);
            let mut sum = V::default();
            for c in h.from..h.to {
                let r = h.re[c] - h.back[c] * last;
                let i = h.im[c];
                let push = h.shared[c] * shared + h.local[c] * own;
                let nr = r * h.rot_r[c] - i * h.rot_i[c] - push;
                h.im[c] = r * h.rot_i[c] + i * h.rot_r[c];
                h.re[c] = nr;
                motion = motion + nr * h.reach[c];
                sum = sum + nr * V::splat(amount[c]);
            }
            acc[h.bus] = acc[h.bus] + sum * V::splat(1.0 - h.lean);
            acc[h.bus + 1] = acc[h.bus + 1] + sum * V::splat(h.lean);
        }
        pull = motion.sum() * ease;
        for j in 0..BUSES {
            out[j][s] += acc[j].sum() - pull * give[j];
        }
    }
    let last = V::splat(pull);
    for h in halos.iter_mut() {
        h.energy = 0.0;
        for c in h.from..h.to {
            let (r, i, e) = flushed(h.re[c] - h.back[c] * last, h.im[c]);
            h.re[c] = r;
            h.im[c] = i;
            h.energy += e;
        }
    }
}

dispatch!(couple, couple_imp, (halos: &mut [Halo], bridge: &[f32], strings: f32, duplex: f32, out: &mut [[f32; BLOCK]; BUSES]));
