use zestkeys_engine::piano::{Engine, FIRST_KEY, KEYS, LAST_KEY, Mics, Settings};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell};

#[derive(Params)]
pub struct PianoParams {
    #[id = "gain"]
    gain: FloatParam,
    #[id = "hardness"]
    hardness: FloatParam,
    #[id = "brightness"]
    brightness: FloatParam,
    #[id = "dynamics"]
    dynamics: FloatParam,
    #[id = "strike"]
    strike: FloatParam,
    #[id = "detune"]
    detune: FloatParam,
    #[id = "sustain"]
    sustain: FloatParam,
    #[id = "size"]
    size: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "resonance"]
    resonance: FloatParam,
    #[id = "duplex"]
    duplex: FloatParam,
    #[id = "body"]
    body: FloatParam,
    #[id = "noise"]
    noise: FloatParam,
    #[id = "pedal_noise"]
    pedal_noise: FloatParam,
    #[id = "width"]
    width: FloatParam,
    #[id = "room"]
    room: FloatParam,
    #[id = "mic_across"]
    mic_across: FloatParam,
    #[id = "mic_along"]
    mic_along: FloatParam,
    #[id = "mic_height"]
    mic_height: FloatParam,
    #[id = "mic_spacing"]
    mic_spacing: FloatParam,
}

impl Default for PianoParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            hardness: linear("Hammer Hardness", d.hardness, -1.0, 1.0, ""),
            brightness: linear("Brightness", d.brightness, -1.0, 1.0, ""),
            dynamics: percent("Dynamics", d.dynamics, 1.0),
            strike: linear("Strike Point", d.strike, 0.4, 2.0, "x"),
            detune: skewed("Unison Detune", d.detune, 0.0, 12.0, "x"),
            sustain: skewed("Decay Length", d.sustain, 0.25, 3.0, "x"),
            size: percent("Piano Size", d.size, 1.0),
            tuning: linear("Concert Pitch", d.tuning, 415.0, 466.0, " Hz"),
            resonance: percent("Sympathetic Resonance", d.resonance, 3.0),
            duplex: percent("Duplex Scale", d.duplex, 3.0),
            body: percent("Soundboard", d.body, 1.0),
            noise: percent("Mechanical Noise", d.noise, 3.0),
            pedal_noise: percent("Pedal Noise", d.pedal, 3.0),
            width: percent("Stereo Width", d.width, 1.5),
            room: percent("Room", d.room, 1.0),
            mic_across: linear("Mic Left/Right", d.mics.across, -1.5, 1.5, " m"),
            mic_along: linear("Mic Front/Back", d.mics.along, -1.5, 1.5, " m"),
            mic_height: linear("Mic Height", d.mics.height, 0.15, 3.0, " m"),
            mic_spacing: linear("Mic Spacing", d.mics.spacing, 0.0, 2.0, " m"),
        }
    }
}

fn settings(p: &PianoParams) -> Settings {
    Settings {
        gain: gain(p.gain.value()),
        hardness: p.hardness.value(),
        brightness: p.brightness.value(),
        dynamics: p.dynamics.value(),
        strike: p.strike.value(),
        detune: p.detune.value(),
        sustain: p.sustain.value(),
        size: p.size.value(),
        tuning: p.tuning.value(),
        resonance: p.resonance.value(),
        duplex: p.duplex.value(),
        body: p.body.value(),
        noise: p.noise.value(),
        pedal: p.pedal_noise.value(),
        width: p.width.value(),
        room: p.room.value(),
        mics: Mics {
            across: p.mic_across.value(),
            along: p.mic_along.value(),
            height: p.mic_height.value(),
            spacing: p.mic_spacing.value(),
        },
    }
}

pub struct Piano(Engine);

impl Instrument for Piano {
    type Settings = PianoParams;

    const NAME: &'static str = "ZestKeys Piano";
    const DESCRIPTION: &'static str = "Physically modelled piano";
    const ABOUT: &'static str = "Concert grand";
    const CLAP_ID: &'static str = "zestkeys.piano";
    const VST3_ID: [u8; 16] = *b"ZestKeysPiano001";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset { name: "Concert Grand", values: &[] },
        Preset {
            name: "Close and Intimate",
            values: &[
                ("mic_height", 0.35), ("mic_spacing", 0.9), ("room", 0.1), ("hardness", -0.3),
                ("noise", 1.3), ("body", 0.62),
            ],
        },
        Preset {
            name: "Bright Studio",
            values: &[
                ("hardness", 0.45), ("body", 0.5), ("mic_height", 0.6), ("room", 0.12),
                ("dynamics", 0.4),
            ],
        },
        Preset {
            name: "Felt",
            values: &[
                ("hardness", -1.0), ("brightness", 0.0), ("mic_height", 0.25), ("noise", 1.7), ("room", 0.2),
                ("sustain", 0.8), ("gain", 0.5), ("dynamics", 0.35),
            ],
        },
        Preset {
            name: "Cathedral",
            values: &[("room", 0.95), ("mic_height", 2.4), ("resonance", 1.6), ("sustain", 1.4)],
        },
        Preset {
            name: "Old Upright",
            values: &[
                ("size", 0.1), ("detune", 3.0), ("sustain", 0.6), ("body", 0.8), ("room", 0.15),
                ("noise", 1.4), ("width", 0.6),
            ],
        },
        Preset {
            name: "Honky-Tonk",
            values: &[
                ("detune", 8.0), ("hardness", 0.5), ("size", 0.2), ("sustain", 0.7),
                ("body", 0.55), ("room", 0.12),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Piano",
            accent: [0.93, 0.68, 0.32],
            scene: Scene::Strings,
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![Page {
                title: "Piano",
                sections: vec![
                    Section {
                        title: "Hammers",
                        columns: 5,
                        controls: vec![
                            Knob("hardness", "Hardness"),
                            Knob("strike", "Strike point"),
                            Knob("dynamics", "Dynamics"),
                            Knob("noise", "Action noise"),
                            Knob("pedal_noise", "Pedal noise"),
                        ],
                    },
                    Section {
                        title: "Strings",
                        columns: 6,
                        controls: vec![
                            Knob("sustain", "Decay"),
                            Knob("detune", "Unison detune"),
                            Knob("size", "Piano size"),
                            Knob("resonance", "Resonance"),
                            Knob("duplex", "Duplex"),
                            Knob("tuning", "Pitch"),
                        ],
                    },
                    Section {
                        title: "Soundboard",
                        columns: 1,
                        controls: vec![Knob("body", "Board mix")],
                    },
                    Section {
                        title: "Microphones",
                        columns: 5,
                        controls: vec![
                            Knob("mic_height", "Height"),
                            Knob("mic_along", "Front / back"),
                            Knob("mic_across", "Left / right"),
                            Knob("mic_spacing", "Spacing"),
                            Knob("width", "Width"),
                        ],
                    },
                    Section {
                        title: "Output",
                        columns: 3,
                        controls: vec![Knob("brightness", "Brightness"), Knob("room", "Room"), Knob("gain", "Volume")],
                    },
                ],
            }],
        }
    }

    fn create(sample_rate: f32, params: &PianoParams) -> Self {
        Piano(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &PianoParams) {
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
            64 => self.0.sustain_pedal(value),
            66 => self.0.sostenuto_pedal(value),
            67 => self.0.soft_pedal(value),
            120 => self.0.reset(),
            123 => self.0.all_notes_off(),
            _ => {}
        }
    }

    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.0.render(left, right);
    }

    fn glow(&self, _manual: usize, key: u8) -> f32 {
        match key.checked_sub(FIRST_KEY) {
            Some(k) if (k as usize) < KEYS => {
                let db = 20.0 * (self.0.level(k as usize) + 1.0e-9).log10();
                ((db + 30.0) / 60.0).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    fn voices(&self) -> usize {
        self.0.active_voices()
    }
}

pub type ZestPiano = Shell<Piano>;

nice_export_clap!(ZestPiano);
nice_export_vst3!(ZestPiano);
