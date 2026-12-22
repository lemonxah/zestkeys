mod wav;
use wav::save;
use zestkeys_engine::organ::{Division, Engine, STOPS, Settings};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let score = std::fs::read_to_string(&args[1]).unwrap();
    let sr = 48_000u32;
    let mut cfg = Settings::default();
    let mut events: Vec<(f64, String, u8, String)> = Vec::new();
    let mut seconds = 0.0f64;
    for line in score.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.is_empty() {
            continue;
        }
        if f[0] == "stops" {
            for (slot, s) in cfg.stops.iter_mut().zip(&STOPS) {
                *slot = f.contains(&s.id) || f.contains(&"all");
            }
            continue;
        }
        if f[0] == "set" {
            let v: f32 = f[2].parse().unwrap();
            match f[1] {
                "room" => cfg.room = v,
                "gain" => cfg.gain = v,
                "breath" => cfg.breath = v,
                "action" => cfg.action = v,
                "detune" => cfg.detune = v,
                "couple" => {
                    cfg.swell_to_great = v > 0.0;
                    cfg.positive_to_great = v > 0.0;
                }
                "tremulant" => cfg.tremulant = [v > 0.0; 3],
                "expression" => cfg.expression = v,
                other => panic!("{other}"),
            }
            continue;
        }
        let t: f64 = f[0].parse().unwrap();
        seconds = seconds.max(t);
        let key = f[2].parse().unwrap();
        events.push((t, f[1].into(), key, f.get(3).unwrap_or(&"gt").to_string()));
    }
    events.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut engine = Engine::new(sr as f32, cfg);
    let total = (seconds * sr as f64) as usize;
    let (mut l, mut r) = (vec![0.0; total], vec![0.0; total]);
    let (mut worst, mut most) = (0.0f64, 0);
    let start = std::time::Instant::now();
    let mut at = 0;
    for (t, kind, key, manual) in &events {
        let to = ((t * sr as f64) as usize).min(total);
        while at < to {
            let end = (at + 128).min(to);
            let block = std::time::Instant::now();
            engine.render(&mut l[at..end], &mut r[at..end]);
            if end - at == 128 {
                worst = worst.max(block.elapsed().as_secs_f64() * sr as f64 / 128.0);
            }
            most = most.max(engine.active_pipes());
            at = end;
        }
        let division = match manual.as_str() {
            "sw" => Division::Swell,
            "po" => Division::Positive,
            "pd" => Division::Pedal,
            _ => Division::Great,
        };
        match kind.as_str() {
            "on" => engine.note_on(division, *key),
            "off" => engine.note_off(division, *key),
            _ => {}
        }
    }
    let load = start.elapsed().as_secs_f64() / seconds;
    eprintln!("cpu {:.2}% worst {:.2}% pipes {most}", load * 100.0, worst * 100.0);
    save(&args[2], sr, &l, &r);
}
