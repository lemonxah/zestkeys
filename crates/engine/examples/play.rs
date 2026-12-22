mod wav;
use wav::save;
use zestkeys_engine::{bowed, drums, guitar, pad, scat, sid, synth};

enum Any {
    Guitar(Box<guitar::Engine>),
    Bowed(Box<bowed::Engine>),
    Drums(Box<drums::Engine>),
    Pad(Box<pad::Engine>),
    Synth(Box<synth::Engine>),
    Sid(Box<sid::Engine>),
    Scat(Box<scat::Engine>),
}

fn patch(y: &mut synth::Settings, name: &str, x: f32) {
    match name {
        "gain" => y.gain = 10.0f32.powf(x / 20.0),
        "tuning" => y.tuning = x,
        "wave_a" => y.wave_a = [synth::Wave::Saw, synth::Wave::Pulse, synth::Wave::Triangle, synth::Wave::Sine][x as usize],
        "wave_b" => y.wave_b = [synth::Wave::Saw, synth::Wave::Pulse, synth::Wave::Triangle, synth::Wave::Sine][x as usize],
        "mix" => y.mix = x,
        "interval" => y.interval = x,
        "fine" => y.fine = x,
        "width" => y.width = x,
        "sync" => y.sync = x > 0.0,
        "fm" => y.fm = x,
        "sub" => y.sub = x,
        "noise" => y.noise = x,
        "unison" => y.unison = x as u8,
        "detune" => y.detune = x,
        "filter" => y.filter = [synth::Filter::Low24, synth::Filter::Low12, synth::Filter::Band, synth::Filter::High][x as usize],
        "cutoff" => y.cutoff = x,
        "resonance" => y.resonance = x,
        "drive" => y.drive = x,
        "filter_env" => y.filter_env = x,
        "track" => y.track = x,
        "filter_attack" => y.filter_attack = x,
        "filter_decay" => y.filter_decay = x,
        "filter_sustain" => y.filter_sustain = x,
        "filter_release" => y.filter_release = x,
        "attack" => y.attack = x,
        "decay" => y.decay = x,
        "sustain" => y.sustain = x,
        "release" => y.release = x,
        "velocity" => y.velocity = x,
        "lfo_rate" => y.lfo_rate = x,
        "lfo_pitch" => y.lfo_pitch = x,
        "lfo_filter" => y.lfo_filter = x,
        "lfo_width" => y.lfo_width = x,
        "play" => y.play = [synth::Play::Poly, synth::Play::Mono, synth::Play::Legato][x as usize],
        "glide" => y.glide = x,
        "arp" => y.arp = [synth::Arp::Off, synth::Arp::Up, synth::Arp::Down, synth::Arp::UpDown, synth::Arp::Random][x as usize],
        "tempo" => y.tempo = x,
        "octaves" => y.octaves = x as u8,
        "drift" => y.drift = x,
        "chorus" => y.chorus = x,
        "echo" => y.echo = x,
        "echo_time" => y.echo_time = x,
        "room" => y.room = x,
        "spread" => y.spread = x,
        other => panic!("{other}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let score = std::fs::read_to_string(&args[1]).unwrap();
    let sr = 48_000u32;
    let mut g = guitar::Settings::default();
    let mut b = bowed::Settings::default();
    let mut d = drums::Settings::default();
    let mut p = pad::Settings::default();
    let mut y = synth::Settings::default();
    let mut c = sid::Settings::default();
    let mut t = scat::Settings::default();
    let mut which = "steel".to_string();
    let mut events: Vec<(f64, String, f32, f32)> = Vec::new();
    for line in score.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let v = |i: usize| f.get(i).map_or(0.0, |x| x.parse::<f32>().unwrap());
        match f.first() {
            None => {}
            Some(&"use") => which = f[1].to_string(),
            Some(&"patch") => patch(&mut y, f[1], v(2)),
            Some(&"set") => {
                let x = v(2);
                match f[1] {
                    "room" => (g.room, b.room, d.room, t.room) = (x, x, x, x),
                    "gain" => (g.gain, b.gain, d.gain) = (x, x, x),
                    "drive" => g.drive = x,
                    "position" => (g.position, b.position) = (x, x),
                    "attack" => (g.attack, b.attack) = (x, x),
                    "pressure" => b.pressure = x,
                    "vibrato" => (g.vibrato, b.vibrato) = (x, x),
                    "players" => b.players = x as u8,
                    "pizz" => b.plucked = x > 0.0,
                    "legato" => b.legato = x > 0.0,
                    "grain" => b.grain = x,
                    "style" => t.style = [scat::Style::Scat, scat::Style::Shuffle, scat::Style::Doo, scat::Style::Bah, scat::Style::Dat, scat::Style::Wow, scat::Style::Hum][x as usize],
                    "singers" => t.singers = x as u8,
                    "strum" => g.strum = x,
                    "mode" => g.mode = [guitar::Mode::Fingers, guitar::Mode::Lead, guitar::Mode::Strum, guitar::Mode::Rhythm][x as usize],
                    "fretting" => g.fretting = x > 0.0,
                    "stroke" => g.stroke = [guitar::Stroke::Down, guitar::Stroke::Up, guitar::Stroke::Alternate, guitar::Stroke::Keys][x as usize],
                    "pattern" => g.pattern = x as u8,
                    "tempo" => g.tempo = x,
                    "slide" => g.slide = x,
                    "squeak" => g.squeak = x,
                    "noise" => g.noise = x,
                    "hand" => g.hand = [guitar::Hand::Fingers, guitar::Hand::Pick, guitar::Hand::Slap][x as usize],
                    "five" => g.five = x > 0.0,
                    "fretless" => g.fretless = x > 0.0,
                    "pickup" => g.pickup = x,
                    "tone" => g.tone = x,
                    "wave" => {
                        y.wave_a = [synth::Wave::Saw, synth::Wave::Pulse, synth::Wave::Triangle, synth::Wave::Sine][(x as usize).min(3)];
                        y.wave_b = y.wave_a;
                        c.wave = [
                            sid::Wave::Triangle, sid::Wave::Saw, sid::Wave::Pulse, sid::Wave::Noise,
                            sid::Wave::TriangleSaw, sid::Wave::TrianglePulse, sid::Wave::SawPulse,
                        ][x as usize];
                    }
                    "unison" => y.unison = x as u8,
                    "arp" => {
                        y.arp = if x > 0.0 { synth::Arp::Up } else { synth::Arp::Off };
                        c.play = if x > 0.0 { sid::Play::Arpeggio } else { sid::Play::Poly };
                    }
                    "resonance" => (y.resonance, c.resonance) = (x, (x * 15.0) as u8),
                    "cutoff" => (y.cutoff, c.cutoff) = (x, x),
                    "chip" => c.chip = if x > 0.0 { sid::Chip::Mos8580 } else { sid::Chip::Mos6581 },
                    "chips" => c.chips = x as u8,
                    "filter" => c.filter = [sid::Filter::Off, sid::Filter::Low, sid::Filter::Band, sid::Filter::High][x as usize],
                    "sweep" => c.sweep = x,
                    "dry" => {
                        (y.chorus, y.echo, y.room, y.drift, y.fine, y.sub) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                        (c.echo, c.vibrato, c.sweep) = (0.0, 0.0, 0.0);
                        (p.space, p.ensemble, p.motion) = (0.0, 0.0, 0.0);
                    }
                    "sync" => (y.sync, c.sync) = (x > 0.0, x > 0.0),
                    "ring" => c.ring = x > 0.0,
                    "sustain" => c.sustain = x as u8,
                    "layer" => {
                        (p.warm, p.choir, p.glass, p.air, p.deep, p.shimmer) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                        *[&mut p.warm, &mut p.choir, &mut p.glass, &mut p.air, &mut p.deep, &mut p.shimmer][x as usize] = 1.0;
                    }
                    other => panic!("{other}"),
                }
            }
            _ => events.push((v(0) as f64, f[1].into(), v(2), v(3))),
        }
    }
    events.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rate = sr as f32;
    let mut e = match which.as_str() {
        "steel" | "nylon" | "electric" | "bassguitar" => {
            g.model = match which.as_str() {
                "steel" => guitar::Model::Steel,
                "nylon" => guitar::Model::Nylon,
                "bassguitar" => guitar::Model::Bass,
                _ => guitar::Model::Electric,
            };
            Any::Guitar(Box::new(guitar::Engine::new(rate, g)))
        }
        "pad" => Any::Pad(Box::new(pad::Engine::new(rate, p))),
        "synth" => Any::Synth(Box::new(synth::Engine::new(rate, y))),
        "sid" => Any::Sid(Box::new(sid::Engine::new(rate, c))),
        "scat" => Any::Scat(Box::new(scat::Engine::new(rate, t))),
        "drums" => Any::Drums(Box::new(drums::Engine::new(rate, d))),
        name => {
            b.model = match name {
                "violin" => bowed::Model::Violin,
                "viola" => bowed::Model::Viola,
                "cello" => bowed::Model::Cello,
                _ => bowed::Model::Bass,
            };
            Any::Bowed(Box::new(bowed::Engine::new(rate, b)))
        }
    };
    let seconds = events.last().unwrap().0;
    let total = (seconds * sr as f64) as usize;
    let (mut l, mut r) = (vec![0.0; total], vec![0.0; total]);
    let start = std::time::Instant::now();
    let (mut at, mut worst) = (0, 0.0f64);
    for (t, kind, a, v) in &events {
        let to = ((t * sr as f64) as usize).min(total);
        while at < to {
            let end = (at + 128).min(to);
            let clock = std::time::Instant::now();
            let (x, y) = (&mut l[at..end], &mut r[at..end]);
            match &mut e {
                Any::Guitar(e) => e.render(x, y),
                Any::Bowed(e) => e.render(x, y),
                Any::Drums(e) => e.render(x, y),
                Any::Pad(e) => e.render(x, y),
                Any::Synth(e) => e.render(x, y),
                Any::Sid(e) => e.render(x, y),
                Any::Scat(e) => e.render(x, y),
            }
            if end - at == 128 {
                worst = worst.max(clock.elapsed().as_secs_f64() * sr as f64 / 128.0);
            }
            at = end;
        }
        let key = *a as u8;
        match (&mut e, kind.as_str()) {
            (Any::Guitar(e), "on") => e.note_on(key, *v),
            (Any::Guitar(e), "off") => e.note_off(key),
            (Any::Guitar(e), "show") => eprintln!("{t:.2} {:?}", (0..6).map(|i| { let x = e.string(i); (x.trunc(), (x.fract() * 100.0) as i32) }).collect::<Vec<_>>()),
            (Any::Guitar(e), "pedal") => e.sustain_pedal(*a),
            (Any::Bowed(e), "on") => e.note_on(key, *v),
            (Any::Bowed(e), "off") => e.note_off(key),
            (Any::Bowed(e), "pedal") => e.sustain_pedal(*a),
            (Any::Pad(e), "on") => e.note_on(key, *v),
            (Any::Pad(e), "off") => e.note_off(key),
            (Any::Synth(e), "on") => e.note_on(key, *v),
            (Any::Synth(e), "off") => e.note_off(key),
            (Any::Scat(e), "on") => e.note_on(key, *v),
            (Any::Scat(e), "off") => e.note_off(key),
            (Any::Sid(e), "on") => e.note_on(key, *v),
            (Any::Sid(e), "off") => e.note_off(key),
            (Any::Drums(e), "on") => e.note_on(key, *v),
            _ => {}
        }
    }
    let load = start.elapsed().as_secs_f64() / seconds;
    eprintln!("cpu {:.2}% worst {:.2}%", load * 100.0, worst * 100.0);
    save(&args[2], sr, &l, &r);
}
