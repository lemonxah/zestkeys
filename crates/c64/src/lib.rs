use zestkeys_engine::sid::{
    Chip, Chord, Engine, FIRST_KEY, Filter, LAST_KEY, Play, Settings, Wave,
};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell, TRACE};

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    #[id = "mos6581"]
    #[name = "6581 (1982)"]
    Mos6581,
    #[id = "mos8580"]
    #[name = "8580 (1987)"]
    Mos8580,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[id = "poly"]
    #[name = "Poly"]
    Poly,
    #[id = "arpeggio"]
    #[name = "Arpeggio"]
    Arpeggio,
    #[id = "solo"]
    #[name = "Solo"]
    Solo,
    #[id = "stack"]
    #[name = "Stack 3"]
    Stack,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    #[id = "pulse"]
    #[name = "Pulse"]
    Pulse,
    #[id = "triangle"]
    #[name = "Triangle"]
    Triangle,
    #[id = "saw"]
    #[name = "Saw"]
    Saw,
    #[id = "noise"]
    #[name = "Noise"]
    Noise,
    #[id = "trianglesaw"]
    #[name = "Tri + Saw"]
    TriangleSaw,
    #[id = "trianglepulse"]
    #[name = "Tri + Pulse"]
    TrianglePulse,
    #[id = "sawpulse"]
    #[name = "Saw + Pulse"]
    SawPulse,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Harmony {
    #[id = "off"]
    #[name = "Off"]
    Off,
    #[id = "octave"]
    #[name = "Octave"]
    Octave,
    #[id = "fifth"]
    #[name = "Fifth"]
    Fifth,
    #[id = "major"]
    #[name = "Major"]
    Major,
    #[id = "minor"]
    #[name = "Minor"]
    Minor,
    #[id = "seventh"]
    #[name = "Seventh"]
    Seventh,
    #[id = "diminished"]
    #[name = "Diminished"]
    Diminished,
    #[id = "wide"]
    #[name = "Wide"]
    Wide,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    #[id = "off"]
    #[name = "Off"]
    Off,
    #[id = "low"]
    #[name = "Low pass"]
    Low,
    #[id = "band"]
    #[name = "Band pass"]
    Band,
    #[id = "high"]
    #[name = "High pass"]
    High,
    #[id = "notch"]
    #[name = "Notch"]
    Notch,
}

#[derive(Params)]
pub struct C64Params {
    #[id = "gain"]
    gain: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "chip"]
    chip: EnumParam<Model>,
    #[id = "chips"]
    chips: IntParam,
    #[id = "play"]
    play: EnumParam<Mode>,
    #[id = "wave"]
    wave: EnumParam<Shape>,
    #[id = "width"]
    width: FloatParam,
    #[id = "sweep"]
    sweep: FloatParam,
    #[id = "sweep_rate"]
    sweep_rate: FloatParam,
    #[id = "sync"]
    sync: BoolParam,
    #[id = "ring"]
    ring: BoolParam,
    #[id = "ratio"]
    ratio: FloatParam,
    #[id = "detune"]
    detune: FloatParam,
    #[id = "attack"]
    attack: IntParam,
    #[id = "decay"]
    decay: IntParam,
    #[id = "sustain"]
    sustain: IntParam,
    #[id = "release"]
    release: IntParam,
    #[id = "bug"]
    bug: BoolParam,
    #[id = "velocity"]
    velocity: FloatParam,
    #[id = "chord"]
    chord: EnumParam<Harmony>,
    #[id = "chord_speed"]
    chord_speed: IntParam,
    #[id = "frames"]
    frames: IntParam,
    #[id = "tick"]
    tick: IntParam,
    #[id = "slide"]
    slide: FloatParam,
    #[id = "slide_time"]
    slide_time: IntParam,
    #[id = "vibrato"]
    vibrato: FloatParam,
    #[id = "vibrato_rate"]
    vibrato_rate: FloatParam,
    #[id = "vibrato_delay"]
    vibrato_delay: FloatParam,
    #[id = "glide"]
    glide: FloatParam,
    #[id = "filter"]
    filter: EnumParam<Kind>,
    #[id = "cutoff"]
    cutoff: FloatParam,
    #[id = "resonance"]
    resonance: IntParam,
    #[id = "drive"]
    drive: FloatParam,
    #[id = "filter_env"]
    filter_env: FloatParam,
    #[id = "filter_decay"]
    filter_decay: FloatParam,
    #[id = "filter_lfo"]
    filter_lfo: FloatParam,
    #[id = "filter_rate"]
    filter_rate: FloatParam,
    #[id = "spread"]
    spread: FloatParam,
    #[id = "echo"]
    echo: FloatParam,
    #[id = "echo_time"]
    echo_time: FloatParam,
}

impl Default for C64Params {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 415.00, 466.00, " Hz"),
            chip: EnumParam::new("Chip", Model::Mos6581),
            chips: IntParam::new("Chips", d.chips as i32, IntRange::Linear { min: 1, max: 4 }),
            play: EnumParam::new("Play Mode", Mode::Poly),
            wave: EnumParam::new("Waveform", Shape::Pulse),
            width: percent("Pulse Width", d.width, 1.0),
            sweep: percent("Width Sweep", d.sweep, 1.0),
            sweep_rate: skewed("Sweep Rate", d.sweep_rate, 0.0200, 12.00, " Hz"),
            sync: BoolParam::new("Hard Sync", d.sync),
            ring: BoolParam::new("Ring Modulation", d.ring),
            ratio: linear("Modulator Offset", d.ratio, -24.00, 36.00, " st"),
            detune: linear("Stack Detune", d.detune, 0.00, 50.00, " ct"),
            attack: IntParam::new(
                "Attack",
                d.attack as i32,
                IntRange::Linear { min: 0, max: 15 },
            ),
            decay: IntParam::new(
                "Decay",
                d.decay as i32,
                IntRange::Linear { min: 0, max: 15 },
            ),
            sustain: IntParam::new(
                "Sustain",
                d.sustain as i32,
                IntRange::Linear { min: 0, max: 15 },
            ),
            release: IntParam::new(
                "Release",
                d.release as i32,
                IntRange::Linear { min: 0, max: 15 },
            ),
            bug: BoolParam::new("Envelope Bug", d.bug),
            velocity: percent("Velocity", d.velocity, 1.0),
            chord: EnumParam::new("Chord", Harmony::Off),
            chord_speed: IntParam::new(
                "Chord Speed",
                d.chord_speed as i32,
                IntRange::Linear { min: 1, max: 12 },
            ),
            frames: IntParam::new(
                "Player Speed",
                d.frames as i32,
                IntRange::Linear { min: 1, max: 8 },
            ),
            tick: IntParam::new(
                "Noise Tick",
                d.tick as i32,
                IntRange::Linear { min: 0, max: 8 },
            ),
            slide: linear("Pitch Slide", d.slide, -48.00, 48.00, " st"),
            slide_time: IntParam::new(
                "Slide Time",
                d.slide_time as i32,
                IntRange::Linear { min: 1, max: 50 },
            ),
            vibrato: skewed("Vibrato", d.vibrato, 0.0000, 2.00, " st"),
            vibrato_rate: linear("Vibrato Rate", d.vibrato_rate, 1.00, 14.00, " Hz"),
            vibrato_delay: linear("Vibrato Delay", d.vibrato_delay, 0.00, 2.00, " s"),
            glide: skewed("Glide", d.glide, 0.0000, 1.00, " s"),
            filter: EnumParam::new("Filter", Kind::Off),
            cutoff: percent("Cutoff", d.cutoff, 1.0),
            resonance: IntParam::new(
                "Resonance",
                d.resonance as i32,
                IntRange::Linear { min: 0, max: 15 },
            ),
            drive: percent("Filter Drive", d.drive, 1.0),
            filter_env: linear("Filter Sweep", d.filter_env, -1.0, 1.0, ""),
            filter_decay: skewed("Sweep Time", d.filter_decay, 0.0200, 5.00, " s"),
            filter_lfo: percent("Filter Wobble", d.filter_lfo, 1.0),
            filter_rate: skewed("Wobble Rate", d.filter_rate, 0.0200, 16.00, " Hz"),
            spread: percent("Stereo Spread", d.spread, 1.0),
            echo: percent("Echo", d.echo, 1.0),
            echo_time: skewed("Echo Time", d.echo_time, 0.0200, 1.20, " s"),
        }
    }
}

fn settings(p: &C64Params) -> Settings {
    Settings {
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        chip: match p.chip.value() {
            Model::Mos6581 => Chip::Mos6581,
            Model::Mos8580 => Chip::Mos8580,
        },
        chips: p.chips.value() as u8,
        play: match p.play.value() {
            Mode::Poly => Play::Poly,
            Mode::Arpeggio => Play::Arpeggio,
            Mode::Solo => Play::Solo,
            Mode::Stack => Play::Stack,
        },
        wave: match p.wave.value() {
            Shape::Pulse => Wave::Pulse,
            Shape::Triangle => Wave::Triangle,
            Shape::Saw => Wave::Saw,
            Shape::Noise => Wave::Noise,
            Shape::TriangleSaw => Wave::TriangleSaw,
            Shape::TrianglePulse => Wave::TrianglePulse,
            Shape::SawPulse => Wave::SawPulse,
        },
        width: p.width.value(),
        sweep: p.sweep.value(),
        sweep_rate: p.sweep_rate.value(),
        sync: p.sync.value(),
        ring: p.ring.value(),
        ratio: p.ratio.value(),
        detune: p.detune.value(),
        attack: p.attack.value() as u8,
        decay: p.decay.value() as u8,
        sustain: p.sustain.value() as u8,
        release: p.release.value() as u8,
        bug: p.bug.value(),
        velocity: p.velocity.value(),
        chord: match p.chord.value() {
            Harmony::Off => Chord::Off,
            Harmony::Octave => Chord::Octave,
            Harmony::Fifth => Chord::Fifth,
            Harmony::Major => Chord::Major,
            Harmony::Minor => Chord::Minor,
            Harmony::Seventh => Chord::Seventh,
            Harmony::Diminished => Chord::Diminished,
            Harmony::Wide => Chord::Wide,
        },
        chord_speed: p.chord_speed.value() as u8,
        frames: p.frames.value() as u8,
        tick: p.tick.value() as u8,
        slide: p.slide.value(),
        slide_time: p.slide_time.value() as u8,
        vibrato: p.vibrato.value(),
        vibrato_rate: p.vibrato_rate.value(),
        vibrato_delay: p.vibrato_delay.value(),
        glide: p.glide.value(),
        filter: match p.filter.value() {
            Kind::Off => Filter::Off,
            Kind::Low => Filter::Low,
            Kind::Band => Filter::Band,
            Kind::High => Filter::High,
            Kind::Notch => Filter::Notch,
        },
        cutoff: p.cutoff.value(),
        resonance: p.resonance.value() as u8,
        drive: p.drive.value(),
        filter_env: p.filter_env.value(),
        filter_decay: p.filter_decay.value(),
        filter_lfo: p.filter_lfo.value(),
        filter_rate: p.filter_rate.value(),
        spread: p.spread.value(),
        echo: p.echo.value(),
        echo_time: p.echo_time.value(),
    }
}

pub struct C64(Engine);

impl Instrument for C64 {
    type Settings = C64Params;

    const NAME: &'static str = "ZestKeys C64";
    const DESCRIPTION: &'static str =
        "Three-voice sound chip instrument with cycle-level emulation";
    const ABOUT: &'static str = "SID sound chip";
    const CLAP_ID: &'static str = "zestkeys.c64";
    const VST3_ID: [u8; 16] = *b"ZestKeysC64Sid01";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Classic Pulse",
            values: &[],
        },
        Preset {
            name: "Arcade Arpeggio",
            values: &[
                ("play", 1.0),
                ("width", 0.3),
                ("sweep", 0.4),
                ("attack", 0.0),
                ("decay", 8.0),
                ("sustain", 10.0),
                ("release", 6.0),
                ("echo", 0.25),
                ("vibrato", 0.0),
                ("gain", 2.0),
            ],
        },
        Preset {
            name: "One Finger Major",
            values: &[
                ("chord", 3.0),
                ("width", 0.5),
                ("sweep", 0.6),
                ("sweep_rate", 1.5),
                ("attack", 0.0),
                ("sustain", 11.0),
                ("echo", 0.2),
                ("vibrato", 0.0),
                ("gain", -1.7),
            ],
        },
        Preset {
            name: "One Finger Minor",
            values: &[
                ("chord", 4.0),
                ("width", 0.5),
                ("sweep", 0.6),
                ("sweep_rate", 1.5),
                ("attack", 0.0),
                ("sustain", 11.0),
                ("echo", 0.2),
                ("vibrato", 0.0),
                ("gain", -2.0),
            ],
        },
        Preset {
            name: "Growling Bass",
            values: &[
                ("play", 2.0),
                ("wave", 2.0),
                ("filter", 1.0),
                ("cutoff", 0.42),
                ("resonance", 13.0),
                ("drive", 0.75),
                ("filter_env", 0.3),
                ("filter_decay", 0.18),
                ("attack", 0.0),
                ("decay", 9.0),
                ("sustain", 8.0),
                ("release", 4.0),
                ("vibrato", 0.0),
                ("tick", 1.0),
                ("echo", 0.0),
                ("gain", 5.9),
            ],
        },
        Preset {
            name: "Rubber Bass",
            values: &[
                ("play", 2.0),
                ("width", 0.2),
                ("sweep", 0.5),
                ("sweep_rate", 0.6),
                ("filter", 1.0),
                ("cutoff", 0.38),
                ("resonance", 10.0),
                ("drive", 0.5),
                ("filter_env", 0.25),
                ("slide", 12.0),
                ("slide_time", 2.0),
                ("vibrato", 0.0),
                ("echo", 0.0),
                ("attack", 0.0),
                ("gain", 3.9),
            ],
        },
        Preset {
            name: "Sync Lead",
            values: &[
                ("play", 2.0),
                ("sync", 1.0),
                ("wave", 2.0),
                ("ratio", 12.0),
                ("sweep", 0.6),
                ("sweep_rate", 0.5),
                ("sustain", 12.0),
                ("glide", 0.05),
                ("vibrato", 0.3),
                ("echo", 0.3),
                ("gain", 5.3),
            ],
        },
        Preset {
            name: "Ring Bells",
            values: &[
                ("wave", 1.0),
                ("ring", 1.0),
                ("ratio", 19.0),
                ("attack", 0.0),
                ("decay", 10.0),
                ("sustain", 0.0),
                ("release", 10.0),
                ("vibrato", 0.0),
                ("echo", 0.35),
                ("chips", 4.0),
                ("gain", 3.7),
            ],
        },
        Preset {
            name: "Loader Lead",
            values: &[
                ("play", 2.0),
                ("width", 0.15),
                ("sweep", 0.7),
                ("sweep_rate", 2.2),
                ("sustain", 12.0),
                ("vibrato", 0.35),
                ("vibrato_rate", 6.5),
                ("glide", 0.06),
                ("echo", 0.35),
                ("tick", 1.0),
                ("gain", 2.0),
            ],
        },
        Preset {
            name: "Stacked Monster",
            values: &[
                ("play", 3.0),
                ("chips", 4.0),
                ("wave", 2.0),
                ("detune", 14.0),
                ("filter", 1.0),
                ("cutoff", 0.62),
                ("resonance", 6.0),
                ("sustain", 12.0),
                ("release", 8.0),
                ("echo", 0.2),
                ("gain", -1.5),
            ],
        },
        Preset {
            name: "Tiny Flute",
            values: &[
                ("wave", 1.0),
                ("attack", 3.0),
                ("sustain", 13.0),
                ("release", 6.0),
                ("vibrato", 0.25),
                ("vibrato_delay", 0.3),
                ("echo", 0.3),
                ("gain", 1.2),
            ],
        },
        Preset {
            name: "PWM Strings",
            values: &[
                ("chips", 4.0),
                ("play", 3.0),
                ("detune", 9.0),
                ("width", 0.5),
                ("sweep", 0.8),
                ("sweep_rate", 0.35),
                ("attack", 9.0),
                ("decay", 0.0),
                ("sustain", 15.0),
                ("release", 10.0),
                ("filter", 1.0),
                ("cutoff", 0.6),
                ("resonance", 2.0),
                ("echo", 0.3),
                ("gain", -7.4),
            ],
        },
        Preset {
            name: "Chip Kick",
            values: &[
                ("wave", 1.0),
                ("slide", 42.0),
                ("slide_time", 7.0),
                ("tick", 1.0),
                ("attack", 0.0),
                ("decay", 8.0),
                ("sustain", 0.0),
                ("release", 6.0),
                ("frames", 2.0),
                ("vibrato", 0.0),
                ("echo", 0.0),
                ("velocity", 0.6),
                ("gain", 4.3),
            ],
        },
        Preset {
            name: "Chip Snare",
            values: &[
                ("wave", 3.0),
                ("slide", 18.0),
                ("slide_time", 4.0),
                ("attack", 0.0),
                ("decay", 8.0),
                ("sustain", 0.0),
                ("release", 7.0),
                ("vibrato", 0.0),
                ("echo", 0.0),
                ("velocity", 0.6),
                ("gain", 3.7),
            ],
        },
        Preset {
            name: "Laser",
            values: &[
                ("wave", 2.0),
                ("slide", 48.0),
                ("slide_time", 30.0),
                ("frames", 2.0),
                ("attack", 0.0),
                ("decay", 9.0),
                ("sustain", 0.0),
                ("release", 8.0),
                ("vibrato", 0.0),
                ("echo", 0.4),
                ("gain", 5.4),
            ],
        },
        Preset {
            name: "Dirty Combo",
            values: &[
                ("wave", 6.0),
                ("width", 0.4),
                ("sweep", 0.6),
                ("chip", 1.0),
                ("sustain", 12.0),
                ("echo", 0.2),
            ],
        },
        Preset {
            name: "Broken Envelope",
            values: &[
                ("bug", 1.0),
                ("attack", 0.0),
                ("decay", 6.0),
                ("sustain", 6.0),
                ("release", 3.0),
                ("width", 0.25),
                ("sweep", 0.3),
                ("gain", 1.2),
            ],
        },
        Preset {
            name: "Castle Harpsichord",
            values: &[
                ("width", 0.12),
                ("sweep", 0.15),
                ("attack", 0.0),
                ("decay", 9.0),
                ("sustain", 0.0),
                ("release", 8.0),
                ("vibrato", 0.0),
                ("echo", 0.25),
                ("echo_time", 0.18),
                ("gain", 3.5),
            ],
        },
        Preset {
            name: "Chiptune Drums Bass",
            values: &[
                ("play", 2.0),
                ("wave", 0.0),
                ("width", 0.5),
                ("sweep", 0.0),
                ("slide", 24.0),
                ("slide_time", 3.0),
                ("tick", 2.0),
                ("attack", 0.0),
                ("decay", 8.0),
                ("sustain", 9.0),
                ("release", 5.0),
                ("vibrato", 0.0),
                ("echo", 0.0),
                ("filter", 1.0),
                ("cutoff", 0.5),
                ("resonance", 6.0),
                ("gain", 5.8),
            ],
        },
        Preset {
            name: "Title Screen",
            values: &[
                ("play", 3.0),
                ("chord", 0.0),
                ("detune", 14.0),
                ("wave", 2.0),
                ("filter", 1.0),
                ("cutoff", 0.55),
                ("resonance", 9.0),
                ("filter_lfo", 0.4),
                ("filter_rate", 0.15),
                ("attack", 6.0),
                ("decay", 10.0),
                ("sustain", 12.0),
                ("release", 10.0),
                ("echo", 0.4),
                ("spread", 1.0),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "C64",
            accent: [0.60, 0.54, 0.92],
            scene: Scene::Screen,
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![
                Page {
                    title: "Voice",
                    sections: vec![
                        Section {
                            title: "Chip",
                            columns: 4,
                            controls: vec![
                                Choice("chip", "Chip"),
                                Knob("chips", "Chips"),
                                Choice("play", "Play"),
                                Knob("detune", "Stack detune"),
                            ],
                        },
                        Section {
                            title: "Waveform",
                            columns: 4,
                            controls: vec![
                                Choice("wave", "Wave"),
                                Knob("width", "Width"),
                                Knob("sweep", "Width sweep"),
                                Knob("sweep_rate", "Sweep rate"),
                            ],
                        },
                        Section {
                            title: "Modulation",
                            columns: 3,
                            controls: vec![
                                Switch("sync", "Hard sync"),
                                Switch("ring", "Ring mod"),
                                Knob("ratio", "Offset"),
                            ],
                        },
                        Section {
                            title: "Envelope",
                            columns: 6,
                            controls: vec![
                                Knob("attack", "Attack"),
                                Knob("decay", "Decay"),
                                Knob("sustain", "Sustain"),
                                Knob("release", "Release"),
                                Switch("bug", "ADSR bug"),
                                Knob("velocity", "Velocity"),
                            ],
                        },
                    ],
                },
                Page {
                    title: "Filter and player",
                    sections: vec![
                        Section {
                            title: "Filter",
                            columns: 8,
                            controls: vec![
                                Choice("filter", "Mode"),
                                Knob("cutoff", "Cutoff"),
                                Knob("resonance", "Resonance"),
                                Knob("drive", "Drive"),
                                Knob("filter_env", "Sweep"),
                                Knob("filter_decay", "Sweep time"),
                                Knob("filter_lfo", "Wobble"),
                                Knob("filter_rate", "Rate"),
                            ],
                        },
                        Section {
                            title: "Chord",
                            columns: 2,
                            controls: vec![Choice("chord", "Chord"), Knob("chord_speed", "Speed")],
                        },
                        Section {
                            title: "Player",
                            columns: 4,
                            controls: vec![
                                Knob("frames", "Frame rate"),
                                Knob("tick", "Noise tick"),
                                Knob("slide", "Pitch slide"),
                                Knob("slide_time", "Slide time"),
                            ],
                        },
                        Section {
                            title: "Vibrato",
                            columns: 4,
                            controls: vec![
                                Knob("vibrato", "Depth"),
                                Knob("vibrato_rate", "Rate"),
                                Knob("vibrato_delay", "Delay"),
                                Knob("glide", "Glide"),
                            ],
                        },
                    ],
                },
                Page {
                    title: "Output",
                    sections: vec![Section {
                        title: "Output",
                        columns: 5,
                        controls: vec![
                            Knob("spread", "Spread"),
                            Knob("echo", "Echo"),
                            Knob("echo_time", "Echo time"),
                            Knob("tuning", "Pitch"),
                            Knob("gain", "Volume"),
                        ],
                    }],
                },
            ],
        }
    }

    fn create(sample_rate: f32, params: &C64Params) -> Self {
        C64(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &C64Params) {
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

pub type ZestC64 = Shell<C64>;

nice_export_clap!(ZestC64);
nice_export_vst3!(ZestC64);
