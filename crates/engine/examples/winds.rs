use std::io::Write;
use zestkeys_engine::winds::{Engine, Model, Settings};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let which = Model::ALL[args[1].parse::<usize>().unwrap()];
    let velocity: f32 = args[2].parse().unwrap();
    let mut cfg = Settings { model: which, vibrato: 0.0, room: 0.0, ..Settings::default() };
    for pair in args[4..].chunks(2) {
        let v: f32 = pair[1].parse().unwrap();
        match pair[0].as_str() {
            "air" => cfg.air = v,
            "keys" => cfg.keys = v,
            "breath" => cfg.breath = v,
            "embouchure" => cfg.embouchure = v,
            "brightness" => cfg.brightness = v,
            "growl" => cfg.growl = v,
            "vibrato" => cfg.vibrato = v,
            "room" => cfg.room = v,
            other => panic!("{other}"),
        }
    }
    let (low, high) = which.range();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&args[3]).unwrap());
    for key in low..=high {
        let mut engine = Engine::new(48_000.0, cfg);
        engine.note_on(key, velocity);
        let (mut l, mut r) = (vec![0.0f32; 57_600], vec![0.0f32; 57_600]);
        engine.render(&mut l[..43_200], &mut r[..43_200]);
        engine.note_off(key);
        engine.render(&mut l[43_200..], &mut r[43_200..]);
        for (a, b) in l.iter().zip(&r) {
            out.write_all(&((a + b) * 0.5).to_le_bytes()).unwrap();
        }
    }
}
