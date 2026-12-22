use zestkeys_engine::pad::{Engine, FIRST_KEY, LAST_KEY, Settings};
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell, TRACE};

#[derive(Params)]
pub struct PadParams {
    #[id = "gain"]
    gain: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "warm"]
    warm: FloatParam,
    #[id = "choir"]
    choir: FloatParam,
    #[id = "glass"]
    glass: FloatParam,
    #[id = "air"]
    air: FloatParam,
    #[id = "deep"]
    deep: FloatParam,
    #[id = "shimmer"]
    shimmer: FloatParam,
    #[id = "detune"]
    detune: FloatParam,
    #[id = "vowel"]
    vowel: FloatParam,
    #[id = "brightness"]
    brightness: FloatParam,
    #[id = "resonance"]
    resonance: FloatParam,
    #[id = "opening"]
    opening: FloatParam,
    #[id = "motion"]
    motion: FloatParam,
    #[id = "motion_rate"]
    motion_rate: FloatParam,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "velocity"]
    velocity: FloatParam,
    #[id = "ensemble"]
    ensemble: FloatParam,
    #[id = "space"]
    space: FloatParam,
    #[id = "decay"]
    decay: FloatParam,
    #[id = "tone"]
    tone: FloatParam,
    #[id = "width"]
    width: FloatParam,
}

impl Default for PadParams {
    fn default() -> Self {
        let d = Settings::default();
        Self {
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 415.00, 466.00, " Hz"),
            warm: percent("Warm Strings", d.warm, 1.0),
            choir: percent("Choir", d.choir, 1.0),
            glass: percent("Glass", d.glass, 1.0),
            air: percent("Air", d.air, 1.0),
            deep: percent("Deep", d.deep, 1.0),
            shimmer: percent("Shimmer", d.shimmer, 1.0),
            detune: percent("Detune", d.detune, 1.0),
            vowel: percent("Vowel", d.vowel, 1.0),
            brightness: percent("Brightness", d.brightness, 1.0),
            resonance: percent("Resonance", d.resonance, 1.0),
            opening: percent("Slow Opening", d.opening, 1.0),
            motion: percent("Motion", d.motion, 1.0),
            motion_rate: percent("Motion Speed", d.motion_rate, 1.0),
            attack: skewed("Attack", d.attack, 0.0050, 10.00, " s"),
            release: skewed("Release", d.release, 0.0500, 15.00, " s"),
            velocity: percent("Velocity", d.velocity, 1.0),
            ensemble: percent("Ensemble", d.ensemble, 1.0),
            space: percent("Space", d.space, 1.0),
            decay: skewed("Space Decay", d.decay, 0.5000, 25.00, " s"),
            tone: percent("Space Tone", d.tone, 1.0),
            width: percent("Stereo Width", d.width, 1.5),
        }
    }
}

fn settings(p: &PadParams) -> Settings {
    Settings {
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        warm: p.warm.value(),
        choir: p.choir.value(),
        glass: p.glass.value(),
        air: p.air.value(),
        deep: p.deep.value(),
        shimmer: p.shimmer.value(),
        detune: p.detune.value(),
        vowel: p.vowel.value(),
        brightness: p.brightness.value(),
        resonance: p.resonance.value(),
        opening: p.opening.value(),
        motion: p.motion.value(),
        motion_rate: p.motion_rate.value(),
        attack: p.attack.value(),
        release: p.release.value(),
        velocity: p.velocity.value(),
        ensemble: p.ensemble.value(),
        space: p.space.value(),
        decay: p.decay.value(),
        tone: p.tone.value(),
        width: p.width.value(),
    }
}

pub struct Pad(Engine);

impl Instrument for Pad {
    type Settings = PadParams;

    const NAME: &'static str = "ZestKeys Pad";
    const DESCRIPTION: &'static str = "Evolving layered pad synthesizer";
    const CLAP_ID: &'static str = "zestkeys.pad";
    const VST3_ID: [u8; 16] = *b"ZestKeysPadSyn01";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain")];
    const PRESETS: &'static [Preset] = &[
        Preset {
            name: "Aurora",
            values: &[],
        },
        Preset {
            name: "Warm Blanket",
            values: &[
                ("warm", 1.0),
                ("choir", 0.05),
                ("glass", 0.05),
                ("air", 0.05),
                ("shimmer", 0.0),
                ("brightness", 0.32),
                ("opening", 0.5),
                ("deep", 0.45),
            ],
        },
        Preset {
            name: "Cathedral Choir",
            values: &[
                ("warm", 0.15),
                ("choir", 1.0),
                ("glass", 0.05),
                ("air", 0.2),
                ("shimmer", 0.1),
                ("vowel", 0.45),
                ("space", 0.75),
                ("decay", 9.0),
                ("attack", 0.7),
            ],
        },
        Preset {
            name: "Glass Garden",
            values: &[
                ("warm", 0.1),
                ("choir", 0.0),
                ("glass", 1.0),
                ("air", 0.15),
                ("deep", 0.1),
                ("shimmer", 0.4),
                ("motion", 0.9),
                ("attack", 0.25),
                ("space", 0.65),
                ("decay", 8.0),
            ],
        },
        Preset {
            name: "Shimmer Sky",
            values: &[
                ("warm", 0.35),
                ("choir", 0.15),
                ("glass", 0.3),
                ("air", 0.2),
                ("shimmer", 1.0),
                ("space", 0.85),
                ("decay", 14.0),
                ("attack", 1.8),
                ("release", 5.0),
            ],
        },
        Preset {
            name: "Dark Matter",
            values: &[
                ("warm", 0.9),
                ("choir", 0.35),
                ("glass", 0.0),
                ("air", 0.1),
                ("deep", 0.9),
                ("shimmer", 0.0),
                ("brightness", 0.18),
                ("vowel", 0.05),
                ("resonance", 0.5),
                ("motion", 0.8),
                ("release", 5.0),
            ],
        },
        Preset {
            name: "Vintage Strings",
            values: &[
                ("warm", 1.0),
                ("choir", 0.0),
                ("glass", 0.0),
                ("air", 0.02),
                ("deep", 0.1),
                ("shimmer", 0.0),
                ("brightness", 0.6),
                ("opening", 0.0),
                ("attack", 0.35),
                ("release", 0.9),
                ("ensemble", 0.9),
                ("space", 0.3),
                ("motion", 0.2),
            ],
        },
        Preset {
            name: "Breath of Wind",
            values: &[
                ("warm", 0.15),
                ("choir", 0.3),
                ("glass", 0.1),
                ("air", 1.0),
                ("deep", 0.2),
                ("shimmer", 0.2),
                ("motion", 0.9),
                ("motion_rate", 0.4),
                ("attack", 2.0),
                ("space", 0.7),
            ],
        },
        Preset {
            name: "Soft Keys Bed",
            values: &[
                ("attack", 0.03),
                ("release", 1.4),
                ("warm", 0.55),
                ("glass", 0.55),
                ("choir", 0.1),
                ("brightness", 0.4),
                ("opening", 0.1),
                ("space", 0.4),
            ],
        },
        Preset {
            name: "Slow Horizon",
            values: &[
                ("attack", 6.0),
                ("release", 10.0),
                ("opening", 1.0),
                ("motion", 0.8),
                ("motion_rate", 0.1),
                ("space", 0.8),
                ("decay", 16.0),
                ("brightness", 0.6),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Pad",
            accent: [0.72, 0.56, 0.95],
            scene: Scene::Scope,
            range: (FIRST_KEY, LAST_KEY),
            manuals: &[],
            pages: vec![Page {
                title: "Pad",
                sections: vec![
                    Section {
                        title: "Layers",
                        columns: 6,
                        controls: vec![
                            Knob("warm", "Warm"),
                            Knob("choir", "Choir"),
                            Knob("glass", "Glass"),
                            Knob("air", "Air"),
                            Knob("deep", "Deep"),
                            Knob("shimmer", "Shimmer"),
                        ],
                    },
                    Section {
                        title: "Tone",
                        columns: 5,
                        controls: vec![
                            Knob("brightness", "Brightness"),
                            Knob("resonance", "Resonance"),
                            Knob("opening", "Opening"),
                            Knob("detune", "Detune"),
                            Knob("vowel", "Vowel"),
                        ],
                    },
                    Section {
                        title: "Motion",
                        columns: 2,
                        controls: vec![Knob("motion", "Amount"), Knob("motion_rate", "Speed")],
                    },
                    Section {
                        title: "Shape",
                        columns: 3,
                        controls: vec![
                            Knob("attack", "Attack"),
                            Knob("release", "Release"),
                            Knob("velocity", "Velocity"),
                        ],
                    },
                    Section {
                        title: "Space",
                        columns: 5,
                        controls: vec![
                            Knob("ensemble", "Ensemble"),
                            Knob("space", "Space"),
                            Knob("decay", "Decay"),
                            Knob("tone", "Tone"),
                            Knob("width", "Width"),
                        ],
                    },
                    Section {
                        title: "Output",
                        columns: 2,
                        controls: vec![Knob("tuning", "Pitch"), Knob("gain", "Volume")],
                    },
                ],
            }],
        }
    }

    fn create(sample_rate: f32, params: &PadParams) -> Self {
        Pad(Engine::new(sample_rate, settings(params)))
    }

    fn update(&mut self, params: &PadParams) {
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

pub type ZestPad = Shell<Pad>;

nice_export_clap!(ZestPad);
nice_export_vst3!(ZestPad);
