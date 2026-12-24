mod ear;

use ear::{RATE, SPAN, pitch};
use nice_plug::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use zestkeys_shell::Instrument;


fn listen() -> [f32; 3] {
    let late = std::env::var("LATE").ok().and_then(|v| v.parse().ok());
    [0.12, 0.55, late.unwrap_or(1.05)]
}

fn run<I: Instrument>(only: Option<&str>, low: u8, high: u8, next: &AtomicUsize) {
    let (low, high) = if std::env::var_os("ALL_KEYS").is_some() { (21, top()) } else { (low, high) };
    std::thread::scope(|scope| {
        for _ in 0..22 {
            scope.spawn(|| {
                loop {
                    let Some(preset) = I::PRESETS.get(next.fetch_add(1, Relaxed)) else { return };
                    if only.is_some_and(|o| o != preset.name) {
                        continue;
                    }
                    let params = I::Settings::default();
                    for (id, ptr, _) in params.param_map() {
                        if let Some((_, v)) = preset.values.iter().find(|(name, _)| *name == id) {
                            unsafe { ptr._internal_set_normalized_value(ptr.preview_normalized(*v)) };
                        }
                    }
                    let mut engine = I::create(RATE, &params);
                    engine.update(&params);
                    let mut text = String::new();
                    for key in low..=high {
                        for velocity in hits() {
                            engine.reset();
                            engine.note_on(0, key, velocity);
                            let total = ((listen()[2] * RATE) as usize + SPAN).next_multiple_of(64);
                            let (mut l, mut r) = (vec![0.0f32; total], vec![0.0f32; total]);
                            if let Ok(touch) = std::env::var("TOUCH") {
                                engine.pressure(0, None, touch.parse().unwrap());
                            }
                            for (l, r) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
                                engine.render(l, r);
                            }
                            engine.note_off(0, key);
                            text += &format!("{}\t{}\t{key}\t{velocity}", I::NAME, preset.name);
                            for start in listen() {
                                let at = (start * RATE) as usize;
                                let x: Vec<f32> = l[at..at + SPAN].iter().zip(&r[at..at + SPAN]).map(|(a, b)| a + b).collect();
                                let loud = 10.0 * (x.iter().map(|v| v * v).sum::<f32>() / SPAN as f32 + 1.0e-12).log10();
                                let (f, sure) = pitch(&x);
                                let off = if f > 0.0 { 12.0 * (f / 440.0).log2() + 69.0 - key as f32 } else { 99.0 };
                                text += &format!("\t{off:.3}\t{sure:.3}\t{loud:.1}");
                                if let Some(dir) = std::env::var_os("DUMP").filter(|_| off.abs() > 0.4 && start == listen()[2]) {
                                    let bytes: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
                                    let name = format!("{}_{key}_{velocity}.raw", preset.name);
                                    std::fs::write(std::path::Path::new(&dir).join(name), bytes).unwrap();
                                }
                            }
                            text.push('\n');
                        }
                    }
                    print!("{text}");
                }
            });
        }
    });
}

fn top() -> u8 {
    std::env::var("TOP").ok().and_then(|v| v.parse().ok()).unwrap_or(108)
}

fn hits() -> Vec<f32> {
    let given = std::env::var("HITS").unwrap_or("0.3,0.95".into());
    if let Ok(count) = given.trim_start_matches('x').parse::<u32>() && given.starts_with('x') {
        return (0..count).map(|i| 0.15 + 0.85 * i as f32 / (count - 1) as f32).collect();
    }
    given.split(',').map(|v| v.parse().unwrap()).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let next = AtomicUsize::new(0);
    let only = a.get(1).map(String::as_str);
    match a[0].as_str() {
        "piano" => run::<zestkeys_piano::Piano>(only, 21, 108, &next),
        "organ" => run::<zestkeys_organ::Organ>(only, 36, 96, &next),
        "guitar" => run::<zestkeys_guitar::Guitar>(only, 28, 96, &next),
        "bass" => run::<zestkeys_bass::Bass>(only, 23, 67, &next),
        "strings" => run::<zestkeys_strings::Strings>(only, 28, 103, &next),
        "winds" => run::<zestkeys_winds::Winds>(only, 34, 105, &next),
        "pad" => run::<zestkeys_pad::Pad>(only, 21, 108, &next),
        "scat" => run::<zestkeys_scat::Scat>(only, 33, 96, &next),
        "synth" => run::<zestkeys_synth::Synth>(only, 21, 108, &next),
        "c64" => run::<zestkeys_c64::C64>(only, 21, 108, &next),
        other => panic!("{other}"),
    }
}
