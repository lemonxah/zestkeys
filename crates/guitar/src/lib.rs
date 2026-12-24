use zestkeys_engine::guitar::{Engine, FIRST_KEY, LAST_KEY, Mode, Model, OPEN, Settings, Stroke};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell};

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Body {
    #[id = "steel"]
    #[name = "Steel acoustic"]
    Steel,
    #[id = "nylon"]
    #[name = "Nylon classical"]
    Nylon,
    #[id = "electric"]
    #[name = "Electric"]
    Electric,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Playing {
    #[id = "fingers"]
    #[name = "Fingers"]
    Fingers,
    #[id = "lead"]
    #[name = "Lead"]
    Lead,
    #[id = "strum"]
    #[name = "Strum chords"]
    Strum,
    #[id = "rhythm"]
    #[name = "Rhythm patterns"]
    Rhythm,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    #[id = "down"]
    #[name = "Down"]
    Down,
    #[id = "up"]
    #[name = "Up"]
    Up,
    #[id = "alternate"]
    #[name = "Alternate"]
    Alternate,
    #[id = "keys"]
    #[name = "Low keys only"]
    Keys,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    #[id = "campfire"]
    #[name = "Campfire"]
    Campfire,
    #[id = "eighths"]
    #[name = "Straight eighths"]
    Eighths,
    #[id = "ballad"]
    #[name = "Pop ballad"]
    Ballad,
    #[id = "rock"]
    #[name = "Driving rock"]
    Rock,
    #[id = "chug"]
    #[name = "Palm chug"]
    Chug,
    #[id = "funk"]
    #[name = "Funk sixteenths"]
    Funk,
    #[id = "skank"]
    #[name = "Offbeat skank"]
    Skank,
    #[id = "country"]
    #[name = "Country bass"]
    Country,
    #[id = "waltz"]
    #[name = "Waltz"]
    Waltz,
    #[id = "picked"]
    #[name = "Fingerpicked"]
    Picked,
    #[id = "arpeggio"]
    #[name = "Arpeggio up and down"]
    Arpeggio,
    #[id = "bossa"]
    #[name = "Bossa"]
    Bossa,
}

#[derive(Params)]
pub struct GuitarParams {
    #[id = "model"]
    model: EnumParam<Body>,
    #[id = "mode"]
    mode: EnumParam<Playing>,
    #[id = "fretting"]
    fretting: BoolParam,
    #[id = "voicing"]
    voicing: BoolParam,
    #[id = "stroke"]
    stroke: EnumParam<Direction>,
    #[id = "pattern"]
    pattern: EnumParam<Pattern>,
    #[id = "tempo"]
    tempo: FloatParam,
    #[id = "swing"]
    swing: FloatParam,
    #[id = "slide"]
    slide: FloatParam,
    #[id = "squeak"]
    squeak: FloatParam,
    #[id = "gain"]
    gain: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "position"]
    position: FloatParam,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "dynamics"]
    dynamics: FloatParam,
    #[id = "sustain"]
    sustain: FloatParam,
    #[id = "age"]
    age: FloatParam,
    #[id = "mute"]
    mute: FloatParam,
    #[id = "noise"]
    noise: FloatParam,
    #[id = "strum"]
    strum: FloatParam,
    #[id = "vibrato"]
    vibrato: FloatParam,
    #[id = "distance"]
    distance: FloatParam,
    #[id = "pickup"]
    pickup: FloatParam,
    #[id = "tone"]
    tone: FloatParam,
    #[id = "drive"]
    drive: FloatParam,
    #[id = "bass"]
    bass: FloatParam,
    #[id = "middle"]
    middle: FloatParam,
    #[id = "treble"]
    treble: FloatParam,
    #[id = "cabinet"]
    cabinet: FloatParam,
    #[id = "width"]
    width: FloatParam,
    #[id = "room"]
    room: FloatParam,
}

impl Default for GuitarParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            model: EnumParam::new("Guitar", Body::Steel),
            mode: EnumParam::new("Playing Mode", Playing::Fingers),
            fretting: BoolParam::new("Real Fretboard", d.fretting),
            voicing: BoolParam::new("Guitar Chord Shapes", d.voicing),
            stroke: EnumParam::new("Strum Direction", Direction::Down),
            pattern: EnumParam::new("Pattern", Pattern::Campfire),
            tempo: linear("Tempo", d.tempo, 40.0, 240.0, " bpm"),
            swing: percent("Swing", d.swing, 1.0),
            slide: skewed("Slide Time", d.slide, 0.02, 0.8, " s"),
            squeak: percent("Finger Squeak", d.squeak, 2.0),
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 415.00, 466.00, " Hz"),
            position: percent("Pick Position", d.position, 1.0),
            attack: percent("Pick Hardness", d.attack, 1.0),
            dynamics: percent("Dynamics", d.dynamics, 1.0),
            sustain: skewed("Sustain", d.sustain, 0.250, 3.00, "x"),
            age: percent("String Age", d.age, 1.0),
            mute: percent("Palm Mute", d.mute, 1.0),
            noise: percent("Pick Noise", d.noise, 3.0),
            strum: linear("Strum Time", d.strum, 0.00, 60.00, " ms"),
            vibrato: percent("Vibrato", d.vibrato, 1.0),
            distance: linear("Mic Distance", d.distance, 0.15, 2.00, " m"),
            pickup: percent("Pickup Blend", d.pickup, 1.0),
            tone: percent("Tone", d.tone, 1.0),
            drive: percent("Drive", d.drive, 1.0),
            bass: linear("Bass", d.bass, -12.00, 12.00, " dB"),
            middle: linear("Middle", d.middle, -12.00, 12.00, " dB"),
            treble: linear("Treble", d.treble, -12.00, 12.00, " dB"),
            cabinet: percent("Cabinet", d.cabinet, 1.0),
            width: percent("Stereo Width", d.width, 1.5),
            room: percent("Room", d.room, 1.0),
        }
    }
}

fn settings(p: &GuitarParams) -> Settings {
    Settings {
        model: match p.model.value() {
            Body::Steel => Model::Steel,
            Body::Nylon => Model::Nylon,
            Body::Electric => Model::Electric,
        },
        hand: Default::default(),
        five: false,
        fretless: false,
        mode: match p.mode.value() {
            Playing::Fingers => Mode::Fingers,
            Playing::Lead => Mode::Lead,
            Playing::Strum => Mode::Strum,
            Playing::Rhythm => Mode::Rhythm,
        },
        fretting: p.fretting.value(),
        voicing: p.voicing.value(),
        stroke: match p.stroke.value() {
            Direction::Down => Stroke::Down,
            Direction::Up => Stroke::Up,
            Direction::Alternate => Stroke::Alternate,
            Direction::Keys => Stroke::Keys,
        },
        pattern: p.pattern.value() as u8,
        tempo: p.tempo.value(),
        swing: p.swing.value(),
        slide: p.slide.value(),
        squeak: p.squeak.value(),
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        position: p.position.value(),
        attack: p.attack.value(),
        dynamics: p.dynamics.value(),
        sustain: p.sustain.value(),
        age: p.age.value(),
        mute: p.mute.value(),
        noise: p.noise.value(),
        strum: p.strum.value(),
        vibrato: p.vibrato.value(),
        distance: p.distance.value(),
        pickup: p.pickup.value(),
        tone: p.tone.value(),
        drive: p.drive.value(),
        bass: p.bass.value(),
        middle: p.middle.value(),
        treble: p.treble.value(),
        cabinet: p.cabinet.value(),
        width: p.width.value(),
        room: p.room.value(),
    }
}

pub struct Guitar(Engine);

impl Instrument for Guitar {
    type Settings = GuitarParams;

    const NAME: &'static str = "ZestKeys Guitar";
    const DESCRIPTION: &'static str = "Physically modelled acoustic and electric guitar";
    const ABOUT: &'static str = "Steel, nylon, electric";
    const CLAP_ID: &'static str = "zestkeys.guitar";
    const VST3_ID: [u8; 16] = *b"ZestKeysGuitar01";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Steel Acoustic",
            values: &[],
        },
        Preset {
            name: "Fingerpicked Steel",
            values: &[
                ("position", 0.7),
                ("attack", 0.32),
                ("strum", 4.0),
                ("room", 0.25),
                ("gain", -3.2),
            ],
        },
        Preset {
            name: "Nylon Classical",
            values: &[
                ("model", 1.0),
                ("position", 0.6),
                ("attack", 0.38),
                ("strum", 6.0),
                ("room", 0.3),
                ("gain", -4.3),
            ],
        },
        Preset {
            name: "Flamenco",
            values: &[
                ("model", 1.0),
                ("position", 0.2),
                ("attack", 0.75),
                ("sustain", 0.7),
                ("strum", 14.0),
                ("noise", 1.6),
                ("gain", 0.5),
            ],
        },
        Preset {
            name: "Clean Electric",
            values: &[
                ("model", 2.0),
                ("drive", 0.05),
                ("pickup", 0.25),
                ("tone", 0.75),
                ("strum", 6.0),
                ("gain", 1.5),
            ],
        },
        Preset {
            name: "Blues Crunch",
            values: &[
                ("model", 2.0),
                ("drive", 0.42),
                ("pickup", 0.6),
                ("middle", 3.0),
                ("strum", 8.0),
                ("gain", -3.6),
            ],
        },
        Preset {
            name: "Lead",
            values: &[
                ("model", 2.0),
                ("drive", 0.8),
                ("pickup", 0.85),
                ("middle", 4.0),
                ("strum", 0.0),
                ("vibrato", 0.15),
                ("mode", 1.0),
                ("room", 0.3),
                ("gain", -3.0),
            ],
        },
        Preset {
            name: "Palm Muted Metal",
            values: &[
                ("model", 2.0),
                ("drive", 0.95),
                ("pickup", 1.0),
                ("mute", 0.45),
                ("middle", -4.0),
                ("bass", 4.0),
                ("treble", 3.0),
                ("strum", 0.0),
            ],
        },
        Preset {
            name: "Jazz Box",
            values: &[
                ("model", 2.0),
                ("drive", 0.0),
                ("pickup", 0.0),
                ("tone", 0.25),
                ("attack", 0.35),
                ("strum", 4.0),
            ],
        },
        Preset {
            name: "Campfire Strummer",
            values: &[
                ("mode", 3.0),
                ("pattern", 0.0),
                ("tempo", 104.0),
                ("strum", 18.0),
                ("gain", -0.7),
            ],
        },
        Preset {
            name: "Singer Songwriter",
            values: &[
                ("mode", 2.0),
                ("strum", 22.0),
                ("attack", 0.45),
                ("gain", 0.0),
            ],
        },
        Preset {
            name: "Travis Picking",
            values: &[
                ("mode", 3.0),
                ("pattern", 9.0),
                ("tempo", 96.0),
                ("position", 0.7),
                ("attack", 0.35),
                ("room", 0.25),
                ("gain", 5.9),
            ],
        },
        Preset {
            name: "Country Waltz",
            values: &[
                ("mode", 3.0),
                ("pattern", 8.0),
                ("tempo", 120.0),
                ("gain", -0.7),
            ],
        },
        Preset {
            name: "Nylon Bossa",
            values: &[
                ("model", 1.0),
                ("mode", 3.0),
                ("pattern", 11.0),
                ("tempo", 126.0),
                ("position", 0.6),
                ("attack", 0.36),
                ("gain", 6.7),
            ],
        },
        Preset {
            name: "Funk Machine",
            values: &[
                ("model", 2.0),
                ("mode", 3.0),
                ("pattern", 5.0),
                ("tempo", 104.0),
                ("pickup", 0.8),
                ("drive", 0.08),
                ("tone", 0.9),
                ("strum", 7.0),
                ("gain", 2.2),
            ],
        },
        Preset {
            name: "Reggae Skank",
            values: &[
                ("model", 2.0),
                ("mode", 3.0),
                ("pattern", 6.0),
                ("tempo", 76.0),
                ("pickup", 0.45),
                ("drive", 0.06),
                ("strum", 8.0),
                ("gain", 3.8),
            ],
        },
        Preset {
            name: "Stadium Rhythm",
            values: &[
                ("model", 2.0),
                ("mode", 3.0),
                ("pattern", 3.0),
                ("tempo", 126.0),
                ("drive", 0.7),
                ("pickup", 0.9),
                ("strum", 9.0),
                ("gain", -4.8),
            ],
        },
        Preset {
            name: "Slide Lead",
            values: &[
                ("model", 2.0),
                ("mode", 1.0),
                ("drive", 0.62),
                ("pickup", 0.7),
                ("slide", 0.28),
                ("vibrato", 0.2),
                ("middle", 3.0),
                ("room", 0.3),
                ("gain", -3.7),
            ],
        },
        Preset {
            name: "Acoustic Lead",
            values: &[
                ("mode", 1.0),
                ("slide", 0.12),
                ("position", 0.5),
                ("room", 0.25),
                ("gain", 2.9),
            ],
        },
        Preset {
            name: "Twelve Frets High",
            values: &[
                ("model", 2.0),
                ("pickup", 0.1),
                ("tone", 0.6),
                ("drive", 0.02),
                ("attack", 0.4),
                ("room", 0.45),
                ("sustain", 1.6),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Guitar",
            accent: [0.86, 0.47, 0.28],
            scene: Scene::Frets { open: &OPEN },
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![
                Page {
                title: "Playing",
                sections: vec![
                    Section {
                        title: "Guitar",
                        columns: 3,
                        controls: vec![
                            Choice("model", "Guitar"),
                            Switch("fretting", "Real fretboard"),
                            Switch("voicing", "Chord shapes"),
                        ],
                    },
                    Section {
                        title: "Mode",
                        columns: 3,
                        controls: vec![
                            Choice("mode", "Playing"),
                            Choice("stroke", "Direction"),
                            Choice("pattern", "Pattern"),
                        ],
                    },
                    Section {
                        title: "Hands",
                        columns: 6,
                        controls: vec![
                            Knob("strum", "Strum time"),
                            Knob("tempo", "Tempo"),
                            Knob("swing", "Swing"),
                            Knob("slide", "Slide time"),
                            Knob("squeak", "Squeak"),
                            Knob("noise", "Pick noise"),
                        ],
                    },
                    Section {
                        title: "Pick",
                        columns: 3,
                        controls: vec![
                            Knob("position", "Pick position"),
                            Knob("attack", "Pick hardness"),
                            Knob("dynamics", "Dynamics"),
                        ],
                    },
                    Section {
                        title: "Strings",
                        columns: 5,
                        controls: vec![
                            Knob("sustain", "Sustain"),
                            Knob("age", "String age"),
                            Knob("mute", "Palm mute"),
                            Knob("vibrato", "Vibrato"),
                            Knob("tuning", "Pitch"),
                        ],
                    },
                    Section {
                        title: "Space",
                        columns: 3,
                        controls: vec![
                            Knob("distance", "Mic distance"),
                            Knob("width", "Width"),
                            Knob("room", "Room"),
                        ],
                    },
                    Section {
                        title: "Output",
                        columns: 1,
                        controls: vec![Knob("gain", "Volume")],
                    },
                ],
            },
            Page {
                title: "Pickups and amplifier",
                sections: vec![
                    Section {
                        title: "Electric",
                        columns: 3,
                        controls: vec![
                            Knob("pickup", "Neck / bridge"),
                            Knob("tone", "Tone"),
                            Knob("drive", "Drive"),
                        ],
                    },
                    Section {
                        title: "Amplifier",
                        columns: 4,
                        controls: vec![
                            Knob("bass", "Bass"),
                            Knob("middle", "Middle"),
                            Knob("treble", "Treble"),
                            Knob("cabinet", "Cabinet"),
                        ],
                    },
                ],
            }],
        }
    }

    fn create(sample_rate: f32, params: &GuitarParams) -> Self {
        Guitar(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &GuitarParams) {
        self.0.set(settings(params));
    }

    fn range(&self) -> Option<(u8, u8)> {
        Some(self.0.range())
    }

    fn reset(&mut self) {
        self.0.reset();
    }

    fn note_on(&mut self, _channel: u8, key: u8, velocity: f32) {
        self.0.note_on(key, velocity);
    }

    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.0.render(left, right);
    }

    fn voices(&self) -> usize {
        self.0.active()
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

    fn glow(&self, _manual: usize, _key: u8) -> f32 {
        0.0
    }

    fn detail(&self, index: usize) -> f32 {
        if index < OPEN.len() {
            self.0.string(index)
        } else {
            0.0
        }
    }
}

pub type ZestGuitar = Shell<Guitar>;

nice_export_clap!(ZestGuitar);
nice_export_vst3!(ZestGuitar);
