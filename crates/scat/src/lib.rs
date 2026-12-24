use zestkeys_engine::scat::{Engine, FIRST_KEY, LAST_KEY, Settings, Style, WORDS};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell};

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Words {
    #[id = "scat"]
    #[name = "Scat"]
    Scat,
    #[id = "shuffle"]
    #[name = "Random scat"]
    Shuffle,
    #[id = "doo"]
    #[name = "Doo and Doot"]
    Doo,
    #[id = "bah"]
    #[name = "Bah and Bap"]
    Bah,
    #[id = "dat"]
    #[name = "Dah and Dat"]
    Dat,
    #[id = "wow"]
    #[name = "Wah and Wow"]
    Wow,
    #[id = "hum"]
    #[name = "Humming"]
    Hum,
}

#[derive(Params)]
pub struct ScatParams {
    #[id = "style"]
    style: EnumParam<Words>,
    #[id = "octave"]
    octave: IntParam,
    #[id = "singers"]
    singers: IntParam,
    #[id = "gain"]
    gain: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "hard"]
    hard: FloatParam,
    #[id = "punch"]
    punch: FloatParam,
    #[id = "size"]
    size: FloatParam,
    #[id = "spread"]
    spread: FloatParam,
    #[id = "vibrato"]
    vibrato: FloatParam,
    #[id = "scoop"]
    scoop: FloatParam,
    #[id = "breath"]
    breath: FloatParam,
    #[id = "growl"]
    growl: FloatParam,
    #[id = "bright"]
    bright: FloatParam,
    #[id = "length"]
    length: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "velocity"]
    velocity: FloatParam,
    #[id = "width"]
    width: FloatParam,
    #[id = "room"]
    room: FloatParam,
}

impl Default for ScatParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            style: EnumParam::new("Words", Words::Scat),
            octave: IntParam::new("Octave", d.octave as i32, IntRange::Linear { min: -2, max: 1 }),
            singers: IntParam::new("Singers", 1, IntRange::Linear { min: 1, max: 4 }),
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 415.0, 466.0, " Hz"),
            hard: percent("Hard Scat Above", d.hard, 1.0),
            punch: percent("Punch", d.punch, 1.0),
            size: percent("Singer Size", d.size, 1.0),
            spread: percent("Singer Spread", d.spread, 1.0),
            vibrato: percent("Vibrato", d.vibrato, 1.0),
            scoop: percent("Scoop", d.scoop, 1.0),
            breath: percent("Breath", d.breath, 1.0),
            growl: percent("Growl", d.growl, 1.0),
            bright: percent("Brightness", d.bright, 1.0),
            length: skewed("Hard Length", d.length, 0.4, 5.0, "x"),
            release: skewed("Release", d.release, 0.03, 2.0, " s"),
            velocity: percent("Velocity", d.velocity, 1.0),
            width: percent("Stereo Width", d.width, 1.5),
            room: percent("Room", d.room, 1.0),
        }
    }
}

fn settings(p: &ScatParams) -> Settings {
    Settings {
        style: match p.style.value() {
            Words::Scat => Style::Scat,
            Words::Shuffle => Style::Shuffle,
            Words::Doo => Style::Doo,
            Words::Bah => Style::Bah,
            Words::Dat => Style::Dat,
            Words::Wow => Style::Wow,
            Words::Hum => Style::Hum,
        },
        octave: p.octave.value() as i8,
        singers: p.singers.value() as u8,
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        hard: p.hard.value(),
        punch: p.punch.value(),
        size: p.size.value(),
        spread: p.spread.value(),
        vibrato: p.vibrato.value(),
        scoop: p.scoop.value(),
        breath: p.breath.value(),
        growl: p.growl.value(),
        bright: p.bright.value(),
        length: p.length.value(),
        release: p.release.value(),
        velocity: p.velocity.value(),
        width: p.width.value(),
        room: p.room.value(),
    }
}

pub struct Scat(Engine);

impl Instrument for Scat {
    type Settings = ScatParams;

    const NAME: &'static str = "ZestKeys Scat";
    const DESCRIPTION: &'static str = "Modelled scat singer that follows how hard you play";
    const ABOUT: &'static str = "Doo, bah and DAT!";
    const CLAP_ID: &'static str = "zestkeys.scat";
    const VST3_ID: [u8; 16] = *b"ZestKeysScatVx01";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Scat Singer",
            values: &[],
        },
        Preset {
            name: "Sing Song",
            values: &[
                ("hard", 1.0),
                ("vibrato", 0.6),
                ("breath", 0.45),
                ("scoop", 0.35),
                ("release", 0.25),
                ("gain", -5.1),
            ],
        },
        Preset {
            name: "Hard Bop",
            values: &[
                ("hard", 0.45),
                ("punch", 0.9),
                ("growl", 0.35),
                ("scoop", 0.7),
                ("bright", 0.65),
                ("gain", -4.5),
            ],
        },
        Preset {
            name: "Scat Quartet",
            values: &[
                ("singers", 4.0),
                ("spread", 0.45),
                ("room", 0.35),
                ("vibrato", 0.3),
                ("gain", -1.5),
            ],
        },
        Preset {
            name: "Doo Wop Group",
            values: &[
                ("style", 2.0),
                ("singers", 4.0),
                ("size", 0.6),
                ("spread", 0.5),
                ("room", 0.4),
                ("gain", -4.5),
            ],
        },
        Preset {
            name: "Bah Section",
            values: &[
                ("style", 3.0),
                ("singers", 4.0),
                ("punch", 0.75),
                ("spread", 0.55),
                ("room", 0.3),
                ("bright", 0.6),
                ("gain", -4.1),
            ],
        },
        Preset {
            name: "Dat Dat Dat",
            values: &[
                ("style", 4.0),
                ("hard", 0.4),
                ("punch", 1.0),
                ("length", 0.75),
                ("room", 0.12),
                ("gain", -7.1),
            ],
        },
        Preset {
            name: "Wow Wow",
            values: &[
                ("style", 5.0),
                ("hard", 0.35),
                ("scoop", 0.8),
                ("growl", 0.3),
                ("gain", -6.0),
            ],
        },
        Preset {
            name: "Big Daddy Bass",
            values: &[
                ("size", 1.0),
                ("growl", 0.45),
                ("bright", 0.4),
                ("scoop", 0.6),
                ("gain", -6.0),
            ],
        },
        Preset {
            name: "Little Voices",
            values: &[
                ("octave", 0.0),
                ("size", 0.0),
                ("breath", 0.5),
                ("singers", 3.0),
                ("vibrato", 0.2),
                ("bright", 0.6),
                ("gain", -3.2),
            ],
        },
        Preset {
            name: "Humming Choir",
            values: &[
                ("octave", 0.0),
                ("style", 6.0),
                ("hard", 1.0),
                ("singers", 4.0),
                ("spread", 0.6),
                ("room", 0.6),
                ("release", 0.6),
                ("gain", -6.0),
            ],
        },
        Preset {
            name: "Gravel",
            values: &[
                ("growl", 0.95),
                ("size", 0.8),
                ("breath", 0.6),
                ("hard", 0.5),
                ("punch", 0.8),
                ("gain", -6.0),
            ],
        },
        Preset {
            name: "Whispered Scat",
            values: &[
                ("breath", 1.0),
                ("bright", 0.75),
                ("hard", 0.6),
                ("room", 0.3),
                ("gain", -3.6),
            ],
        },
        Preset {
            name: "Chaos Choir",
            values: &[
                ("style", 1.0),
                ("singers", 4.0),
                ("hard", 0.55),
                ("spread", 0.8),
                ("scoop", 0.9),
                ("room", 0.4),
                ("gain", -6.0),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Scat",
            accent: [0.98, 0.78, 0.30],
            scene: Scene::Pads { names: &WORDS },
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![Page {
                title: "Scat",
                sections: vec![
                    Section {
                        title: "Words",
                        columns: 2,
                        controls: vec![
                            Choice("style", "Words"),
                            Knob("octave", "Octave"),
                        ],
                    },
                    Section {
                        title: "Hard hits",
                        columns: 4,
                        controls: vec![
                            Knob("hard", "Hard above"),
                            Knob("punch", "Punch"),
                            Knob("length", "Length"),
                            Knob("growl", "Growl"),
                        ],
                    },
                    Section {
                        title: "Singer",
                        columns: 4,
                        controls: vec![
                            Knob("size", "Size"),
                            Knob("bright", "Brightness"),
                            Knob("breath", "Breath"),
                            Knob("tuning", "Pitch"),
                        ],
                    },
                    Section {
                        title: "Phrasing",
                        columns: 4,
                        controls: vec![
                            Knob("scoop", "Scoop"),
                            Knob("vibrato", "Vibrato"),
                            Knob("release", "Release"),
                            Knob("velocity", "Velocity"),
                        ],
                    },
                    Section {
                        title: "Group",
                        columns: 2,
                        controls: vec![
                            Knob("singers", "Singers"),
                            Knob("spread", "Spread"),
                        ],
                    },
                    Section {
                        title: "Output",
                        columns: 3,
                        controls: vec![
                            Knob("width", "Width"),
                            Knob("room", "Room"),
                            Knob("gain", "Volume"),
                        ],
                    },
                ],
            }],
        }
    }

    fn create(sample_rate: f32, params: &ScatParams) -> Self {
        Scat(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &ScatParams) {
        self.0.set(settings(params));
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
        if index < WORDS.len() { self.0.word(index) } else { 0.0 }
    }
}

pub type ZestScat = Shell<Scat>;

nice_export_clap!(ZestScat);
nice_export_vst3!(ZestScat);
