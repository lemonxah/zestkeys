#[path = "../examples/ear/mod.rs"]
mod ear;

use ear::{RATE, SPAN, pitch};
use nice_plug::prelude::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use zestkeys_shell::Instrument;

fn ready<I: Instrument>(preset: &zestkeys_shell::Preset) -> (I, I::Settings) {
    let params = I::Settings::default();
    for (id, ptr, _) in params.param_map() {
        if let Some((_, v)) = preset.values.iter().find(|(name, _)| *name == id) {
            unsafe { ptr._internal_set_normalized_value(ptr.preview_normalized(*v)) };
        }
    }
    let mut engine = I::create(RATE, &params);
    engine.update(&params);
    (engine, params)
}

fn sound<I: Instrument>(engine: &mut I, key: u8, velocity: f32, touch: f32, seconds: f32) -> Vec<f32> {
    engine.reset();
    engine.note_on(0, key, velocity);
    engine.pressure(0, None, touch);
    let total = ((seconds * RATE) as usize + SPAN).next_multiple_of(64);
    let (mut l, mut r) = (vec![0.0f32; total], vec![0.0f32; total]);
    for (l, r) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
        engine.render(l, r);
    }
    engine.pressure(0, None, 0.0);
    engine.note_off(0, key);
    l.iter().zip(&r).map(|(a, b)| a + b).collect()
}

fn offset(x: &[f32], start: f32, key: u8) -> Option<f32> {
    let at = (start * RATE) as usize;
    let x = &x[at..at + SPAN];
    let loud = 10.0 * (x.iter().map(|v| v * v).sum::<f32>() / SPAN as f32 + 1.0e-12).log10();
    let (f, sure) = pitch(x);
    (loud > -60.0 && sure > 0.6).then(|| 12.0 * (f / 440.0).log2() + 69.0 - key as f32)
}

fn check<I: Instrument>(presets: &[&str], plays: &[(f32, f32)], range: Option<(u8, u8)>, octaves: &[f32], few: usize) {
    let next = AtomicUsize::new(0);
    let faults = Mutex::new(Vec::new());
    let heard = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..12 {
            scope.spawn(|| {
                loop {
                    let Some(name) = presets.get(next.fetch_add(1, Relaxed)) else { return };
                    let preset = I::PRESETS.iter().find(|p| p.name == *name).unwrap();
                    let (mut engine, _params) = ready::<I>(preset);
                    let (low, high) = range.or(engine.range()).unwrap_or(I::layout().range);
                    for key in low..=high {
                        for (velocity, touch) in plays {
                            let x = sound(&mut engine, key, *velocity, *touch, 0.55);
                            let Some(off) = offset(&x, 0.55, key) else { continue };
                            heard.fetch_add(1, Relaxed);
                            if octaves.iter().all(|o| (off - o).abs() > 0.4) {
                                faults.lock().unwrap().push(format!("{name} key {key} at {velocity}/{touch}: {off:+.2}"));
                            }
                        }
                    }
                }
            });
        }
    });
    let faults = faults.into_inner().unwrap();
    assert!(heard.into_inner() > presets.len() * plays.len() * 20, "too few notes were heard");
    assert!(faults.len() <= few, "{} wrong notes: {faults:#?}", faults.len());
}

const SOFT_AND_HARD: &[(f32, f32)] = &[(0.3, 0.0), (0.7, 0.0), (1.0, 0.0)];

#[test]
fn bowed_strings_hold_their_notes() {
    let presets = ["Solo Violin", "Expressive Violin", "Violin Section", "Solo Viola", "Solo Cello", "Legato Cello", "Double Bass"];
    check::<zestkeys_strings::Strings>(&presets, SOFT_AND_HARD, None, &[0.0], 0);
}

#[test]
fn bowed_strings_hold_their_notes_on_every_key() {
    let presets = ["Solo Violin", "Expressive Violin", "Tight Spiccato", "Solo Viola", "Solo Cello", "Legato Cello"];
    let plays = &[(0.3, 0.0), (0.7, 0.0), (1.0, 0.0), (1.0, 1.0)];
    check::<zestkeys_strings::Strings>(&presets, plays, Some((28, 103)), &[0.0], 0);
}

#[test]
fn pressing_harder_does_not_move_bowed_notes() {
    let presets = ["Solo Violin", "Expressive Violin", "Solo Viola", "Solo Cello", "Double Bass"];
    check::<zestkeys_strings::Strings>(&presets, &[(0.6, 0.5), (0.6, 1.0), (1.0, 1.0)], None, &[0.0], 0);
}

#[test]
fn high_plucked_violins_keep_ringing() {
    let preset = zestkeys_strings::Strings::PRESETS.iter().find(|p| p.name == "Pizzicato Violins").unwrap();
    let (mut engine, params) = ready::<zestkeys_strings::Strings>(preset);
    let (_, players, _) = params.param_map().into_iter().find(|(id, ..)| id == "players").unwrap();
    unsafe { players._internal_set_normalized_value(0.0) };
    engine.update(&params);
    for key in 55..=103 {
        let x = sound(&mut engine, key, 0.8, 0.0, 0.1);
        let x = &x[960..15_360];
        let note = 440.0 * 2.0f32.powf((key as f32 - 69.0) / 12.0);
        let at = |cents: f32| tone(x, note * 2.0f32.powf(cents / 1200.0));
        let best = (-20..=20).map(|c| c as f32 * 5.0).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap();
        assert!(best.abs() <= 35.0, "key {key} is {best} cents off");
        assert!(at(best) > at(-1200.0), "key {key} is weaker than the octave below");
    }
}

#[test]
fn guitars_hold_their_notes() {
    let presets = ["Steel Acoustic", "Fingerpicked Steel", "Nylon Classical", "Clean Electric", "Jazz Box", "Blues Crunch", "Lead"];
    check::<zestkeys_guitar::Guitar>(&presets, SOFT_AND_HARD, None, &[0.0], 1);
}

#[test]
fn basses_hold_their_notes() {
    let presets: Vec<_> = zestkeys_bass::Bass::PRESETS.iter().map(|p| p.name).take(5).collect();
    check::<zestkeys_bass::Bass>(&presets, SOFT_AND_HARD, None, &[0.0], 0);
}

#[test]
fn winds_hold_their_notes() {
    let presets: Vec<_> = zestkeys_winds::Winds::PRESETS.iter().map(|p| p.name).collect();
    check::<zestkeys_winds::Winds>(&presets, &[(0.4, 0.0), (1.0, 0.0), (1.0, 1.0)], None, &[0.0], 2);
}

#[test]
fn held_low_winds_stay_in_tune() {
    for name in ["Oboe", "Soprano Sax", "Tenor Sax", "Bassoon", "Clarinet"] {
        let preset = zestkeys_winds::Winds::PRESETS.iter().find(|p| p.name == name).unwrap();
        let (mut engine, _params) = ready::<zestkeys_winds::Winds>(preset);
        for key in (29..=45).step_by(2) {
            let x = sound(&mut engine, key, 0.7, 0.0, 3.0);
            let off = offset(&x, 3.0, key).unwrap_or(0.0);
            assert!((off - 12.0 * (off / 12.0).round()).abs() < 0.4, "{name} key {key}: {off}");
        }
    }
}

#[test]
fn lowest_winds_never_jump_an_octave() {
    for name in ["Oboe", "Soprano Sax", "Alto Sax", "Baritone Sax"] {
        let preset = zestkeys_winds::Winds::PRESETS.iter().find(|p| p.name == name).unwrap();
        let (mut engine, _params) = ready::<zestkeys_winds::Winds>(preset);
        for key in 22..=34 {
            for step in 0..12 {
                let velocity = 0.2 + step as f32 * 0.07;
                let x = sound(&mut engine, key, velocity, 0.0, 1.0);
                let off = offset(&x, 1.0, key).unwrap_or(99.0);
                assert!(off.abs() < 0.4, "{name} key {key} at {velocity}: {off}");
            }
        }
    }
}

#[test]
fn full_force_keeps_the_octave() {
    fn odd<I: Instrument>(name: &str, keys: &[u8]) {
        let preset = I::PRESETS.iter().find(|p| p.name == name).unwrap();
        let (mut engine, _params) = ready::<I>(preset);
        for &key in keys {
            let x = sound(&mut engine, key, 1.0, 0.0, 2.0);
            let x = &x[x.len() / 2..];
            let freq = 440.0 * 2.0f64.powf((key as f64 - 69.0) / 12.0);
            let level = |h: usize| {
                let (mut a, mut b) = (0.0f64, 0.0f64);
                for (i, &v) in x.iter().enumerate() {
                    let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / x.len() as f64).cos();
                    let t = std::f64::consts::TAU * freq * h as f64 * i as f64 / 48_000.0;
                    a += v as f64 * hann * t.cos();
                    b += v as f64 * hann * t.sin();
                }
                a.hypot(b)
            };
            let all: Vec<f64> = (1..=12).map(level).collect();
            let top = all.iter().cloned().fold(0.0, f64::max);
            let best = all.iter().step_by(2).cloned().fold(0.0, f64::max);
            assert!(best > top * 0.1, "{name} key {key}: {}", best / top);
        }
    }
    odd::<zestkeys_strings::Strings>("Solo Violin", &[21, 22, 28]);
    odd::<zestkeys_strings::Strings>("Solo Viola", &[21, 22, 28]);
    odd::<zestkeys_strings::Strings>("Expressive Violin", &[22, 24, 28]);
    odd::<zestkeys_winds::Winds>("Growling Tenor", &[37, 39, 41, 43]);
}

#[test]
fn high_basses_stay_in_tune() {
    let presets = ["Finger Bass", "Picked Rock"];
    check::<zestkeys_bass::Bass>(&presets, &[(0.8, 0.0)], Some((60, 100)), &[0.0], 0);
}

#[test]
fn piano_middle_holds_its_notes() {
    check::<zestkeys_piano::Piano>(&["Concert Grand", "Bright Studio", "Felt"], SOFT_AND_HARD, Some((48, 90)), &[0.0], 0);
}

#[test]
fn scat_sings_an_octave_down() {
    check::<zestkeys_scat::Scat>(&["Sing Song"], &[(0.4, 0.0), (0.7, 0.0)], Some((45, 84)), &[-12.0], 0);
}

#[test]
fn cross_modulated_synths_stay_in_tune() {
    let plays = &[(0.5, 0.0), (1.0, 0.0)];
    check::<zestkeys_synth::Synth>(&["Ballad Tines"], plays, Some((30, 90)), &[0.0], 0);
    check::<zestkeys_synth::Synth>(&["Digital Slap"], plays, Some((40, 96)), &[0.0, -12.0], 0);
}

#[test]
fn pads_organs_and_chips_hold_their_notes() {
    let plays = &[(0.7, 0.0)];
    check::<zestkeys_pad::Pad>(&["Warm Blanket", "Aah Choir"], plays, Some((36, 96)), &[0.0, -12.0], 1);
    check::<zestkeys_organ::Organ>(&["Foundations", "Soft Flutes", "Baroque Positive"], plays, None, &[0.0], 0);
    check::<zestkeys_c64::C64>(&["Classic Pulse", "PWM Strings", "Tiny Flute"], plays, None, &[0.0], 0);
}

#[test]
fn every_skank_key_is_heard() {
    let preset = zestkeys_guitar::Guitar::PRESETS.iter().find(|p| p.name == "Reggae Skank").unwrap();
    let (mut engine, _params) = ready::<zestkeys_guitar::Guitar>(preset);
    for key in 40..=86 {
        let x = sound(&mut engine, key, 0.7, 0.0, 1.0);
        let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.02, "key {key} peaks at {peak}");
    }
}

fn tone(x: &[f32], f: f32) -> f32 {
    let (mut a, mut b) = (0.0f32, 0.0f32);
    for (i, v) in x.iter().enumerate() {
        let v = v * (std::f32::consts::PI * i as f32 / x.len() as f32).sin().powi(2);
        let t = (std::f64::consts::TAU * f as f64 * i as f64 / RATE as f64) as f32;
        a += v * t.cos();
        b += v * t.sin();
    }
    a * a + b * b
}

fn band(x: &[f32], low: f32, high: f32) -> f32 {
    let mut sum = 0.0;
    let mut f = low;
    while f < high {
        let (mut a, mut b) = (0.0f32, 0.0f32);
        for (i, v) in x.iter().enumerate() {
            let t = std::f32::consts::TAU * f * i as f32 / RATE;
            a += v * t.cos();
            b += v * t.sin();
        }
        sum += a * a + b * b;
        f += 5.0;
    }
    10.0 * (sum + 1.0e-12).log10()
}

#[test]
fn every_kit_tunes_its_drums_in_order() {
    for preset in zestkeys_drums::Drums::PRESETS {
        let (mut engine, _params) = ready::<zestkeys_drums::Drums>(preset);
        let notes = [36, 41, 45, 48, 50].map(|key| {
            let x = sound(&mut engine, key, 0.8, 0.0, 0.15);
            let x = &x[2_400..21_600];
            (30..=400).map(|f| f as f32).max_by(|a, b| tone(x, *a).total_cmp(&tone(x, *b))).unwrap()
        });
        assert!(notes.windows(2).all(|w| w[0] < w[1]), "{}: {notes:?}", preset.name);
    }
}

#[test]
fn kick_drums_carry_the_low_end() {
    for name in ["Studio Kit", "Big Rock", "Tight Funk", "Lo-Fi Dry", "Arena"] {
        let preset = zestkeys_drums::Drums::PRESETS.iter().find(|p| p.name == name).unwrap();
        let (mut engine, _params) = ready::<zestkeys_drums::Drums>(preset);
        let x = sound(&mut engine, 36, 0.9, 0.0, 0.1);
        let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs())) * 0.5;
        let (deep, mid) = (band(&x[..14_400], 30.0, 120.0), band(&x[..14_400], 120.0, 400.0));
        assert!(peak < 1.0, "{name} peaks at {peak}");
        assert!(deep > mid + 4.0, "{name}: {deep:.1} dB low against {mid:.1} dB above");
    }
}
