use nice_plug::prelude::*;
use std::io::Write;
use zestkeys_shell::Instrument;

const RATE: f32 = 48_000.0;

fn render<I: Instrument>(preset: &str, score: &str, out: &str) {
    let params = I::Settings::default();
    let chosen = I::PRESETS.iter().find(|p| p.name == preset).unwrap_or_else(|| panic!("no preset {preset}"));
    for (id, ptr, _) in params.param_map() {
        if let Some((_, v)) = chosen.values.iter().find(|(name, _)| *name == id) {
            unsafe { ptr._internal_set_normalized_value(ptr.preview_normalized(*v)) };
        }
    }
    let changes = std::env::var("SET").unwrap_or_default();
    for (name, value) in changes.split(',').filter_map(|c| c.split_once('=')) {
        let (_, ptr, _) = params.param_map().into_iter().find(|(id, ..)| id == name).unwrap_or_else(|| panic!("no setting {name}"));
        unsafe { ptr._internal_set_normalized_value(ptr.preview_normalized(value.parse().unwrap())) };
    }
    let mut engine = I::create(RATE, &params);
    engine.update(&params);
    let mut file = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    let (mut l, mut r) = ([0.0f32; 64], [0.0f32; 64]);
    let mut at = 0usize;
    for line in std::fs::read_to_string(score).unwrap().lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let until = (f[0].parse::<f32>().unwrap() * RATE) as usize;
        while at < until {
            l.fill(0.0);
            r.fill(0.0);
            engine.render(&mut l, &mut r);
            for (a, b) in l.iter().zip(&r) {
                file.write_all(&a.to_le_bytes()).unwrap();
                file.write_all(&b.to_le_bytes()).unwrap();
            }
            at += 64;
        }
        let number = |i: usize| f[i].parse::<f32>().unwrap();
        match f[1] {
            "on" => engine.note_on(0, number(2) as u8, number(3)),
            "off" => engine.note_off(0, number(2) as u8),
            "cc" => engine.control(0, number(2) as u8, number(3)),
            "touch" => engine.pressure(0, None, number(2)),
            "reset" => engine.reset(),
            _ => {}
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let run = match a[0].as_str() {
        "piano" => render::<zestkeys_piano::Piano>,
        "organ" => render::<zestkeys_organ::Organ>,
        "guitar" => render::<zestkeys_guitar::Guitar>,
        "bass" => render::<zestkeys_bass::Bass>,
        "strings" => render::<zestkeys_strings::Strings>,
        "winds" => render::<zestkeys_winds::Winds>,
        "drums" => render::<zestkeys_drums::Drums>,
        "pad" => render::<zestkeys_pad::Pad>,
        "scat" => render::<zestkeys_scat::Scat>,
        "synth" => render::<zestkeys_synth::Synth>,
        "c64" => render::<zestkeys_c64::C64>,
        other => panic!("{other}"),
    };
    run(&a[1], &a[2], &a[3]);
}
