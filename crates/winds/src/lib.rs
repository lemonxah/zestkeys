use zestkeys_engine::winds::{Engine, FIRST_KEY, LAST_KEY, Model, Settings};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell};

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Blown {
    #[id = "flute"]
    #[name = "Flute"]
    Flute,
    #[id = "piccolo"]
    #[name = "Piccolo"]
    Piccolo,
    #[id = "clarinet"]
    #[name = "Clarinet"]
    Clarinet,
    #[id = "bass_clarinet"]
    #[name = "Bass clarinet"]
    BassClarinet,
    #[id = "oboe"]
    #[name = "Oboe"]
    Oboe,
    #[id = "bassoon"]
    #[name = "Bassoon"]
    Bassoon,
    #[id = "soprano_sax"]
    #[name = "Soprano sax"]
    SopranoSax,
    #[id = "alto_sax"]
    #[name = "Alto sax"]
    AltoSax,
    #[id = "tenor_sax"]
    #[name = "Tenor sax"]
    TenorSax,
    #[id = "baritone_sax"]
    #[name = "Baritone sax"]
    BaritoneSax,
}

#[derive(Params)]
pub struct WindsParams {
    #[id = "model"]
    model: EnumParam<Blown>,
    #[id = "legato"]
    legato: BoolParam,
    #[id = "players"]
    players: IntParam,
    #[id = "gain"]
    gain: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "breath"]
    breath: FloatParam,
    #[id = "embouchure"]
    embouchure: FloatParam,
    #[id = "dynamics"]
    dynamics: FloatParam,
    #[id = "air"]
    air: FloatParam,
    #[id = "keys"]
    keys: FloatParam,
    #[id = "growl"]
    growl: FloatParam,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "glide"]
    glide: FloatParam,
    #[id = "scoop"]
    scoop: FloatParam,
    #[id = "vibrato"]
    vibrato: FloatParam,
    #[id = "vibrato_rate"]
    vibrato_rate: FloatParam,
    #[id = "vibrato_delay"]
    vibrato_delay: FloatParam,
    #[id = "spread"]
    spread: FloatParam,
    #[id = "brightness"]
    brightness: FloatParam,
    #[id = "width"]
    width: FloatParam,
    #[id = "room"]
    room: FloatParam,
}

impl Default for WindsParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            model: EnumParam::new("Instrument", Blown::Flute),
            legato: BoolParam::new("Legato", d.legato),
            players: IntParam::new("Players", d.players as i32, IntRange::Linear { min: 1, max: 4 }),
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 415.00, 466.00, " Hz"),
            breath: percent("Breath", d.breath, 1.0),
            embouchure: percent("Embouchure", d.embouchure, 1.0),
            dynamics: percent("Dynamics", d.dynamics, 1.0),
            air: percent("Air Noise", d.air, 1.0),
            keys: percent("Key Noise", d.keys, 1.0),
            growl: percent("Growl", d.growl, 1.0),
            attack: skewed("Attack", d.attack, 0.003, 0.60, " s"),
            release: skewed("Release", d.release, 0.010, 1.00, " s"),
            glide: skewed("Glide", d.glide, 0.005, 0.40, " s"),
            scoop: percent("Scoop", d.scoop, 1.0),
            vibrato: percent("Vibrato Depth", d.vibrato, 1.0),
            vibrato_rate: linear("Vibrato Rate", d.vibrato_rate, 3.00, 9.00, " Hz"),
            vibrato_delay: linear("Vibrato Delay", d.vibrato_delay, 0.00, 1.50, " s"),
            spread: percent("Ensemble Spread", d.spread, 1.0),
            brightness: percent("Brightness", d.brightness, 1.0),
            width: percent("Stereo Width", d.width, 1.5),
            room: percent("Room", d.room, 1.0),
        }
    }
}

fn settings(p: &WindsParams) -> Settings {
    Settings {
        model: match p.model.value() {
            Blown::Flute => Model::Flute,
            Blown::Piccolo => Model::Piccolo,
            Blown::Clarinet => Model::Clarinet,
            Blown::BassClarinet => Model::BassClarinet,
            Blown::Oboe => Model::Oboe,
            Blown::Bassoon => Model::Bassoon,
            Blown::SopranoSax => Model::SopranoSax,
            Blown::AltoSax => Model::AltoSax,
            Blown::TenorSax => Model::TenorSax,
            Blown::BaritoneSax => Model::BaritoneSax,
        },
        legato: p.legato.value(),
        players: p.players.value() as u8,
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        breath: p.breath.value(),
        embouchure: p.embouchure.value(),
        dynamics: p.dynamics.value(),
        air: p.air.value(),
        keys: p.keys.value(),
        growl: p.growl.value(),
        attack: p.attack.value(),
        release: p.release.value(),
        glide: p.glide.value(),
        scoop: p.scoop.value(),
        vibrato: p.vibrato.value(),
        vibrato_rate: p.vibrato_rate.value(),
        vibrato_delay: p.vibrato_delay.value(),
        spread: p.spread.value(),
        brightness: p.brightness.value(),
        width: p.width.value(),
        room: p.room.value(),
    }
}

pub struct Winds(Engine);

impl Instrument for Winds {
    type Settings = WindsParams;

    const NAME: &'static str = "ZestKeys Winds";
    const DESCRIPTION: &'static str = "Physically modelled flute, clarinet, oboe, bassoon and saxophones";
    const ABOUT: &'static str = "Flute, clarinet, saxophone";
    const CLAP_ID: &'static str = "zestkeys.winds";
    const VST3_ID: [u8; 16] = *b"ZestKeysWinds001";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain"), (2, "breath")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Concert Flute",
            values: &[],
        },
        Preset {
            name: "Breathy Flute",
            values: &[
                ("air", 0.9),
                ("breath", 0.35),
                ("vibrato", 0.45),
                ("room", 0.45),
            ],
        },
        Preset {
            name: "Legato Flute",
            values: &[
                ("legato", 1.0),
                ("vibrato", 0.45),
                ("attack", 0.05),
                ("room", 0.4),
            ],
        },
        Preset {
            name: "Piccolo",
            values: &[
                ("model", 1.0),
                ("vibrato", 0.25),
            ],
        },
        Preset {
            name: "Clarinet",
            values: &[
                ("model", 2.0),
                ("vibrato", 0.05),
            ],
        },
        Preset {
            name: "Legato Clarinet",
            values: &[
                ("model", 2.0),
                ("legato", 1.0),
                ("vibrato", 0.1),
                ("glide", 0.02),
                ("room", 0.4),
            ],
        },
        Preset {
            name: "Swing Clarinet",
            values: &[
                ("model", 2.0),
                ("legato", 1.0),
                ("breath", 0.8),
                ("brightness", 0.75),
                ("vibrato", 0.5),
                ("vibrato_rate", 5.8),
                ("scoop", 0.3),
            ],
        },
        Preset {
            name: "Bass Clarinet",
            values: &[
                ("model", 3.0),
                ("vibrato", 0.05),
            ],
        },
        Preset {
            name: "Oboe",
            values: &[
                ("model", 4.0),
                ("vibrato", 0.35),
                ("air", 0.2),
            ],
        },
        Preset {
            name: "Bassoon",
            values: &[
                ("model", 5.0),
                ("vibrato", 0.2),
                ("air", 0.2),
            ],
        },
        Preset {
            name: "Soprano Sax",
            values: &[
                ("model", 6.0),
                ("legato", 1.0),
                ("vibrato", 0.45),
                ("room", 0.45),
            ],
        },
        Preset {
            name: "Alto Sax",
            values: &[
                ("model", 7.0),
                ("vibrato", 0.35),
            ],
        },
        Preset {
            name: "Smooth Alto",
            values: &[
                ("model", 7.0),
                ("legato", 1.0),
                ("brightness", 0.4),
                ("air", 0.6),
                ("vibrato", 0.5),
                ("vibrato_rate", 4.8),
                ("scoop", 0.35),
                ("room", 0.5),
            ],
        },
        Preset {
            name: "Tenor Sax",
            values: &[
                ("model", 8.0),
                ("vibrato", 0.35),
                ("air", 0.5),
            ],
        },
        Preset {
            name: "Ballad Tenor",
            values: &[
                ("model", 8.0),
                ("legato", 1.0),
                ("air", 0.9),
                ("breath", 0.35),
                ("brightness", 0.35),
                ("vibrato", 0.6),
                ("vibrato_rate", 4.6),
                ("vibrato_delay", 0.5),
                ("scoop", 0.4),
                ("attack", 0.06),
                ("room", 0.5),
            ],
        },
        Preset {
            name: "Growling Tenor",
            values: &[
                ("model", 8.0),
                ("legato", 1.0),
                ("growl", 0.55),
                ("breath", 0.85),
                ("brightness", 0.75),
                ("scoop", 0.5),
                ("room", 0.25),
            ],
        },
        Preset {
            name: "Baritone Sax",
            values: &[
                ("model", 9.0),
                ("vibrato", 0.25),
            ],
        },
        Preset {
            name: "Sax Section",
            values: &[
                ("model", 7.0),
                ("players", 4.0),
                ("spread", 0.6),
                ("vibrato", 0.25),
                ("room", 0.4),
            ],
        },
        Preset {
            name: "Flute Ensemble",
            values: &[
                ("players", 4.0),
                ("spread", 0.6),
                ("vibrato", 0.3),
                ("attack", 0.06),
                ("release", 0.16),
                ("room", 0.55),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Winds",
            accent: [0.76, 0.83, 0.92],
            scene: Scene::Holes,
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![Page {
                title: "Winds",
                sections: vec![
                    Section {
                        title: "Instrument",
                        columns: 3,
                        controls: vec![Choice("model", "Instrument"), Knob("players", "Players"), Switch("legato", "Legato")],
                    },
                    Section {
                        title: "Breath",
                        columns: 4,
                        controls: vec![Knob("breath", "Breath"), Knob("dynamics", "Dynamics"), Knob("air", "Air noise"), Knob("growl", "Growl")],
                    },
                    Section {
                        title: "Shape",
                        columns: 4,
                        controls: vec![Knob("attack", "Attack"), Knob("release", "Release"), Knob("glide", "Glide"), Knob("scoop", "Scoop")],
                    },
                    Section {
                        title: "Mouthpiece",
                        columns: 2,
                        controls: vec![Knob("embouchure", "Embouchure"), Knob("brightness", "Brightness")],
                    },
                    Section {
                        title: "Vibrato",
                        columns: 3,
                        controls: vec![Knob("vibrato", "Depth"), Knob("vibrato_rate", "Rate"), Knob("vibrato_delay", "Delay")],
                    },
                    Section {
                        title: "Body",
                        columns: 3,
                        controls: vec![Knob("keys", "Key noise"), Knob("spread", "Spread"), Knob("tuning", "Pitch")],
                    },
                    Section {
                        title: "Output",
                        columns: 3,
                        controls: vec![Knob("width", "Width"), Knob("room", "Room"), Knob("gain", "Volume")],
                    },
                ],
            }],
        }
    }

    fn create(sample_rate: f32, params: &WindsParams) -> Self {
        Winds(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &WindsParams) {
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
            11 => self.0.set_expression(value),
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

    fn glow(&self, _manual: usize, key: u8) -> f32 {
        self.0.glow(key)
    }

    fn detail(&self, _index: usize) -> f32 {
        0.0
    }
}

pub type ZestWinds = Shell<Winds>;

nice_export_clap!(ZestWinds);
nice_export_vst3!(ZestWinds);
