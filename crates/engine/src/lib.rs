mod body;
pub mod bowed;
pub mod drums;
mod filters;
pub mod guitar;
mod kernels;
mod math;
pub mod organ;
pub mod pad;
mod parts;
pub mod piano;
mod room;
pub mod scat;
pub mod sid;
pub mod synth;
pub mod tonewheel;
pub mod winds;

pub(crate) fn limit(x: f32) -> f32 {
    const KNEE: f32 = 0.8;
    let a = x.abs();
    if a <= KNEE {
        x
    } else {
        let over = (a - KNEE) / (1.0 - KNEE);
        x.signum() * (KNEE + (1.0 - KNEE) * over / (1.0 + over))
    }
}
