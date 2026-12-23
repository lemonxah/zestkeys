use crate::{Control, Instrument};
use nice_plug::prelude::*;
use std::collections::HashSet;

const RATE: f32 = 48_000.0;

fn play<I: Instrument>(params: &I::Settings, keys: &[u8], velocity: f32, hold: f32, total: f32) -> (f32, f32) {
    let mut engine = I::create(RATE, params);
    engine.update(params);
    for k in keys {
        engine.note_on(0, *k, velocity);
    }
    let (mut l, mut r) = ([0.0f32; 128], [0.0f32; 128]);
    let (mut peak, mut loud, mut mean) = (0.0f32, 0.0f32, 0.0f32);
    let mut low = [0.0f32; 2];
    let blocks = (total * RATE / 128.0) as usize;
    let release = (hold * RATE / 128.0) as usize;
    for b in 0..blocks {
        if b == release {
            for k in keys {
                engine.note_off(0, *k);
            }
        }
        l.fill(0.0);
        r.fill(0.0);
        engine.render(&mut l, &mut r);
        for (x, y) in l.iter().zip(&r) {
            assert!(x.is_finite() && y.is_finite(), "not finite");
            peak = peak.max(x.abs()).max(y.abs());
            low[0] += 0.013 * (x - low[0]);
            low[1] += 0.013 * (y - low[1]);
            let e = ((x - low[0]).powi(2) + (y - low[1]).powi(2)) * 0.5;
            mean += (e - mean) * (1.0 / (0.12 * RATE));
        }
        loud = loud.max(mean);
    }
    (10.0 * (loud + 1.0e-12).log10(), peak)
}

pub fn audit<I: Instrument>(note: &[u8], chord: &[u8], seconds: f32) {
    let params = I::Settings::default();
    let map = params.param_map();
    let ids: HashSet<&str> = map.iter().map(|(id, _, _)| id.as_str()).collect();
    assert_eq!(ids.len(), map.len(), "parameter ids repeat");
    for page in I::layout().pages {
        for control in page.sections.iter().flat_map(|s| &s.controls) {
            let used: Vec<&str> = match control {
                Control::Knob(id, _) | Control::Switch(id, _) | Control::Choice(id, _) => vec![id],
                Control::Stop { id, level, .. } => vec![id, level],
            };
            for id in used {
                assert!(ids.contains(id), "{}: control {id} has no parameter", I::NAME);
            }
        }
    }
    let spill = crate::ui::spill(&I::layout());
    assert!(spill.is_empty(), "{}: {spill:#?}", I::NAME);
    let mut names = HashSet::new();
    let mut faults = Vec::new();
    for preset in I::PRESETS {
        assert!(names.insert(preset.name), "{}: two presets called {}", I::NAME, preset.name);
        let mut set = HashSet::new();
        for (id, _) in preset.values {
            assert!(ids.contains(id), "{}: {} sets unknown {id}", I::NAME, preset.name);
            assert!(set.insert(*id), "{}: {} sets {id} twice", I::NAME, preset.name);
        }
        for (id, ptr, _) in &map {
            let value = preset.values.iter().find(|(name, _)| name == id);
            unsafe {
                let normal = match value {
                    Some((_, v)) => {
                        let normal = ptr.preview_normalized(*v);
                        let back = ptr.preview_plain(normal);
                        if (back - v).abs() > 0.02 * v.abs().max(0.5) {
                            faults.push(format!("{}: {id} {v} is out of range", preset.name));
                        }
                        normal
                    }
                    None => ptr.default_normalized_value(),
                };
                ptr._internal_set_normalized_value(normal);
            }
        }
        let (loud, _) = play::<I>(&params, note, 0.8, seconds, seconds + 0.5);
        let (_, peak) = play::<I>(&params, chord, 1.0, seconds, seconds + 0.5);
        println!("{} | {} | {loud:.1} | {peak:.2}", I::NAME, preset.name);
        if loud < -40.0 {
            faults.push(format!("{}: too quiet at {loud:.1} dB", preset.name));
        }
        if peak > 1.0 {
            faults.push(format!("{}: peak {peak:.2}", preset.name));
        }
    }
    assert!(faults.is_empty(), "{}: {faults:#?}", I::NAME);
}
