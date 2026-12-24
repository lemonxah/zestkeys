use zestkeys_engine::bowed::{Engine, FIRST_KEY, LAST_KEY, Model, Settings};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell};

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
pub enum Bowed {
    #[id = "violin"]
    #[name = "Violin"]
    Violin,
    #[id = "viola"]
    #[name = "Viola"]
    Viola,
    #[id = "cello"]
    #[name = "Cello"]
    Cello,
    #[id = "bass"]
    #[name = "Double bass"]
    Bass,
}

#[derive(Params)]
pub struct StringsParams {
    #[id = "model"]
    model: EnumParam<Bowed>,
    #[id = "plucked"]
    plucked: BoolParam,
    #[id = "legato"]
    legato: BoolParam,
    #[id = "gain"]
    gain: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "pressure"]
    pressure: FloatParam,
    #[id = "position"]
    position: FloatParam,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "dynamics"]
    dynamics: FloatParam,
    #[id = "grain"]
    grain: FloatParam,
    #[id = "vibrato"]
    vibrato: FloatParam,
    #[id = "vibrato_rate"]
    vibrato_rate: FloatParam,
    #[id = "vibrato_delay"]
    vibrato_delay: FloatParam,
    #[id = "vibrato_held"]
    vibrato_held: BoolParam,
    #[id = "glide"]
    glide: FloatParam,
    #[id = "players"]
    players: IntParam,
    #[id = "spread"]
    spread: FloatParam,
    #[id = "brightness"]
    brightness: FloatParam,
    #[id = "ring"]
    ring: FloatParam,
    #[id = "distance"]
    distance: FloatParam,
    #[id = "width"]
    width: FloatParam,
    #[id = "room"]
    room: FloatParam,
}

impl Default for StringsParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            model: EnumParam::new("Instrument", Bowed::Violin),
            plucked: BoolParam::new("Pizzicato", d.plucked),
            legato: BoolParam::new("Legato", d.legato),
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 415.00, 466.00, " Hz"),
            pressure: percent("Bow Pressure", d.pressure, 1.0),
            position: percent("Bow Position", d.position, 1.0),
            attack: skewed("Attack", d.attack, 0.004, 1.00, " s"),
            release: skewed("Release", d.release, 0.020, 1.50, " s"),
            dynamics: percent("Dynamics", d.dynamics, 1.0),
            grain: percent("Bow Noise", d.grain, 1.0),
            vibrato: percent("Vibrato Depth", d.vibrato, 1.0),
            vibrato_rate: linear("Vibrato Rate", d.vibrato_rate, 3.00, 9.00, " Hz"),
            vibrato_delay: linear("Vibrato Delay", d.vibrato_delay, 0.00, 1.50, " s"),
            vibrato_held: BoolParam::new("Vibrato On Held Notes", d.vibrato_held),
            glide: skewed("Glide", d.glide, 0.005, 0.60, " s"),
            players: IntParam::new(
                "Players",
                d.players as i32,
                IntRange::Linear { min: 1, max: 8 },
            ),
            spread: percent("Ensemble Spread", d.spread, 1.0),
            brightness: percent("Brightness", d.brightness, 1.0),
            ring: percent("String Ring", d.ring, 1.0),
            distance: linear("Mic Distance", d.distance, 0.20, 2.50, " m"),
            width: percent("Stereo Width", d.width, 1.5),
            room: percent("Room", d.room, 1.0),
        }
    }
}

fn settings(p: &StringsParams) -> Settings {
    Settings {
        model: match p.model.value() {
            Bowed::Violin => Model::Violin,
            Bowed::Viola => Model::Viola,
            Bowed::Cello => Model::Cello,
            Bowed::Bass => Model::Bass,
        },
        plucked: p.plucked.value(),
        legato: p.legato.value(),
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        pressure: p.pressure.value(),
        position: p.position.value(),
        attack: p.attack.value(),
        release: p.release.value(),
        dynamics: p.dynamics.value(),
        grain: p.grain.value(),
        vibrato: p.vibrato.value(),
        vibrato_rate: p.vibrato_rate.value(),
        vibrato_delay: p.vibrato_delay.value(),
        vibrato_held: p.vibrato_held.value(),
        glide: p.glide.value(),
        players: p.players.value() as u8,
        spread: p.spread.value(),
        brightness: p.brightness.value(),
        ring: p.ring.value(),
        distance: p.distance.value(),
        width: p.width.value(),
        room: p.room.value(),
    }
}

pub struct Strings(Engine);

impl Instrument for Strings {
    type Settings = StringsParams;

    const NAME: &'static str = "ZestKeys Strings";
    const DESCRIPTION: &'static str = "Physically modelled violin, viola, cello and double bass";
    const ABOUT: &'static str = "Violin to double bass";
    const CLAP_ID: &'static str = "zestkeys.strings";
    const VST3_ID: [u8; 16] = *b"ZestKeysStrings1";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Solo Violin",
            values: &[],
        },
        Preset {
            name: "Expressive Violin",
            values: &[
                ("legato", 1.0),
                ("vibrato", 0.5),
                ("vibrato_rate", 6.0),
                ("attack", 0.09),
                ("room", 0.4),
                ("gain", 3.8),
            ],
        },
        Preset {
            name: "Solo Viola",
            values: &[("model", 1.0),
                ("gain", -5.5),
            ],
        },
        Preset {
            name: "Solo Cello",
            values: &[
                ("model", 2.0),
                ("vibrato_rate", 5.1),
                ("attack", 0.09),
                ("room", 0.35),
                ("gain", -4.9),
            ],
        },
        Preset {
            name: "Legato Cello",
            values: &[
                ("model", 2.0),
                ("legato", 1.0),
                ("vibrato", 0.5),
                ("vibrato_rate", 5.0),
                ("attack", 0.12),
                ("room", 0.45),
                ("gain", 0.7),
            ],
        },
        Preset {
            name: "Double Bass",
            values: &[("model", 3.0), ("vibrato", 0.2), ("attack", 0.1),
                ("gain", -1.8),
            ],
        },
        Preset {
            name: "Violin Section",
            values: &[
                ("players", 6.0),
                ("spread", 0.7),
                ("attack", 0.14),
                ("release", 0.3),
                ("room", 0.5),
                ("gain", -5.3),
            ],
        },
        Preset {
            name: "Cello Section",
            values: &[
                ("model", 2.0),
                ("players", 5.0),
                ("spread", 0.7),
                ("attack", 0.16),
                ("release", 0.35),
                ("room", 0.5),
                ("gain", -10.3),
            ],
        },
        Preset {
            name: "Pizzicato Violins",
            values: &[("plucked", 1.0), ("players", 4.0), ("room", 0.4),
                ("gain", 9.2),
            ],
        },
        Preset {
            name: "Pizzicato Bass",
            values: &[
                ("model", 3.0),
                ("plucked", 1.0),
                ("ring", 0.7),
                ("room", 0.2),
                ("gain", 3.2),
            ],
        },
        Preset {
            name: "Tight Spiccato",
            values: &[
                ("attack", 0.012),
                ("release", 0.05),
                ("vibrato", 0.05),
                ("pressure", 0.45),
                ("gain", -2.0),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Strings",
            accent: [0.80, 0.33, 0.30],
            scene: Scene::Frets {
                open: &[55, 62, 69, 76],
            },
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![Page {
                title: "Strings",
                sections: vec![
                    Section {
                        title: "Instrument",
                        columns: 2,
                        controls: vec![Choice("model", "Instrument"), Knob("players", "Players")],
                    },
                    Section {
                        title: "Style",
                        columns: 2,
                        controls: vec![Switch("legato", "Legato"), Switch("plucked", "Pizzicato")],
                    },
                    Section {
                        title: "Bow",
                        columns: 4,
                        controls: vec![
                            Knob("pressure", "Pressure"),
                            Knob("position", "Position"),
                            Knob("grain", "Bow noise"),
                            Knob("dynamics", "Dynamics"),
                        ],
                    },
                    Section {
                        title: "Shape",
                        columns: 3,
                        controls: vec![
                            Knob("attack", "Attack"),
                            Knob("release", "Release"),
                            Knob("glide", "Glide"),
                        ],
                    },
                    Section {
                        title: "Vibrato",
                        columns: 4,
                        controls: vec![
                            Knob("vibrato", "Depth"),
                            Knob("vibrato_rate", "Rate"),
                            Knob("vibrato_delay", "Delay"),
                            Switch("vibrato_held", "On held notes"),
                        ],
                    },
                    Section {
                        title: "Strings",
                        columns: 4,
                        controls: vec![
                            Knob("brightness", "Brightness"),
                            Knob("ring", "Ring"),
                            Knob("spread", "Spread"),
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
            }],
        }
    }

    fn create(sample_rate: f32, params: &StringsParams) -> Self {
        Strings(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &StringsParams) {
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
            121 => {
                self.0.mod_wheel(0.0);
                self.0.aftertouch(0.0);
                self.0.set_expression(1.0);
            }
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

    fn glow(&self, _manual: usize, _key: u8) -> f32 {
        0.0
    }

    fn detail(&self, index: usize) -> f32 {
        if index < 4 { self.0.string(index) } else { 0.0 }
    }
}

pub type ZestStrings = Shell<Strings>;

nice_export_clap!(ZestStrings);
nice_export_vst3!(ZestStrings);
