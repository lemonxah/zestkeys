mod wav;
use wav::save;
use zestkeys_engine::piano::{Engine, Settings};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let score = std::fs::read_to_string(&args[1]).unwrap();
    let sr = 48_000u32;
    let mut cfg = Settings {
        ..Settings::default()
    };
    let mut events: Vec<(f64, String, f32, f32)> = Vec::new();
    let mut seconds = 0.0f64;
    for line in score.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 3 {
            continue;
        }
        let v = |i: usize| f.get(i).map_or(0.0, |x| x.parse::<f32>().unwrap());
        if f[0] == "set" {
            match f[1] {
                "gain" => cfg.gain = v(2),
                "room" => cfg.room = v(2),
                "body" => cfg.body = v(2),
                "noise" => cfg.noise = v(2),
                "bright" => cfg.brightness = v(2),
                "pedalnoise" => cfg.pedal = v(2),
                "resonance" => cfg.resonance = v(2),
                "duplex" => cfg.duplex = v(2),
                "hardness" => cfg.hardness = v(2),
                "detune" => cfg.detune = v(2),
                "size" => cfg.size = v(2),
                "across" => cfg.mics.across = v(2),
                "along" => cfg.mics.along = v(2),
                "height" => cfg.mics.height = v(2),
                "spacing" => cfg.mics.spacing = v(2),
                "width" => cfg.width = v(2),
                other => panic!("{other}"),
            }
            continue;
        }
        let t: f64 = f[0].parse().unwrap();
        seconds = seconds.max(t);
        events.push((t, f[1].to_string(), v(2), v(3)));
    }
    events.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut engine = Engine::new(sr as f32, cfg);
    let total = (seconds * sr as f64) as usize;
    let (mut l, mut r) = (vec![0.0; total], vec![0.0; total]);
    let start = std::time::Instant::now();
    let mut worst = 0.0f64;
    let mut at = 0;
    for (t, kind, a, b) in &events {
        let to = ((t * sr as f64) as usize).min(total);
        while at < to {
            let end = (at + 128).min(to);
            let block = std::time::Instant::now();
            engine.render(&mut l[at..end], &mut r[at..end]);
            let load = block.elapsed().as_secs_f64() * sr as f64 / (end - at) as f64;
            if end - at == 128 {
                worst = worst.max(load);
            }
            at = end;
        }
        match kind.as_str() {
            "on" => engine.note_on(*a as u8, *b),
            "off" => engine.note_off(*a as u8),
            "pedal" => engine.sustain_pedal(*a),
            "soft" => engine.soft_pedal(*a),
            "end" => {}
            other => panic!("{other}"),
        }
    }
    let load = start.elapsed().as_secs_f64() / seconds;
    eprintln!("{seconds:.1}s cpu {:.2}% worst {:.2}%", load * 100.0, worst * 100.0);
    save(&args[2], sr, &l, &r);
}
