use zestkeys_engine::guitar::{BASS_FIRST, BASS_FIVE, BASS_LAST, Engine, Hand, Mode, Model, Settings};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell};

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Technique {
    #[id = "fingers"]
    #[name = "Fingers"]
    Fingers,
    #[id = "pick"]
    #[name = "Pick"]
    Pick,
    #[id = "slap"]
    #[name = "Slap"]
    Slap,
}

#[derive(Params)]
pub struct BassParams {
    #[id = "hand"]
    hand: EnumParam<Technique>,
    #[id = "five"]
    five: BoolParam,
    #[id = "fretless"]
    fretless: BoolParam,
    #[id = "legato"]
    legato: BoolParam,
    #[id = "fretting"]
    fretting: BoolParam,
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
    #[id = "slide"]
    slide: FloatParam,
    #[id = "squeak"]
    squeak: FloatParam,
    #[id = "vibrato"]
    vibrato: FloatParam,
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

impl Default for BassParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            hand: EnumParam::new("Technique", Technique::Fingers),
            five: BoolParam::new("Five Strings", false),
            fretless: BoolParam::new("Fretless", false),
            legato: BoolParam::new("Hammer-ons and Slides", true),
            fretting: BoolParam::new("Real Fretboard", true),
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 415.0, 466.0, " Hz"),
            position: percent("Pluck Position", 0.55, 1.0),
            attack: percent("Attack", d.attack, 1.0),
            dynamics: percent("Dynamics", 0.45, 1.0),
            sustain: skewed("Sustain", d.sustain, 0.25, 3.0, "x"),
            age: percent("String Age", d.age, 1.0),
            mute: percent("Palm Mute", d.mute, 1.0),
            noise: percent("Finger Noise", d.noise, 3.0),
            slide: skewed("Slide Time", d.slide, 0.02, 0.8, " s"),
            squeak: percent("String Squeak", 0.35, 2.0),
            vibrato: percent("Vibrato", d.vibrato, 1.0),
            pickup: percent("Pickup Blend", d.pickup, 1.0),
            tone: percent("Tone", 0.6, 1.0),
            drive: percent("Drive", 0.08, 1.0),
            bass: linear("Bass", d.bass, -12.0, 12.0, " dB"),
            middle: linear("Middle", d.middle, -12.0, 12.0, " dB"),
            treble: linear("Treble", d.treble, -12.0, 12.0, " dB"),
            cabinet: percent("Cabinet", 0.8, 1.0),
            width: percent("Stereo Width", d.width, 1.5),
            room: percent("Room", 0.06, 1.0),
        }
    }
}

fn settings(p: &BassParams) -> Settings {
    Settings {
        model: Model::Bass,
        hand: match p.hand.value() {
            Technique::Fingers => Hand::Fingers,
            Technique::Pick => Hand::Pick,
            Technique::Slap => Hand::Slap,
        },
        five: p.five.value(),
        fretless: p.fretless.value(),
        mode: if p.legato.value() { Mode::Lead } else { Mode::Fingers },
        fretting: p.fretting.value(),
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        position: p.position.value(),
        attack: p.attack.value(),
        dynamics: p.dynamics.value(),
        sustain: p.sustain.value(),
        age: p.age.value(),
        mute: p.mute.value(),
        noise: p.noise.value(),
        slide: p.slide.value(),
        squeak: p.squeak.value(),
        vibrato: p.vibrato.value(),
        pickup: p.pickup.value(),
        tone: p.tone.value(),
        drive: p.drive.value(),
        bass: p.bass.value(),
        middle: p.middle.value(),
        treble: p.treble.value(),
        cabinet: p.cabinet.value(),
        width: p.width.value(),
        room: p.room.value(),
        ..Settings::default()
    }
}

pub struct Bass(Engine);

impl Instrument for Bass {
    type Settings = BassParams;

    const NAME: &'static str = "ZestKeys Bass";
    const DESCRIPTION: &'static str = "Physically modelled electric bass guitar";
    const ABOUT: &'static str = "Fingers, pick, slap";
    const CLAP_ID: &'static str = "zestkeys.bass";
    const VST3_ID: [u8; 16] = *b"ZestKeysBassGt01";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Finger Bass",
            values: &[],
        },
        Preset {
            name: "Vintage Flatwounds",
            values: &[
                ("age", 0.85),
                ("tone", 0.2),
                ("pickup", 0.1),
                ("treble", -4.0),
                ("gain", 4.3),
            ],
        },
        Preset {
            name: "Motown",
            values: &[
                ("age", 0.7),
                ("tone", 0.35),
                ("pickup", 0.15),
                ("mute", 0.12),
                ("bass", 2.0),
                ("gain", 3.5),
            ],
        },
        Preset {
            name: "Modern Jazz Bass",
            values: &[
                ("pickup", 0.55),
                ("tone", 0.85),
                ("age", 0.1),
                ("middle", -2.0),
                ("treble", 2.0),
                ("gain", 4.1),
            ],
        },
        Preset {
            name: "Picked Rock",
            values: &[
                ("hand", 1.0),
                ("attack", 0.75),
                ("pickup", 0.4),
                ("tone", 0.85),
                ("drive", 0.3),
                ("gain", -1.5),
            ],
        },
        Preset {
            name: "Punk Drive",
            values: &[
                ("hand", 1.0),
                ("attack", 0.9),
                ("drive", 0.65),
                ("middle", 3.0),
                ("tone", 0.9),
                ("gain", -4.0),
            ],
        },
        Preset {
            name: "Slap and Pop",
            values: &[
                ("hand", 2.0),
                ("attack", 0.8),
                ("position", 0.95),
                ("tone", 1.0),
                ("middle", -5.0),
                ("bass", 3.0),
                ("treble", 4.0),
                ("age", 0.05),
                ("gain", 4.1),
            ],
        },
        Preset {
            name: "Funk Slap Drive",
            values: &[
                ("hand", 2.0),
                ("attack", 0.85),
                ("position", 0.95),
                ("drive", 0.3),
                ("tone", 0.95),
                ("middle", -3.0),
                ("treble", 3.0),
            ],
        },
        Preset {
            name: "Fretless Singing",
            values: &[
                ("fretless", 1.0),
                ("pickup", 0.75),
                ("tone", 0.55),
                ("vibrato", 0.25),
                ("slide", 0.16),
                ("middle", 2.0),
                ("sustain", 1.5),
                ("room", 0.18),
                ("gain", 5.1),
            ],
        },
        Preset {
            name: "Five String Metal",
            values: &[
                ("five", 1.0),
                ("hand", 1.0),
                ("attack", 0.9),
                ("drive", 0.75),
                ("tone", 1.0),
                ("middle", -3.0),
                ("bass", 3.0),
                ("treble", 4.0),
                ("gain", -3.5),
            ],
        },
        Preset {
            name: "Dub",
            values: &[
                ("tone", 0.08),
                ("age", 0.9),
                ("bass", 6.0),
                ("treble", -10.0),
                ("pickup", 0.0),
                ("mute", 0.08),
                ("gain", 1.0),
            ],
        },
        Preset {
            name: "Palm Muted Pop",
            values: &[
                ("hand", 1.0),
                ("mute", 0.35),
                ("attack", 0.6),
                ("tone", 0.6),
                ("bass", 2.0),
                ("gain", 5.3),
            ],
        },
        Preset {
            name: "Upright Feel",
            values: &[
                ("fretless", 1.0),
                ("age", 0.9),
                ("tone", 0.25),
                ("position", 1.0),
                ("sustain", 0.55),
                ("cabinet", 0.3),
                ("room", 0.2),
                ("pickup", 0.0),
                ("gain", 7.4),
            ],
        },
    ];

    fn layout() -> Layout {
        const STRINGS: [u8; 5] = [BASS_FIVE[0], BASS_FIVE[1], BASS_FIVE[2], BASS_FIVE[3], BASS_FIVE[4]];
        Layout {
            title: "Bass",
            accent: [0.45, 0.70, 0.50],
            scene: Scene::Frets { open: &STRINGS },
            range: (BASS_FIRST, BASS_LAST),
            manuals: &[],
            pages: vec![Page {
                title: "Bass",
                sections: vec![
                    Section {
                        title: "Bass",
                        columns: 5,
                        controls: vec![
                            Choice("hand", "Technique"),
                            Switch("five", "Five strings"),
                            Switch("fretless", "Fretless"),
                            Switch("legato", "Legato"),
                            Switch("fretting", "Real fretboard"),
                        ],
                    },
                    Section {
                        title: "Playing",
                        columns: 8,
                        controls: vec![
                            Knob("position", "Pluck position"),
                            Knob("attack", "Attack"),
                            Knob("dynamics", "Dynamics"),
                            Knob("slide", "Slide time"),
                            Knob("vibrato", "Vibrato"),
                            Knob("mute", "Palm mute"),
                            Knob("squeak", "Squeak"),
                            Knob("noise", "Finger noise"),
                        ],
                    },
                    Section {
                        title: "Strings",
                        columns: 3,
                        controls: vec![
                            Knob("sustain", "Sustain"),
                            Knob("age", "String age"),
                            Knob("tuning", "Pitch"),
                        ],
                    },
                    Section {
                        title: "Pickups",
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
                    Section {
                        title: "Output",
                        columns: 2,
                        controls: vec![
                            Knob("room", "Room"),
                            Knob("gain", "Volume"),
                        ],
                    },
                ],
            }],
        }
    }

    fn create(sample_rate: f32, params: &BassParams) -> Self {
        Bass(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &BassParams) {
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
        match (index, self.0.strings()) {
            (0..5, 5) => self.0.string(index),
            (1..5, _) => self.0.string(index - 1),
            _ => 0.0,
        }
    }
}

pub type ZestBass = Shell<Bass>;

nice_export_clap!(ZestBass);
nice_export_vst3!(ZestBass);
