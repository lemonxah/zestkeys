use zestkeys_engine::synth::{Arp, Engine, FIRST_KEY, Filter, LAST_KEY, Play, Settings, Wave};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell, TRACE};

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    #[id = "saw"]
    #[name = "Saw"]
    Saw,
    #[id = "pulse"]
    #[name = "Pulse"]
    Pulse,
    #[id = "triangle"]
    #[name = "Triangle"]
    Triangle,
    #[id = "sine"]
    #[name = "Sine"]
    Sine,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    #[id = "low24"]
    #[name = "Low 24 dB"]
    Low24,
    #[id = "low12"]
    #[name = "Low 12 dB"]
    Low12,
    #[id = "band"]
    #[name = "Band"]
    Band,
    #[id = "high"]
    #[name = "High"]
    High,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[id = "poly"]
    #[name = "Poly"]
    Poly,
    #[id = "mono"]
    #[name = "Mono"]
    Mono,
    #[id = "legato"]
    #[name = "Legato"]
    Legato,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Arpeggio {
    #[id = "off"]
    #[name = "Off"]
    Off,
    #[id = "up"]
    #[name = "Up"]
    Up,
    #[id = "down"]
    #[name = "Down"]
    Down,
    #[id = "updown"]
    #[name = "Up/Down"]
    UpDown,
    #[id = "random"]
    #[name = "Random"]
    Random,
}

#[derive(Params)]
pub struct SynthParams {
    #[id = "gain"]
    gain: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "wave_a"]
    wave_a: EnumParam<Shape>,
    #[id = "wave_b"]
    wave_b: EnumParam<Shape>,
    #[id = "mix"]
    mix: FloatParam,
    #[id = "interval"]
    interval: FloatParam,
    #[id = "fine"]
    fine: FloatParam,
    #[id = "width"]
    width: FloatParam,
    #[id = "sync"]
    sync: BoolParam,
    #[id = "fm"]
    fm: FloatParam,
    #[id = "sub"]
    sub: FloatParam,
    #[id = "noise"]
    noise: FloatParam,
    #[id = "unison"]
    unison: IntParam,
    #[id = "detune"]
    detune: FloatParam,
    #[id = "filter"]
    filter: EnumParam<Kind>,
    #[id = "cutoff"]
    cutoff: FloatParam,
    #[id = "resonance"]
    resonance: FloatParam,
    #[id = "drive"]
    drive: FloatParam,
    #[id = "filter_env"]
    filter_env: FloatParam,
    #[id = "track"]
    track: FloatParam,
    #[id = "filter_attack"]
    filter_attack: FloatParam,
    #[id = "filter_decay"]
    filter_decay: FloatParam,
    #[id = "filter_sustain"]
    filter_sustain: FloatParam,
    #[id = "filter_release"]
    filter_release: FloatParam,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "decay"]
    decay: FloatParam,
    #[id = "sustain"]
    sustain: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "velocity"]
    velocity: FloatParam,
    #[id = "lfo_rate"]
    lfo_rate: FloatParam,
    #[id = "lfo_pitch"]
    lfo_pitch: FloatParam,
    #[id = "lfo_filter"]
    lfo_filter: FloatParam,
    #[id = "lfo_width"]
    lfo_width: FloatParam,
    #[id = "play"]
    play: EnumParam<Mode>,
    #[id = "glide"]
    glide: FloatParam,
    #[id = "arp"]
    arp: EnumParam<Arpeggio>,
    #[id = "tempo"]
    tempo: FloatParam,
    #[id = "octaves"]
    octaves: IntParam,
    #[id = "drift"]
    drift: FloatParam,
    #[id = "chorus"]
    chorus: FloatParam,
    #[id = "echo"]
    echo: FloatParam,
    #[id = "echo_time"]
    echo_time: FloatParam,
    #[id = "room"]
    room: FloatParam,
    #[id = "spread"]
    spread: FloatParam,
}

impl Default for SynthParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 415.00, 466.00, " Hz"),
            wave_a: EnumParam::new("Oscillator 1", Shape::Saw),
            wave_b: EnumParam::new("Oscillator 2", Shape::Saw),
            mix: percent("Oscillator Mix", d.mix, 1.0),
            interval: linear("Osc 2 Interval", d.interval, -24.00, 24.00, " st"),
            fine: linear("Osc 2 Fine", d.fine, -50.00, 50.00, " ct"),
            width: percent("Pulse Width", d.width, 1.0),
            sync: BoolParam::new("Osc Sync", d.sync),
            fm: percent("Cross Modulation", d.fm, 1.0),
            sub: percent("Sub Oscillator", d.sub, 1.0),
            noise: percent("Noise", d.noise, 1.0),
            unison: IntParam::new(
                "Unison",
                d.unison as i32,
                IntRange::Linear { min: 1, max: 7 },
            ),
            detune: percent("Unison Detune", d.detune, 1.0),
            filter: EnumParam::new("Filter", Kind::Low24),
            cutoff: skewed("Cutoff", d.cutoff, 20.0000, 18000.00, " Hz"),
            resonance: percent("Resonance", d.resonance, 1.0),
            drive: percent("Drive", d.drive, 1.0),
            filter_env: linear("Filter Envelope", d.filter_env, -60.00, 60.00, " st"),
            track: percent("Key Follow", d.track, 1.0),
            filter_attack: skewed("Filter Attack", d.filter_attack, 0.0010, 8.00, " s"),
            filter_decay: skewed("Filter Decay", d.filter_decay, 0.0050, 8.00, " s"),
            filter_sustain: percent("Filter Sustain", d.filter_sustain, 1.0),
            filter_release: skewed("Filter Release", d.filter_release, 0.0050, 10.00, " s"),
            attack: skewed("Attack", d.attack, 0.0010, 8.00, " s"),
            decay: skewed("Decay", d.decay, 0.0050, 8.00, " s"),
            sustain: percent("Sustain", d.sustain, 1.0),
            release: skewed("Release", d.release, 0.0050, 10.00, " s"),
            velocity: percent("Velocity", d.velocity, 1.0),
            lfo_rate: skewed("LFO Rate", d.lfo_rate, 0.0200, 20.00, " Hz"),
            lfo_pitch: skewed("LFO to Pitch", d.lfo_pitch, 0.0000, 12.00, " st"),
            lfo_filter: percent("LFO to Filter", d.lfo_filter, 1.0),
            lfo_width: percent("LFO to Width", d.lfo_width, 1.0),
            play: EnumParam::new("Play Mode", Mode::Poly),
            glide: skewed("Glide", d.glide, 0.0000, 2.00, " s"),
            arp: EnumParam::new("Arpeggiator", Arpeggio::Off),
            tempo: linear("Tempo", d.tempo, 40.00, 220.00, " BPM"),
            octaves: IntParam::new(
                "Arp Octaves",
                d.octaves as i32,
                IntRange::Linear { min: 1, max: 4 },
            ),
            drift: percent("Analogue Drift", d.drift, 1.0),
            chorus: percent("Chorus", d.chorus, 1.0),
            echo: percent("Echo", d.echo, 1.0),
            echo_time: skewed("Echo Time", d.echo_time, 0.0200, 1.50, " s"),
            room: percent("Room", d.room, 1.0),
            spread: percent("Stereo Spread", d.spread, 1.0),
        }
    }
}

fn settings(p: &SynthParams) -> Settings {
    Settings {
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        wave_a: match p.wave_a.value() {
            Shape::Saw => Wave::Saw,
            Shape::Pulse => Wave::Pulse,
            Shape::Triangle => Wave::Triangle,
            Shape::Sine => Wave::Sine,
        },
        wave_b: match p.wave_b.value() {
            Shape::Saw => Wave::Saw,
            Shape::Pulse => Wave::Pulse,
            Shape::Triangle => Wave::Triangle,
            Shape::Sine => Wave::Sine,
        },
        mix: p.mix.value(),
        interval: p.interval.value(),
        fine: p.fine.value(),
        width: p.width.value(),
        sync: p.sync.value(),
        fm: p.fm.value(),
        sub: p.sub.value(),
        noise: p.noise.value(),
        unison: p.unison.value() as u8,
        detune: p.detune.value(),
        filter: match p.filter.value() {
            Kind::Low24 => Filter::Low24,
            Kind::Low12 => Filter::Low12,
            Kind::Band => Filter::Band,
            Kind::High => Filter::High,
        },
        cutoff: p.cutoff.value(),
        resonance: p.resonance.value(),
        drive: p.drive.value(),
        filter_env: p.filter_env.value(),
        track: p.track.value(),
        filter_attack: p.filter_attack.value(),
        filter_decay: p.filter_decay.value(),
        filter_sustain: p.filter_sustain.value(),
        filter_release: p.filter_release.value(),
        attack: p.attack.value(),
        decay: p.decay.value(),
        sustain: p.sustain.value(),
        release: p.release.value(),
        velocity: p.velocity.value(),
        lfo_rate: p.lfo_rate.value(),
        lfo_pitch: p.lfo_pitch.value(),
        lfo_filter: p.lfo_filter.value(),
        lfo_width: p.lfo_width.value(),
        play: match p.play.value() {
            Mode::Poly => Play::Poly,
            Mode::Mono => Play::Mono,
            Mode::Legato => Play::Legato,
        },
        glide: p.glide.value(),
        arp: match p.arp.value() {
            Arpeggio::Off => Arp::Off,
            Arpeggio::Up => Arp::Up,
            Arpeggio::Down => Arp::Down,
            Arpeggio::UpDown => Arp::UpDown,
            Arpeggio::Random => Arp::Random,
        },
        tempo: p.tempo.value(),
        octaves: p.octaves.value() as u8,
        drift: p.drift.value(),
        chorus: p.chorus.value(),
        echo: p.echo.value(),
        echo_time: p.echo_time.value(),
        room: p.room.value(),
        spread: p.spread.value(),
    }
}

pub struct Synth(Engine);

impl Instrument for Synth {
    type Settings = SynthParams;

    const NAME: &'static str = "ZestKeys Synth";
    const DESCRIPTION: &'static str = "Virtual analogue polyphonic synthesizer";
    const CLAP_ID: &'static str = "zestkeys.synth";
    const VST3_ID: [u8; 16] = *b"ZestKeysSynth001";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Analogue Poly",
            values: &[],
        },
        Preset {
            name: "Fat Unison Lead",
            values: &[
                ("unison", 7.0),
                ("detune", 0.45),
                ("play", 2.0),
                ("glide", 0.08),
                ("cutoff", 4200.0),
                ("filter_env", 18.0),
                ("echo", 0.25),
                ("sub", 0.35),
            ],
        },
        Preset {
            name: "Acid Bass",
            values: &[
                ("play", 2.0),
                ("glide", 0.05),
                ("wave_b", 1.0),
                ("mix", 0.0),
                ("cutoff", 260.0),
                ("resonance", 0.88),
                ("drive", 0.6),
                ("filter_env", 42.0),
                ("filter_decay", 0.22),
                ("filter_sustain", 0.0),
                ("sustain", 0.7),
                ("release", 0.08),
                ("chorus", 0.0),
                ("sub", 0.0),
            ],
        },
        Preset {
            name: "Deep Sub Bass",
            values: &[
                ("play", 1.0),
                ("wave_a", 2.0),
                ("wave_b", 3.0),
                ("interval", -12.0),
                ("sub", 0.6),
                ("cutoff", 600.0),
                ("filter_env", 12.0),
                ("chorus", 0.0),
                ("echo", 0.0),
                ("room", 0.0),
                ("spread", 0.1),
            ],
        },
        Preset {
            name: "Brass Section",
            values: &[
                ("unison", 3.0),
                ("detune", 0.2),
                ("attack", 0.04),
                ("filter_attack", 0.09),
                ("filter_decay", 1.2),
                ("filter_sustain", 0.6),
                ("cutoff", 700.0),
                ("filter_env", 34.0),
                ("release", 0.25),
            ],
        },
        Preset {
            name: "Super Saw",
            values: &[
                ("unison", 7.0),
                ("detune", 0.62),
                ("cutoff", 9000.0),
                ("filter_env", 8.0),
                ("sub", 0.1),
                ("room", 0.3),
                ("chorus", 0.35),
                ("release", 0.5),
                ("velocity", 0.2),
            ],
        },
        Preset {
            name: "Pluck",
            values: &[
                ("cutoff", 500.0),
                ("filter_env", 46.0),
                ("filter_decay", 0.18),
                ("filter_sustain", 0.0),
                ("sustain", 0.0),
                ("decay", 0.5),
                ("release", 0.35),
                ("echo", 0.3),
                ("room", 0.25),
                ("wave_b", 1.0),
            ],
        },
        Preset {
            name: "Sync Scream",
            values: &[
                ("sync", 1.0),
                ("interval", 7.0),
                ("mix", 0.85),
                ("filter_env", 30.0),
                ("cutoff", 5000.0),
                ("filter_decay", 1.1),
                ("play", 2.0),
                ("glide", 0.04),
                ("drive", 0.5),
                ("echo", 0.2),
            ],
        },
        Preset {
            name: "Electric Bells",
            values: &[
                ("wave_a", 3.0),
                ("wave_b", 3.0),
                ("mix", 0.55),
                ("interval", 19.0),
                ("fm", 0.6),
                ("cutoff", 9000.0),
                ("filter_env", 0.0),
                ("sustain", 0.0),
                ("decay", 2.2),
                ("release", 1.6),
                ("sub", 0.0),
                ("room", 0.35),
            ],
        },
        Preset {
            name: "Night Drive Arp",
            values: &[
                ("arp", 3.0),
                ("octaves", 2.0),
                ("tempo", 118.0),
                ("cutoff", 700.0),
                ("filter_env", 30.0),
                ("filter_decay", 0.2),
                ("filter_sustain", 0.1),
                ("sustain", 0.3),
                ("decay", 0.25),
                ("release", 0.15),
                ("echo", 0.35),
                ("echo_time", 0.381),
                ("wave_b", 1.0),
                ("resonance", 0.45),
            ],
        },
        Preset {
            name: "Hollow Organ",
            values: &[
                ("wave_a", 1.0),
                ("wave_b", 2.0),
                ("interval", 12.0),
                ("width", 0.5),
                ("cutoff", 2600.0),
                ("filter_env", 0.0),
                ("attack", 0.01),
                ("sustain", 1.0),
                ("release", 0.08),
                ("chorus", 0.7),
                ("velocity", 0.1),
            ],
        },
        Preset {
            name: "Sweeping Strings",
            values: &[
                ("unison", 5.0),
                ("detune", 0.35),
                ("attack", 0.5),
                ("release", 1.2),
                ("cutoff", 1500.0),
                ("filter_env", 16.0),
                ("filter_attack", 1.2),
                ("filter_sustain", 0.8),
                ("chorus", 0.6),
                ("room", 0.4),
                ("lfo_filter", 0.08),
                ("lfo_rate", 0.3),
            ],
        },
        Preset {
            name: "Velvet Sequence",
            values: &[
                ("wave_b", 1.0),
                ("mix", 0.42),
                ("fine", 9.0),
                ("width", 0.42),
                ("cutoff", 1250.0),
                ("resonance", 0.22),
                ("drive", 0.38),
                ("filter_env", 30.0),
                ("filter_decay", 0.26),
                ("filter_sustain", 0.2),
                ("filter_release", 0.12),
                ("decay", 0.5),
                ("sustain", 0.4),
                ("release", 0.09),
                ("velocity", 0.3),
                ("sub", 0.05),
                ("chorus", 0.35),
                ("echo", 0.0),
                ("room", 0.18),
                ("track", 0.45),
                ("gain", 6.0),
            ],
        },
        Preset {
            name: "Velvet Strings",
            values: &[
                ("unison", 3.0),
                ("detune", 0.3),
                ("fine", 8.0),
                ("attack", 0.09),
                ("release", 0.45),
                ("cutoff", 2600.0),
                ("filter_env", 10.0),
                ("filter_attack", 0.12),
                ("filter_sustain", 0.7),
                ("sustain", 0.95),
                ("resonance", 0.1),
                ("sub", 0.0),
                ("velocity", 0.2),
                ("chorus", 0.6),
                ("room", 0.4),
                ("echo", 0.05),
                ("gain", 1.1),
            ],
        },
        Preset {
            name: "Detective Lead",
            values: &[
                ("fine", 9.0),
                ("mix", 0.5),
                ("cutoff", 2300.0),
                ("resonance", 0.16),
                ("drive", 0.3),
                ("filter_env", 30.0),
                ("filter_decay", 0.3),
                ("filter_sustain", 0.3),
                ("filter_release", 0.2),
                ("decay", 0.7),
                ("sustain", 0.62),
                ("release", 0.16),
                ("velocity", 0.3),
                ("sub", 0.08),
                ("chorus", 0.22),
                ("echo", 0.13),
                ("echo_time", 0.26),
                ("room", 0.22),
                ("drift", 0.35),
                ("gain", 2.8),
            ],
        },
        Preset {
            name: "Detective Bass",
            values: &[
                ("play", 1.0),
                ("wave_b", 1.0),
                ("interval", 0.0),
                ("fine", 4.0),
                ("width", 0.5),
                ("cutoff", 620.0),
                ("resonance", 0.3),
                ("drive", 0.5),
                ("filter_env", 32.0),
                ("filter_decay", 0.17),
                ("filter_sustain", 0.08),
                ("filter_release", 0.08),
                ("decay", 0.4),
                ("sustain", 0.55),
                ("release", 0.07),
                ("sub", 0.35),
                ("chorus", 0.0),
                ("echo", 0.0),
                ("room", 0.05),
                ("spread", 0.1),
                ("velocity", 0.35),
                ("gain", 5.2),
            ],
        },
        Preset {
            name: "Detective Mallets",
            values: &[
                ("wave_a", 3.0),
                ("wave_b", 3.0),
                ("mix", 1.0),
                ("interval", 0.0),
                ("fine", 0.0),
                ("fm", 0.42),
                ("cutoff", 2200.0),
                ("resonance", 0.0),
                ("drive", 0.1),
                ("filter_env", 28.0),
                ("filter_decay", 0.12),
                ("filter_sustain", 0.0),
                ("attack", 0.001),
                ("decay", 0.42),
                ("sustain", 0.0),
                ("release", 0.3),
                ("sub", 0.0),
                ("chorus", 0.15),
                ("echo", 0.14),
                ("echo_time", 0.26),
                ("room", 0.25),
                ("drift", 0.05),
                ("gain", 4.7),
            ],
        },
        Preset {
            name: "Arena Chords",
            values: &[
                ("unison", 2.0),
                ("detune", 0.32),
                ("fine", 11.0),
                ("filter", 1.0),
                ("cutoff", 6000.0),
                ("resonance", 0.08),
                ("drive", 0.2),
                ("filter_env", 16.0),
                ("filter_decay", 0.9),
                ("filter_sustain", 0.55),
                ("decay", 1.2),
                ("sustain", 0.9),
                ("release", 0.2),
                ("velocity", 0.15),
                ("sub", 0.0),
                ("spread", 0.6),
                ("chorus", 0.2),
                ("echo", 0.06),
                ("echo_time", 0.12),
                ("room", 0.3),
                ("drift", 0.5),
                ("gain", -0.0),
            ],
        },
        Preset {
            name: "Stadium Fanfare",
            values: &[
                ("unison", 3.0),
                ("detune", 0.3),
                ("fine", 12.0),
                ("attack", 0.018),
                ("cutoff", 2100.0),
                ("resonance", 0.12),
                ("drive", 0.3),
                ("filter_env", 32.0),
                ("filter_attack", 0.05),
                ("filter_decay", 1.1),
                ("filter_sustain", 0.5),
                ("filter_release", 0.4),
                ("sustain", 0.92),
                ("release", 0.38),
                ("velocity", 0.25),
                ("sub", 0.1),
                ("spread", 0.85),
                ("chorus", 0.4),
                ("echo", 0.12),
                ("echo_time", 0.25),
                ("room", 0.5),
                ("drift", 0.35),
                ("gain", 0.4),
            ],
        },
        Preset {
            name: "Factory Sequence",
            values: &[
                ("play", 1.0),
                ("wave_a", 1.0),
                ("wave_b", 0.0),
                ("width", 0.36),
                ("fine", 5.0),
                ("mix", 0.4),
                ("cutoff", 800.0),
                ("resonance", 0.34),
                ("drive", 0.55),
                ("filter_env", 34.0),
                ("filter_decay", 0.12),
                ("filter_sustain", 0.05),
                ("filter_release", 0.06),
                ("decay", 0.22),
                ("sustain", 0.4),
                ("release", 0.05),
                ("sub", 0.2),
                ("chorus", 0.0),
                ("echo", 0.0),
                ("room", 0.06),
                ("spread", 0.1),
                ("velocity", 0.25),
                ("gain", 8.1),
            ],
        },
        Preset {
            name: "Nordic Hook",
            values: &[
                ("wave_a", 1.0),
                ("width", 0.4),
                ("interval", 12.0),
                ("mix", 0.36),
                ("fine", 5.0),
                ("cutoff", 4500.0),
                ("resonance", 0.14),
                ("drive", 0.15),
                ("filter_env", 20.0),
                ("filter_decay", 0.25),
                ("filter_sustain", 0.35),
                ("attack", 0.003),
                ("decay", 0.45),
                ("sustain", 0.5),
                ("release", 0.2),
                ("velocity", 0.2),
                ("sub", 0.12),
                ("lfo_width", 0.15),
                ("lfo_rate", 0.7),
                ("chorus", 0.55),
                ("echo", 0.12),
                ("echo_time", 0.27),
                ("room", 0.3),
                ("gain", 0.7),
            ],
        },
        Preset {
            name: "Ballad Tines",
            values: &[
                ("wave_a", 3.0),
                ("wave_b", 3.0),
                ("mix", 0.8),
                ("interval", 0.0),
                ("fine", 0.0),
                ("fm", 0.5),
                ("cutoff", 3000.0),
                ("resonance", 0.0),
                ("drive", 0.12),
                ("filter_env", 34.0),
                ("filter_decay", 0.7),
                ("filter_sustain", 0.1),
                ("track", 0.7),
                ("attack", 0.002),
                ("decay", 3.2),
                ("sustain", 0.0),
                ("release", 0.5),
                ("velocity", 0.7),
                ("sub", 0.0),
                ("chorus", 0.4),
                ("echo", 0.0),
                ("room", 0.35),
                ("drift", 0.05),
                ("gain", 2.4),
            ],
        },
        Preset {
            name: "Digital Slap",
            values: &[
                ("wave_a", 3.0),
                ("wave_b", 3.0),
                ("mix", 1.0),
                ("interval", 0.0),
                ("fine", 0.0),
                ("fm", 0.8),
                ("cutoff", 1100.0),
                ("resonance", 0.15),
                ("drive", 0.4),
                ("filter_env", 36.0),
                ("filter_decay", 0.14),
                ("filter_sustain", 0.12),
                ("filter_release", 0.1),
                ("attack", 0.001),
                ("decay", 1.1),
                ("sustain", 0.25),
                ("release", 0.08),
                ("velocity", 0.6),
                ("sub", 0.12),
                ("chorus", 0.12),
                ("echo", 0.0),
                ("room", 0.06),
                ("spread", 0.2),
                ("drift", 0.05),
                ("gain", 8.1),
            ],
        },
        Preset {
            name: "Rain City Brass",
            values: &[
                ("unison", 2.0),
                ("detune", 0.35),
                ("fine", 10.0),
                ("attack", 0.11),
                ("cutoff", 420.0),
                ("resonance", 0.18),
                ("drive", 0.3),
                ("filter_env", 38.0),
                ("filter_attack", 0.38),
                ("filter_decay", 1.8),
                ("filter_sustain", 0.55),
                ("filter_release", 1.6),
                ("sustain", 0.9),
                ("release", 1.7),
                ("velocity", 0.5),
                ("sub", 0.15),
                ("lfo_rate", 5.2),
                ("lfo_pitch", 0.07),
                ("chorus", 0.4),
                ("echo", 0.2),
                ("echo_time", 0.42),
                ("room", 0.8),
                ("glide", 0.05),
                ("drift", 0.6),
                ("gain", 0.2),
            ],
        },
        Preset {
            name: "Minneapolis Brass",
            values: &[
                ("filter", 1.0),
                ("fine", 14.0),
                ("interval", 12.0),
                ("mix", 0.4),
                ("attack", 0.006),
                ("cutoff", 1700.0),
                ("resonance", 0.2),
                ("drive", 0.35),
                ("filter_env", 26.0),
                ("filter_attack", 0.012),
                ("filter_decay", 0.35),
                ("filter_sustain", 0.45),
                ("filter_release", 0.12),
                ("sustain", 0.85),
                ("release", 0.12),
                ("velocity", 0.2),
                ("sub", 0.2),
                ("unison", 2.0),
                ("detune", 0.2),
                ("chorus", 0.15),
                ("echo", 0.0),
                ("room", 0.2),
                ("gain", 1.4),
            ],
        },
        Preset {
            name: "Neon Chase",
            values: &[
                ("arp", 1.0),
                ("octaves", 2.0),
                ("tempo", 126.0),
                ("wave_b", 1.0),
                ("fine", 4.0),
                ("cutoff", 650.0),
                ("resonance", 0.42),
                ("drive", 0.45),
                ("filter_env", 36.0),
                ("filter_decay", 0.13),
                ("filter_sustain", 0.05),
                ("decay", 0.2),
                ("sustain", 0.25),
                ("release", 0.07),
                ("velocity", 0.2),
                ("sub", 0.35),
                ("chorus", 0.1),
                ("echo", 0.42),
                ("echo_time", 0.119),
                ("room", 0.12),
                ("gain", 3.9),
            ],
        },
        Preset {
            name: "Chorus Strings",
            values: &[
                ("wave_b", 1.0),
                ("mix", 0.5),
                ("fine", 3.0),
                ("width", 0.5),
                ("lfo_width", 0.6),
                ("lfo_rate", 0.55),
                ("attack", 0.28),
                ("release", 0.9),
                ("cutoff", 3400.0),
                ("filter", 0.0),
                ("filter_env", 4.0),
                ("filter_sustain", 0.8),
                ("resonance", 0.05),
                ("drive", 0.1),
                ("sustain", 1.0),
                ("velocity", 0.1),
                ("sub", 0.25),
                ("chorus", 1.0),
                ("echo", 0.0),
                ("room", 0.3),
                ("gain", -4.1),
            ],
        },
        Preset {
            name: "Sampler Stab",
            values: &[
                ("unison", 5.0),
                ("detune", 0.42),
                ("interval", 12.0),
                ("mix", 0.45),
                ("fine", 14.0),
                ("noise", 0.12),
                ("attack", 0.002),
                ("cutoff", 2200.0),
                ("resonance", 0.05),
                ("drive", 0.5),
                ("filter_env", 24.0),
                ("filter_decay", 0.22),
                ("filter_sustain", 0.0),
                ("decay", 0.42),
                ("sustain", 0.0),
                ("release", 0.22),
                ("velocity", 0.3),
                ("sub", 0.6),
                ("spread", 0.8),
                ("chorus", 0.15),
                ("echo", 0.0),
                ("room", 0.6),
                ("gain", 5.9),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Synth",
            accent: [0.95, 0.42, 0.62],
            scene: Scene::Scope,
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![
                Page {
                    title: "Sound",
                    sections: vec![
                        Section {
                            title: "Oscillators",
                            columns: 6,
                            controls: vec![
                                Choice("wave_a", "Osc 1"),
                                Choice("wave_b", "Osc 2"),
                                Knob("mix", "Mix"),
                                Knob("interval", "Interval"),
                                Knob("fine", "Fine"),
                                Knob("width", "Pulse width"),
                            ],
                        },
                        Section {
                            title: "Extras",
                            columns: 4,
                            controls: vec![
                                Switch("sync", "Sync"),
                                Knob("fm", "Cross mod"),
                                Knob("sub", "Sub"),
                                Knob("noise", "Noise"),
                            ],
                        },
                        Section {
                            title: "Unison",
                            columns: 3,
                            controls: vec![
                                Knob("unison", "Voices"),
                                Knob("detune", "Detune"),
                                Knob("spread", "Spread"),
                            ],
                        },
                        Section {
                            title: "Filter",
                            columns: 6,
                            controls: vec![
                                Choice("filter", "Type"),
                                Knob("cutoff", "Cutoff"),
                                Knob("resonance", "Resonance"),
                                Knob("drive", "Drive"),
                                Knob("filter_env", "Envelope"),
                                Knob("track", "Key follow"),
                            ],
                        },
                        Section {
                            title: "Loudness",
                            columns: 5,
                            controls: vec![
                                Knob("attack", "Attack"),
                                Knob("decay", "Decay"),
                                Knob("sustain", "Sustain"),
                                Knob("release", "Release"),
                                Knob("velocity", "Velocity"),
                            ],
                        },
                        Section {
                            title: "Filter envelope",
                            columns: 4,
                            controls: vec![
                                Knob("filter_attack", "Attack"),
                                Knob("filter_decay", "Decay"),
                                Knob("filter_sustain", "Sustain"),
                                Knob("filter_release", "Release"),
                            ],
                        },
                        Section {
                            title: "Output",
                            columns: 2,
                            controls: vec![Knob("tuning", "Pitch"), Knob("gain", "Volume")],
                        },
                    ],
                },
                Page {
                    title: "Movement",
                    sections: vec![
                        Section {
                            title: "LFO",
                            columns: 4,
                            controls: vec![
                                Knob("lfo_rate", "Rate"),
                                Knob("lfo_pitch", "To pitch"),
                                Knob("lfo_filter", "To filter"),
                                Knob("lfo_width", "To width"),
                            ],
                        },
                        Section {
                            title: "Playing",
                            columns: 3,
                            controls: vec![
                                Choice("play", "Mode"),
                                Knob("glide", "Glide"),
                                Knob("drift", "Drift"),
                            ],
                        },
                        Section {
                            title: "Arpeggiator",
                            columns: 3,
                            controls: vec![
                                Choice("arp", "Pattern"),
                                Knob("tempo", "Tempo"),
                                Knob("octaves", "Octaves"),
                            ],
                        },
                        Section {
                            title: "Effects",
                            columns: 4,
                            controls: vec![
                                Knob("chorus", "Chorus"),
                                Knob("echo", "Echo"),
                                Knob("echo_time", "Echo time"),
                                Knob("room", "Room"),
                            ],
                        },
                    ],
                },
            ],
        }
    }

    fn create(sample_rate: f32, params: &SynthParams) -> Self {
        Synth(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &SynthParams) {
        self.0.set(settings(params));
    }

    fn reset(&mut self) {
        self.0.reset();
    }

    fn note_on(&mut self, _channel: u8, key: u8, velocity: f32) {
        self.0.note_on(key, velocity);
    }

    fn note_off(&mut self, _channel: u8, key: u8) {
        self.0.note_off(key);
    }

    fn control(&mut self, _channel: u8, cc: u8, value: f32) {
        match cc {
            1 => self.0.mod_wheel(value),
            64 => self.0.sustain_pedal(value),
            120 => self.0.reset(),
            123 => self.0.all_notes_off(),
            _ => {}
        }
    }

    fn bend(&mut self, _channel: u8, value: f32) {
        self.0.pitch_bend(value);
    }

    fn pressure(&mut self, _channel: u8, _key: Option<u8>, value: f32) {
        self.0.aftertouch(value);
    }

    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.0.render(left, right);
    }

    fn glow(&self, _manual: usize, _key: u8) -> f32 {
        0.0
    }

    fn voices(&self) -> usize {
        self.0.active()
    }

    fn traces(&self) -> &[[f32; TRACE]] {
        self.0.traces()
    }
}

pub type ZestSynth = Shell<Synth>;

nice_export_clap!(ZestSynth);
nice_export_vst3!(ZestSynth);
