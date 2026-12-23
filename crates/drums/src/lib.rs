use zestkeys_engine::drums::{Engine, FIRST_KEY, LAST_KEY, PADS, Settings};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell};

#[derive(Params)]
pub struct DrumsParams {
    #[id = "gain"]
    gain: FloatParam,
    #[id = "kick_tune"]
    kick_tune: FloatParam,
    #[id = "kick_length"]
    kick_length: FloatParam,
    #[id = "kick_click"]
    kick_click: FloatParam,
    #[id = "snare_tune"]
    snare_tune: FloatParam,
    #[id = "snare_length"]
    snare_length: FloatParam,
    #[id = "snare_wires"]
    snare_wires: FloatParam,
    #[id = "tom_tune"]
    tom_tune: FloatParam,
    #[id = "tom_length"]
    tom_length: FloatParam,
    #[id = "tom_bend"]
    tom_bend: FloatParam,
    #[id = "hat_tune"]
    hat_tune: FloatParam,
    #[id = "hat_length"]
    hat_length: FloatParam,
    #[id = "cymbal_size"]
    cymbal_size: FloatParam,
    #[id = "cymbal_length"]
    cymbal_length: FloatParam,
    #[id = "cymbal_wash"]
    cymbal_wash: FloatParam,
    #[id = "sticks"]
    sticks: FloatParam,
    #[id = "dynamics"]
    dynamics: FloatParam,
    #[id = "kick_level"]
    kick_level: FloatParam,
    #[id = "snare_level"]
    snare_level: FloatParam,
    #[id = "tom_level"]
    tom_level: FloatParam,
    #[id = "hat_level"]
    hat_level: FloatParam,
    #[id = "cymbal_level"]
    cymbal_level: FloatParam,
    #[id = "width"]
    width: FloatParam,
    #[id = "room"]
    room: FloatParam,
    #[id = "decay"]
    decay: FloatParam,
}

impl Default for DrumsParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            kick_tune: linear("Kick Tune", d.kick_tune, -12.00, 12.00, " st"),
            kick_length: skewed("Kick Length", d.kick_length, 0.200, 3.00, "x"),
            kick_click: percent("Kick Beater", d.kick_click, 1.0),
            snare_tune: linear("Snare Tune", d.snare_tune, -12.00, 12.00, " st"),
            snare_length: skewed("Snare Length", d.snare_length, 0.200, 3.00, "x"),
            snare_wires: percent("Snare Wires", d.snare_wires, 1.0),
            tom_tune: linear("Tom Tune", d.tom_tune, -12.00, 12.00, " st"),
            tom_length: skewed("Tom Length", d.tom_length, 0.200, 3.00, "x"),
            tom_bend: percent("Tom Pitch Drop", d.tom_bend, 1.0),
            hat_tune: linear("Hat Tune", d.hat_tune, -12.00, 12.00, " st"),
            hat_length: skewed("Hat Length", d.hat_length, 0.200, 3.00, "x"),
            cymbal_size: linear("Cymbal Size", d.cymbal_size, -12.00, 12.00, " st"),
            cymbal_length: skewed("Cymbal Length", d.cymbal_length, 0.200, 3.00, "x"),
            cymbal_wash: percent("Cymbal Wash", d.cymbal_wash, 1.0),
            sticks: percent("Stick Hardness", d.sticks, 1.0),
            dynamics: percent("Dynamics", d.dynamics, 1.0),
            kick_level: decibels("Kick Level", 0.0, -40.0, 12.0),
            snare_level: decibels("Snare Level", 0.0, -40.0, 12.0),
            tom_level: decibels("Tom Level", 0.0, -40.0, 12.0),
            hat_level: decibels("Hat Level", 0.0, -40.0, 12.0),
            cymbal_level: decibels("Cymbal Level", 0.0, -40.0, 12.0),
            width: percent("Stereo Width", d.width, 1.5),
            room: percent("Room", d.room, 1.0),
            decay: skewed("Room Decay", d.decay, 0.150, 4.00, " s"),
        }
    }
}

fn settings(p: &DrumsParams) -> Settings {
    Settings {
        gain: gain(p.gain.value()),
        kick_tune: p.kick_tune.value(),
        kick_length: p.kick_length.value(),
        kick_click: p.kick_click.value(),
        snare_tune: p.snare_tune.value(),
        snare_length: p.snare_length.value(),
        snare_wires: p.snare_wires.value(),
        tom_tune: p.tom_tune.value(),
        tom_length: p.tom_length.value(),
        tom_bend: p.tom_bend.value(),
        hat_tune: p.hat_tune.value(),
        hat_length: p.hat_length.value(),
        cymbal_size: p.cymbal_size.value(),
        cymbal_length: p.cymbal_length.value(),
        cymbal_wash: p.cymbal_wash.value(),
        sticks: p.sticks.value(),
        dynamics: p.dynamics.value(),
        kick_level: gain(p.kick_level.value()),
        snare_level: gain(p.snare_level.value()),
        tom_level: gain(p.tom_level.value()),
        hat_level: gain(p.hat_level.value()),
        cymbal_level: gain(p.cymbal_level.value()),
        width: p.width.value(),
        room: p.room.value(),
        decay: p.decay.value(),
    }
}

pub struct Drums(Engine);

impl Instrument for Drums {
    type Settings = DrumsParams;

    const NAME: &'static str = "ZestKeys Drums";
    const DESCRIPTION: &'static str = "Physically modelled drum kit";
    const ABOUT: &'static str = "Full kit";
    const CLAP_ID: &'static str = "zestkeys.drums";
    const VST3_ID: [u8; 16] = *b"ZestKeysDrums001";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Studio Kit",
            values: &[],
        },
        Preset {
            name: "Tight Funk",
            values: &[
                ("snare_tune", 3.0),
                ("snare_length", 0.6),
                ("kick_length", 0.6),
                ("tom_length", 0.6),
                ("hat_length", 0.7),
                ("room", 0.1),
            ],
        },
        Preset {
            name: "Big Rock",
            values: &[
                ("kick_tune", -2.0),
                ("kick_click", 0.7),
                ("snare_tune", -2.0),
                ("snare_length", 1.5),
                ("tom_tune", -3.0),
                ("tom_length", 1.5),
                ("room", 0.6),
                ("decay", 1.4),
            ],
        },
        Preset {
            name: "Jazz Brushes Room",
            values: &[
                ("sticks", 0.1),
                ("kick_tune", 5.0),
                ("kick_length", 1.6),
                ("snare_tune", 3.0),
                ("snare_wires", 0.45),
                ("tom_tune", 5.0),
                ("cymbal_size", 2.0),
                ("cymbal_wash", 0.8),
                ("room", 0.35),
            ],
        },
        Preset {
            name: "Metal",
            values: &[
                ("kick_click", 1.0),
                ("kick_length", 0.5),
                ("snare_tune", 1.0),
                ("snare_length", 1.1),
                ("sticks", 0.9),
                ("tom_length", 0.8),
                ("dynamics", 0.3),
                ("room", 0.3),
            ],
        },
        Preset {
            name: "Lo-Fi Dry",
            values: &[
                ("kick_tune", -3.0),
                ("kick_length", 0.5),
                ("snare_tune", -4.0),
                ("snare_length", 0.5),
                ("hat_length", 0.5),
                ("cymbal_length", 0.4),
                ("width", 0.3),
                ("room", 0.03),
            ],
        },
        Preset {
            name: "Arena",
            values: &[
                ("room", 1.0),
                ("decay", 3.0),
                ("snare_length", 1.6),
                ("tom_length", 1.8),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Drums",
            accent: [0.42, 0.72, 0.86],
            scene: Scene::Pads { names: &PADS },
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![Page {
                title: "Drums",
                sections: vec![
                    Section {
                        title: "Kick",
                        columns: 4,
                        controls: vec![
                            Knob("kick_tune", "Tune"),
                            Knob("kick_length", "Length"),
                            Knob("kick_click", "Beater"),
                            Knob("kick_level", "Level"),
                        ],
                    },
                    Section {
                        title: "Snare",
                        columns: 4,
                        controls: vec![
                            Knob("snare_tune", "Tune"),
                            Knob("snare_length", "Length"),
                            Knob("snare_wires", "Wires"),
                            Knob("snare_level", "Level"),
                        ],
                    },
                    Section {
                        title: "Toms",
                        columns: 4,
                        controls: vec![
                            Knob("tom_tune", "Tune"),
                            Knob("tom_length", "Length"),
                            Knob("tom_bend", "Pitch drop"),
                            Knob("tom_level", "Level"),
                        ],
                    },
                    Section {
                        title: "Hi-hat",
                        columns: 3,
                        controls: vec![
                            Knob("hat_tune", "Tune"),
                            Knob("hat_length", "Length"),
                            Knob("hat_level", "Level"),
                        ],
                    },
                    Section {
                        title: "Cymbals",
                        columns: 4,
                        controls: vec![
                            Knob("cymbal_size", "Size"),
                            Knob("cymbal_length", "Length"),
                            Knob("cymbal_wash", "Wash"),
                            Knob("cymbal_level", "Level"),
                        ],
                    },
                    Section {
                        title: "Kit and room",
                        columns: 6,
                        controls: vec![
                            Knob("sticks", "Sticks"),
                            Knob("dynamics", "Dynamics"),
                            Knob("width", "Width"),
                            Knob("room", "Room"),
                            Knob("decay", "Decay"),
                            Knob("gain", "Volume"),
                        ],
                    },
                ],
            }],
        }
    }

    fn create(sample_rate: f32, params: &DrumsParams) -> Self {
        Drums(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &DrumsParams) {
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

    fn note_off(&mut self, _channel: u8, _key: u8) {}

    fn control(&mut self, _channel: u8, cc: u8, value: f32) {
        match cc {
            4 => self.0.hat_pedal(value),
            120 => self.0.reset(),
            _ => {}
        }
    }

    fn glow(&self, _manual: usize, _key: u8) -> f32 {
        0.0
    }

    fn detail(&self, index: usize) -> f32 {
        if index < PADS.len() {
            self.0.pad(index)
        } else {
            0.0
        }
    }
}

pub type ZestDrums = Shell<Drums>;

nice_export_clap!(ZestDrums);
nice_export_vst3!(ZestDrums);
