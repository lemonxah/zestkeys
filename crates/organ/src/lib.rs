use zestkeys_engine::organ::{
    DIVISIONS, Division, Engine, FIRST_KEY, KEYS, LAST_KEY, STOPS, Settings, Temperament,
};
use zestkeys_engine::tonewheel;
use zestkeys_shell::nice_plug;
use zestkeys_shell::nice_plug::params::internals::ParamPtr;
use zestkeys_shell::nice_plug::prelude::*;
use zestkeys_shell::params::{decibels, gain, linear, percent, skewed};
use zestkeys_shell::{Control::*, Instrument, Layout, Page, Preset, Scene, Section, Shell};

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
enum Tuning {
    #[id = "equal"]
    Equal,
    #[id = "vallotti"]
    Vallotti,
    #[id = "werckmeister"]
    #[name = "Werckmeister"]
    Werckmeister,
    #[id = "kirnberger"]
    Kirnberger,
    #[id = "meantone"]
    Meantone,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
enum Keyboard {
    #[id = "single"]
    #[name = "One keyboard"]
    Single,
    #[id = "split"]
    #[name = "Bass pedals"]
    Split,
    #[id = "channels"]
    #[name = "By channel"]
    Channels,
}

#[derive(Enum, Clone, Copy, PartialEq, Eq)]
enum Family {
    #[id = "pipes"]
    #[name = "Pipe organ"]
    Pipes,
    #[id = "drawbars"]
    #[name = "Drawbar organ"]
    Drawbars,
}

struct StopParams {
    on: Vec<BoolParam>,
    level: Vec<FloatParam>,
}

unsafe impl Params for StopParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        STOPS
            .iter()
            .enumerate()
            .flat_map(|(i, s)| {
                let group = format!("Stops/{}", s.division.name());
                [
                    (format!("{}_on", s.id), self.on[i].as_ptr(), group.clone()),
                    (format!("{}_db", s.id), self.level[i].as_ptr(), group),
                ]
            })
            .collect()
    }
}

#[derive(Params)]
pub struct OrganParams {
    #[nested]
    stops: StopParams,
    #[id = "family"]
    family: EnumParam<Family>,
    #[id = "bar1"]
    bar1: FloatParam,
    #[id = "bar2"]
    bar2: FloatParam,
    #[id = "bar3"]
    bar3: FloatParam,
    #[id = "bar4"]
    bar4: FloatParam,
    #[id = "bar5"]
    bar5: FloatParam,
    #[id = "bar6"]
    bar6: FloatParam,
    #[id = "bar7"]
    bar7: FloatParam,
    #[id = "bar8"]
    bar8: FloatParam,
    #[id = "bar9"]
    bar9: FloatParam,
    #[id = "tw_percussion"]
    tw_percussion: FloatParam,
    #[id = "tw_click"]
    tw_click: FloatParam,
    #[id = "tw_edge"]
    tw_edge: FloatParam,
    #[id = "tw_leak"]
    tw_leak: FloatParam,
    #[id = "tw_chorus"]
    tw_chorus: FloatParam,
    #[id = "tw_drive"]
    tw_drive: FloatParam,
    #[id = "tw_rotary"]
    tw_rotary: FloatParam,
    #[id = "tw_cabin"]
    tw_cabin: FloatParam,
    #[id = "tw_third"]
    tw_third: BoolParam,
    #[id = "tw_long"]
    tw_long: BoolParam,
    #[id = "tw_fast"]
    tw_fast: BoolParam,
    #[id = "keyboard"]
    keyboard: EnumParam<Keyboard>,
    #[id = "sw_gt"]
    swell_to_great: BoolParam,
    #[id = "po_gt"]
    positive_to_great: BoolParam,
    #[id = "sw_po"]
    swell_to_positive: BoolParam,
    #[id = "gt_pd"]
    great_to_pedal: BoolParam,
    #[id = "sw_pd"]
    swell_to_pedal: BoolParam,
    #[id = "sw_oct"]
    swell_octave: BoolParam,
    #[id = "trem_gt"]
    tremulant_great: BoolParam,
    #[id = "trem_sw"]
    tremulant_swell: BoolParam,
    #[id = "trem_po"]
    tremulant_positive: BoolParam,
    #[id = "temperament"]
    temperament: EnumParam<Tuning>,
    #[id = "gain"]
    gain: FloatParam,
    #[id = "tuning"]
    tuning: FloatParam,
    #[id = "brightness"]
    brightness: FloatParam,
    #[id = "scale"]
    scale: FloatParam,
    #[id = "reed"]
    reed: FloatParam,
    #[id = "chiff"]
    chiff: FloatParam,
    #[id = "speech"]
    speech: FloatParam,
    #[id = "detune"]
    detune: FloatParam,
    #[id = "breath"]
    breath: FloatParam,
    #[id = "action"]
    action: FloatParam,
    #[id = "wind"]
    wind: FloatParam,
    #[id = "trem_rate"]
    tremulant_rate: FloatParam,
    #[id = "trem_depth"]
    tremulant_depth: FloatParam,
    #[id = "expression"]
    expression: FloatParam,
    #[id = "width"]
    width: FloatParam,
    #[id = "room"]
    room: FloatParam,
    #[id = "decay"]
    decay: FloatParam,
    #[id = "warmth"]
    warmth: FloatParam,
}

impl Default for OrganParams {
    fn default() -> Self {
        let d = Settings::default();
        let t = tonewheel::Settings::default();
        Self {
            stops: StopParams {
                on: STOPS
                    .iter()
                    .map(|s| {
                        let name = format!("{} {} {}\u{2032}", s.division.name(), s.name, s.feet);
                        BoolParam::new(name, s.default)
                    })
                    .collect(),
                level: STOPS
                    .iter()
                    .map(|s| {
                        let name = format!("{} {} Level", s.division.name(), s.name);
                        decibels(&name, 0.0, -18.0, 9.0)
                    })
                    .collect(),
            },
            family: EnumParam::new("Organ Type", Family::Pipes),
            bar1: percent("Drawbar 16\u{2032}", t.bars[0], 1.0),
            bar2: percent("Drawbar 5 1/3\u{2032}", t.bars[1], 1.0),
            bar3: percent("Drawbar 8\u{2032}", t.bars[2], 1.0),
            bar4: percent("Drawbar 4\u{2032}", t.bars[3], 1.0),
            bar5: percent("Drawbar 2 2/3\u{2032}", t.bars[4], 1.0),
            bar6: percent("Drawbar 2\u{2032}", t.bars[5], 1.0),
            bar7: percent("Drawbar 1 3/5\u{2032}", t.bars[6], 1.0),
            bar8: percent("Drawbar 1 1/3\u{2032}", t.bars[7], 1.0),
            bar9: percent("Drawbar 1\u{2032}", t.bars[8], 1.0),
            tw_percussion: percent("Percussion", t.percussion, 1.0),
            tw_click: percent("Key Click", t.click, 1.0),
            tw_edge: percent("Reed Edge (Combo)", t.edge, 1.0),
            tw_leak: percent("Wheel Leakage", t.leak, 1.0),
            tw_chorus: percent("Scanner Chorus", t.chorus, 1.0),
            tw_drive: percent("Drive", t.drive, 1.0),
            tw_rotary: percent("Rotary Speaker", t.rotary, 1.0),
            tw_cabin: percent("Cabinet Room", t.room, 1.0),
            tw_third: BoolParam::new("Percussion Third", t.third),
            tw_long: BoolParam::new("Percussion Long", t.long),
            tw_fast: BoolParam::new("Rotary Fast", t.fast),
            keyboard: EnumParam::new("Keyboard Mode", Keyboard::Single),
            swell_to_great: BoolParam::new("Swell to Great", false),
            positive_to_great: BoolParam::new("Positive to Great", false),
            swell_to_positive: BoolParam::new("Swell to Positive", false),
            great_to_pedal: BoolParam::new("Great to Pedal", false),
            swell_to_pedal: BoolParam::new("Swell to Pedal", false),
            swell_octave: BoolParam::new("Swell Octave", false),
            tremulant_great: BoolParam::new("Great Tremulant", false),
            tremulant_swell: BoolParam::new("Swell Tremulant", false),
            tremulant_positive: BoolParam::new("Positive Tremulant", false),
            temperament: EnumParam::new("Temperament", Tuning::Equal),
            gain: decibels("Volume", 0.0, -40.0, 12.0),
            tuning: linear("Concert Pitch", d.tuning, 392.0, 490.0, " Hz"),
            brightness: linear("Brightness", d.brightness, -1.0, 1.0, ""),
            scale: linear("Pipe Width", d.scale, -8.0, 8.0, ""),
            reed: linear("Reed Edge", d.reed, -1.0, 1.0, ""),
            chiff: percent("Chiff", d.chiff, 3.0),
            speech: linear("Speech Time", d.speech, 0.3, 3.0, "x"),
            detune: percent("Pipe Drift", d.detune, 4.0),
            breath: percent("Breath Noise", d.breath, 4.0),
            action: percent("Key Action", d.action, 2.0),
            wind: percent("Wind Sag", d.wind, 1.5),
            tremulant_rate: linear("Tremulant Rate", d.tremulant_rate, 2.0, 9.0, " Hz"),
            tremulant_depth: percent("Tremulant Depth", d.tremulant_depth, 1.0),
            expression: percent("Swell Expression", d.expression, 1.0),
            width: percent("Stereo Width", d.width, 2.0),
            room: percent("Church Reverb", d.room, 1.0),
            decay: skewed("Reverb Decay", d.decay, 0.4, 10.0, " s"),
            warmth: percent("Reverb Warmth", d.warmth, 1.0),
        }
    }
}

fn settings(p: &OrganParams) -> Settings {
    Settings {
        stops: std::array::from_fn(|i| p.stops.on[i].value()),
        levels: std::array::from_fn(|i| p.stops.level[i].value()),
        gain: gain(p.gain.value()),
        temperament: match p.temperament.value() {
            Tuning::Equal => Temperament::Equal,
            Tuning::Vallotti => Temperament::Vallotti,
            Tuning::Werckmeister => Temperament::Werckmeister,
            Tuning::Kirnberger => Temperament::Kirnberger,
            Tuning::Meantone => Temperament::Meantone,
        },
        tremulant: [
            p.tremulant_great.value(),
            p.tremulant_swell.value(),
            p.tremulant_positive.value(),
        ],
        tuning: p.tuning.value(),
        brightness: p.brightness.value(),
        scale: p.scale.value(),
        reed: p.reed.value(),
        chiff: p.chiff.value(),
        speech: p.speech.value(),
        detune: p.detune.value(),
        breath: p.breath.value(),
        action: p.action.value(),
        wind: p.wind.value(),
        tremulant_rate: p.tremulant_rate.value(),
        tremulant_depth: p.tremulant_depth.value(),
        expression: p.expression.value(),
        width: p.width.value(),
        room: p.room.value(),
        decay: p.decay.value(),
        warmth: p.warmth.value(),
        swell_to_great: p.swell_to_great.value(),
        positive_to_great: p.positive_to_great.value(),
        swell_to_positive: p.swell_to_positive.value(),
        great_to_pedal: p.great_to_pedal.value(),
        swell_to_pedal: p.swell_to_pedal.value(),
        swell_octave: p.swell_octave.value(),
    }
}

fn wheels(p: &OrganParams) -> tonewheel::Settings {
    tonewheel::Settings {
        gain: gain(p.gain.value()),
        tuning: p.tuning.value(),
        bars: [
            p.bar1.value(),
            p.bar2.value(),
            p.bar3.value(),
            p.bar4.value(),
            p.bar5.value(),
            p.bar6.value(),
            p.bar7.value(),
            p.bar8.value(),
            p.bar9.value(),
        ],
        percussion: p.tw_percussion.value(),
        click: p.tw_click.value(),
        edge: p.tw_edge.value(),
        leak: p.tw_leak.value(),
        chorus: p.tw_chorus.value(),
        drive: p.tw_drive.value(),
        rotary: p.tw_rotary.value(),
        room: p.tw_cabin.value(),
        third: p.tw_third.value(),
        long: p.tw_long.value(),
        fast: p.tw_fast.value(),
        expression: 0.12 + 0.88 * p.expression.value(),
    }
}

const SPLIT_KEY: u8 = 48;

pub struct Organ {
    engine: Engine,
    wheels: tonewheel::Engine,
    family: Family,
    keyboard: Keyboard,
    owner: [[Option<Division>; 128]; 16],
}

impl Organ {
    fn division(&self, channel: u8, key: u8) -> Division {
        match self.keyboard {
            Keyboard::Channels => DIVISIONS[(channel as usize).min(3)],
            _ if (1..=3).contains(&channel) => DIVISIONS[channel as usize],
            Keyboard::Split if key < SPLIT_KEY => Division::Pedal,
            _ => Division::Great,
        }
    }
}

impl Instrument for Organ {
    type Settings = OrganParams;

    const NAME: &'static str = "ZestKeys Organ";
    const DESCRIPTION: &'static str = "Modelled pipe organ";
    const CLAP_ID: &'static str = "zestkeys.organ";
    const VST3_ID: [u8; 16] = *b"ZestKeysOrgan001";
    const CONTROLS: &'static [(u8, &'static str)] = &[(7, "gain"), (11, "expression")];
    const PRESETS: &'static [Preset] = &[
        Preset { name: "Foundations", values: &[] },
        Preset {
            name: "Soft Flutes",
            values: &[
                ("gt_principal8_on", 0.0),
                ("gt_octave4_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("sw_gt", 1.0),
                ("gain", 0.0),
            ],
        },
        Preset {
            name: "Plenum",
            values: &[
                ("gt_rohrflute8_on", 0.0),
                ("sw_flute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("gt_twelfth_on", 1.0),
                ("gt_fifteenth2_on", 1.0),
                ("gt_mixture_on", 1.0),
                ("sw_geigen8_on", 1.0),
                ("sw_principal4_on", 1.0),
                ("sw_mixture_on", 1.0),
                ("po_cymbal_on", 1.0),
                ("pd_principal16_on", 1.0),
                ("pd_choral4_on", 1.0),
                ("sw_gt", 1.0),
                ("gain", -0.2),
            ],
        },
        Preset {
            name: "Full Organ",
            values: &[
                ("gt_bourdon16_on", 1.0),
                ("gt_gamba8_on", 1.0),
                ("gt_twelfth_on", 1.0),
                ("gt_fifteenth2_on", 1.0),
                ("gt_mixture_on", 1.0),
                ("gt_trumpet16_on", 1.0),
                ("gt_trumpet8_on", 1.0),
                ("sw_geigen8_on", 1.0),
                ("sw_principal4_on", 1.0),
                ("sw_piccolo2_on", 1.0),
                ("sw_mixture_on", 1.0),
                ("sw_bassoon16_on", 1.0),
                ("sw_trompette8_on", 1.0),
                ("sw_oboe8_on", 1.0),
                ("po_nazard_on", 1.0),
                ("po_flute2_on", 1.0),
                ("po_cymbal_on", 1.0),
                ("po_cromorne8_on", 1.0),
                ("pd_principal16_on", 1.0),
                ("pd_choral4_on", 1.0),
                ("pd_untersatz32_on", 1.0),
                ("pd_posaune16_on", 1.0),
                ("sw_gt", 1.0),
                ("po_gt", 1.0),
                ("gt_pd", 1.0),
                ("gain", -4.9),
            ],
        },
        Preset {
            name: "Strings and Celeste",
            values: &[
                ("gt_principal8_on", 0.0),
                ("gt_rohrflute8_on", 0.0),
                ("gt_octave4_on", 0.0),
                ("sw_flute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("po_flute4_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("sw_salicional8_on", 1.0),
                ("sw_celeste8_on", 1.0),
                ("gt_gamba8_on", 1.0),
                ("sw_gt", 1.0),
                ("decay", 4.5),
                ("expression", 0.7),
                ("gain", 8.7),
            ],
        },
        Preset {
            name: "Cornet Solo",
            values: &[
                ("gt_principal8_on", 0.0),
                ("gt_octave4_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("po_nazard_on", 1.0),
                ("po_flute2_on", 1.0),
                ("po_tierce_on", 1.0),
                ("po_gt", 1.0),
                ("trem_po", 1.0),
                ("gain", -0.5),
            ],
        },
        Preset {
            name: "Trumpet Tune",
            values: &[
                ("gt_rohrflute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("gt_trumpet8_on", 1.0),
                ("sw_principal4_on", 1.0),
                ("pd_principal16_on", 1.0),
                ("pd_posaune16_on", 1.0),
                ("gain", 0.7),
            ],
        },
        Preset {
            name: "Vox Humana",
            values: &[
                ("gt_principal8_on", 0.0),
                ("gt_octave4_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_flute4_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("sw_vox8_on", 1.0),
                ("sw_gt", 1.0),
                ("trem_sw", 1.0),
                ("trem_gt", 1.0),
                ("decay", 4.0),
                ("gain", -0.3),
            ],
        },
        Preset {
            name: "Baroque Positive",
            values: &[
                ("gt_principal8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("po_flute2_on", 1.0),
                ("po_larigot_on", 1.0),
                ("po_gt", 1.0),
                ("chiff", 1.8),
                ("decay", 1.6),
                ("tuning", 415.0),
                ("temperament", 2.0),
                ("gain", 0.7),
            ],
        },
        Preset {
            name: "Church Hymn",
            values: &[
                ("gt_rohrflute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("po_flute4_on", 0.0),
                ("gt_fifteenth2_on", 1.0),
                ("gt_bourdon16_on", 1.0),
                ("sw_principal4_on", 1.0),
                ("pd_principal16_on", 1.0),
                ("sw_gt", 1.0),
                ("room", 0.6),
                ("decay", 4.2),
                ("keyboard", 1.0),
                ("gain", -1.7),
            ],
        },
        Preset {
            name: "Cathedral Tutti",
            values: &[
                ("gt_rohrflute8_on", 0.0),
                ("sw_flute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("po_flute4_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("gt_bourdon16_on", 1.0),
                ("gt_twelfth_on", 1.0),
                ("gt_fifteenth2_on", 1.0),
                ("gt_mixture_on", 1.0),
                ("gt_trumpet8_on", 1.0),
                ("sw_geigen8_on", 1.0),
                ("sw_principal4_on", 1.0),
                ("sw_mixture_on", 1.0),
                ("sw_trompette8_on", 1.0),
                ("pd_principal16_on", 1.0),
                ("pd_untersatz32_on", 1.0),
                ("pd_posaune16_on", 1.0),
                ("sw_gt", 1.0),
                ("gt_pd", 1.0),
                ("room", 0.8),
                ("decay", 7.5),
                ("keyboard", 1.0),
                ("gain", -7.6),
            ],
        },
        Preset {
            name: "Chapel Prayer",
            values: &[
                ("gt_principal8_on", 0.0),
                ("gt_octave4_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("po_flute4_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("sw_salicional8_on", 1.0),
                ("sw_gt", 1.0),
                ("room", 0.55),
                ("decay", 3.2),
                ("expression", 0.7),
                ("keyboard", 1.0),
                ("gain", 1.7),
            ],
        },
        Preset {
            name: "Wedding March",
            values: &[
                ("gt_rohrflute8_on", 0.0),
                ("sw_flute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("po_flute4_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("gt_fifteenth2_on", 1.0),
                ("gt_mixture_on", 1.0),
                ("gt_trumpet8_on", 1.0),
                ("sw_trompette8_on", 1.0),
                ("sw_principal4_on", 1.0),
                ("pd_principal16_on", 1.0),
                ("pd_posaune16_on", 1.0),
                ("sw_gt", 1.0),
                ("room", 0.6),
                ("decay", 4.5),
                ("gain", -1.2),
            ],
        },
        Preset {
            name: "Toccata",
            values: &[
                ("gt_rohrflute8_on", 0.0),
                ("sw_flute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("po_flute4_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("gt_bourdon16_on", 1.0),
                ("gt_twelfth_on", 1.0),
                ("gt_fifteenth2_on", 1.0),
                ("gt_mixture_on", 1.0),
                ("sw_bassoon16_on", 1.0),
                ("sw_principal4_on", 1.0),
                ("sw_mixture_on", 1.0),
                ("sw_trompette8_on", 1.0),
                ("pd_principal16_on", 1.0),
                ("pd_posaune16_on", 1.0),
                ("pd_choral4_on", 1.0),
                ("sw_gt", 1.0),
                ("gt_pd", 1.0),
                ("chiff", 1.3),
                ("room", 0.65),
                ("decay", 5.5),
                ("keyboard", 1.0),
                ("gain", -3.6),
            ],
        },
        Preset {
            name: "Theatre Tibia",
            values: &[
                ("gt_principal8_on", 0.0),
                ("gt_octave4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("gt_bourdon16_on", 1.0),
                ("sw_vox8_on", 1.0),
                ("sw_gt", 1.0),
                ("po_gt", 1.0),
                ("trem_gt", 1.0),
                ("trem_sw", 1.0),
                ("trem_po", 1.0),
                ("trem_rate", 6.2),
                ("trem_depth", 0.85),
                ("scale", 4.0),
                ("decay", 1.8),
                ("gain", -0.9),
            ],
        },
        Preset {
            name: "Theatre Full",
            values: &[
                ("gt_principal8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("gt_bourdon16_on", 1.0),
                ("gt_trumpet8_on", 1.0),
                ("sw_vox8_on", 1.0),
                ("sw_celeste8_on", 1.0),
                ("sw_salicional8_on", 1.0),
                ("sw_piccolo2_on", 1.0),
                ("po_tierce_on", 1.0),
                ("sw_gt", 1.0),
                ("po_gt", 1.0),
                ("trem_gt", 1.0),
                ("trem_sw", 1.0),
                ("trem_po", 1.0),
                ("trem_rate", 6.4),
                ("trem_depth", 0.8),
                ("scale", 3.0),
                ("decay", 2.0),
                ("gain", -2.1),
            ],
        },
        Preset {
            name: "Fairground",
            values: &[
                ("gt_principal8_on", 0.0),
                ("sw_flute8_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("po_flute4_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("gt_fifteenth2_on", 1.0),
                ("sw_piccolo2_on", 1.0),
                ("po_flute2_on", 1.0),
                ("po_larigot_on", 1.0),
                ("sw_trompette8_on", 1.0),
                ("sw_gt", 1.0),
                ("po_gt", 1.0),
                ("chiff", 2.4),
                ("speech", 0.5),
                ("brightness", 0.3),
                ("decay", 0.8),
                ("room", 0.12),
                ("gain", 0.5),
            ],
        },
        Preset {
            name: "Reed Organ",
            values: &[
                ("gt_principal8_on", 0.0),
                ("gt_rohrflute8_on", 0.0),
                ("gt_octave4_on", 0.0),
                ("sw_flute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("po_flute4_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("sw_oboe8_on", 1.0),
                ("sw_bassoon16_on", 1.0),
                ("sw_salicional8_on", 1.0),
                ("sw_gt", 1.0),
                ("reed", -0.2),
                ("wind", 1.2),
                ("decay", 0.7),
                ("room", 0.1),
                ("brightness", -0.2),
                ("gain", 6.4),
            ],
        },
        Preset {
            name: "Music Box Flutes",
            values: &[
                ("gt_principal8_on", 0.0),
                ("gt_rohrflute8_on", 0.0),
                ("gt_octave4_on", 0.0),
                ("sw_flute8_on", 0.0),
                ("sw_flute4_on", 0.0),
                ("po_gedackt8_on", 0.0),
                ("pd_subbass16_on", 0.0),
                ("pd_octave8_on", 0.0),
                ("po_flute2_on", 1.0),
                ("po_larigot_on", 1.0),
                ("po_gt", 1.0),
                ("chiff", 2.0),
                ("decay", 2.5),
                ("room", 0.4),
                ("gain", 8.5),
            ],
        },
        Preset {
            name: "Jazz Trio",
            values: &[
                ("family", 1.0),
                ("bar1", 1.0),
                ("bar2", 1.0),
                ("bar3", 1.0),
                ("bar4", 0.0),
                ("bar5", 0.0),
                ("bar6", 0.0),
                ("bar7", 0.0),
                ("bar8", 0.0),
                ("bar9", 0.0),
                ("tw_percussion", 0.75),
                ("tw_chorus", 0.6),
                ("tw_drive", 0.18),
                ("gain", -1.7),
            ],
        },
        Preset {
            name: "Gospel Shout",
            values: &[
                ("family", 1.0),
                ("bar1", 1.0),
                ("bar2", 1.0),
                ("bar3", 1.0),
                ("bar4", 1.0),
                ("bar5", 1.0),
                ("bar6", 1.0),
                ("bar7", 1.0),
                ("bar8", 1.0),
                ("bar9", 1.0),
                ("tw_percussion", 0.0),
                ("tw_drive", 0.5),
                ("tw_fast", 1.0),
                ("tw_chorus", 0.7),
                ("tw_click", 0.6),
                ("gain", 1.2),
            ],
        },
        Preset {
            name: "Rock Growl",
            values: &[
                ("family", 1.0),
                ("bar1", 1.0),
                ("bar2", 1.0),
                ("bar3", 1.0),
                ("bar4", 0.75),
                ("bar5", 0.0),
                ("bar6", 0.0),
                ("bar7", 0.0),
                ("bar8", 0.0),
                ("bar9", 0.0),
                ("tw_percussion", 0.5),
                ("tw_drive", 0.85),
                ("tw_click", 0.7),
                ("tw_chorus", 0.5),
                ("gain", 5.9),
            ],
        },
        Preset {
            name: "Whiter Ballad",
            values: &[
                ("family", 1.0),
                ("bar1", 0.75),
                ("bar2", 1.0),
                ("bar3", 1.0),
                ("bar4", 0.75),
                ("bar5", 0.0),
                ("bar6", 0.0),
                ("bar7", 0.0),
                ("bar8", 0.0),
                ("bar9", 0.0),
                ("tw_percussion", 0.45),
                ("tw_long", 1.0),
                ("tw_drive", 0.2),
                ("tw_chorus", 0.35),
                ("gain", -1.8),
            ],
        },
        Preset {
            name: "Soul Comp",
            values: &[
                ("family", 1.0),
                ("bar1", 1.0),
                ("bar2", 0.0),
                ("bar3", 0.75),
                ("bar4", 0.0),
                ("bar5", 0.0),
                ("bar6", 0.0),
                ("bar7", 0.0),
                ("bar8", 0.0),
                ("bar9", 1.0),
                ("tw_percussion", 0.4),
                ("tw_drive", 0.3),
                ("tw_chorus", 0.7),
                ("tw_click", 0.6),
                ("gain", 1.9),
            ],
        },
        Preset {
            name: "Slow Rotor Pad",
            values: &[
                ("family", 1.0),
                ("bar1", 1.0),
                ("bar2", 0.0),
                ("bar3", 0.0),
                ("bar4", 0.0),
                ("bar5", 0.0),
                ("bar6", 0.0),
                ("bar7", 0.625),
                ("bar8", 0.75),
                ("bar9", 1.0),
                ("tw_percussion", 0.0),
                ("tw_click", 0.08),
                ("tw_drive", 0.12),
                ("tw_chorus", 0.8),
                ("tw_cabin", 0.4),
                ("gain", 0.9),
            ],
        },
        Preset {
            name: "Cinema Drawbars",
            values: &[
                ("family", 1.0),
                ("bar1", 1.0),
                ("bar2", 0.0),
                ("bar3", 0.875),
                ("bar4", 1.0),
                ("bar5", 0.0),
                ("bar6", 0.0),
                ("bar7", 0.5),
                ("bar8", 0.625),
                ("bar9", 0.75),
                ("tw_percussion", 0.0),
                ("tw_fast", 1.0),
                ("tw_click", 0.15),
                ("tw_drive", 0.1),
                ("tw_chorus", 1.0),
                ("tw_cabin", 0.3),
                ("gain", -1.9),
            ],
        },
        Preset {
            name: "Combo Organ",
            values: &[
                ("family", 1.0),
                ("bar1", 0.0),
                ("bar2", 0.0),
                ("bar3", 1.0),
                ("bar4", 1.0),
                ("bar5", 0.0),
                ("bar6", 0.75),
                ("bar7", 0.0),
                ("bar8", 0.375),
                ("bar9", 0.0),
                ("tw_percussion", 0.0),
                ("tw_edge", 0.75),
                ("tw_rotary", 0.0),
                ("tw_chorus", 0.9),
                ("tw_drive", 0.15),
                ("tw_leak", 0.0),
                ("tw_click", 0.3),
                ("gain", 1.9),
            ],
        },
        Preset {
            name: "Garage Combo",
            values: &[
                ("family", 1.0),
                ("bar1", 0.0),
                ("bar2", 0.0),
                ("bar3", 1.0),
                ("bar4", 0.0),
                ("bar5", 1.0),
                ("bar6", 0.0),
                ("bar7", 0.75),
                ("bar8", 0.0),
                ("bar9", 1.0),
                ("tw_percussion", 0.0),
                ("tw_edge", 1.0),
                ("tw_rotary", 0.0),
                ("tw_chorus", 1.0),
                ("tw_drive", 0.6),
                ("tw_leak", 0.0),
                ("tw_click", 0.4),
                ("gain", 4.6),
            ],
        },
        Preset {
            name: "Ice Rink",
            values: &[
                ("family", 1.0),
                ("bar1", 1.0),
                ("bar2", 0.75),
                ("bar3", 1.0),
                ("bar4", 1.0),
                ("bar5", 0.75),
                ("bar6", 1.0),
                ("bar7", 0.5),
                ("bar8", 0.5),
                ("bar9", 0.75),
                ("tw_percussion", 0.0),
                ("tw_fast", 1.0),
                ("tw_click", 0.3),
                ("tw_chorus", 0.8),
                ("tw_cabin", 0.75),
                ("gain", -3.0),
            ],
        },
    ];

    fn layout() -> Layout {
        Layout {
            title: "Organ",
            accent: [0.40, 0.74, 0.70],
            scene: Scene::Pipes,
            range: (FIRST_KEY, LAST_KEY),
            manuals: &["Great", "Swell", "Positive", "Pedal"],
            pages: vec![
                Page {
                    title: "Stops",
                    sections: vec![
                        Section {
                            title: "Great",
                            columns: 3,
                            controls: vec![
                                Stop { id: "gt_bourdon16_on", level: "gt_bourdon16_db", name: "Bourdon", feet: "16" },
                                Stop { id: "gt_principal8_on", level: "gt_principal8_db", name: "Principal", feet: "8" },
                                Stop { id: "gt_rohrflute8_on", level: "gt_rohrflute8_db", name: "Rohrflöte", feet: "8" },
                                Stop { id: "gt_gamba8_on", level: "gt_gamba8_db", name: "Gamba", feet: "8" },
                                Stop { id: "gt_octave4_on", level: "gt_octave4_db", name: "Octave", feet: "4" },
                                Stop { id: "gt_twelfth_on", level: "gt_twelfth_db", name: "Quint", feet: "2 2/3" },
                                Stop { id: "gt_fifteenth2_on", level: "gt_fifteenth2_db", name: "Super Octave", feet: "2" },
                                Stop { id: "gt_mixture_on", level: "gt_mixture_db", name: "Mixture", feet: "IV" },
                                Stop { id: "gt_trumpet16_on", level: "gt_trumpet16_db", name: "Fagott", feet: "16" },
                                Stop { id: "gt_trumpet8_on", level: "gt_trumpet8_db", name: "Trumpet", feet: "8" },
                            ],
                        },
                        Section {
                            title: "Swell",
                            columns: 3,
                            controls: vec![
                                Stop { id: "sw_geigen8_on", level: "sw_geigen8_db", name: "Geigen", feet: "8" },
                                Stop { id: "sw_flute8_on", level: "sw_flute8_db", name: "Bourdon", feet: "8" },
                                Stop { id: "sw_salicional8_on", level: "sw_salicional8_db", name: "Salicional", feet: "8" },
                                Stop { id: "sw_celeste8_on", level: "sw_celeste8_db", name: "Voix Céleste", feet: "8" },
                                Stop { id: "sw_flute4_on", level: "sw_flute4_db", name: "Flûte", feet: "4" },
                                Stop { id: "sw_principal4_on", level: "sw_principal4_db", name: "Prestant", feet: "4" },
                                Stop { id: "sw_piccolo2_on", level: "sw_piccolo2_db", name: "Octavin", feet: "2" },
                                Stop { id: "sw_mixture_on", level: "sw_mixture_db", name: "Plein Jeu", feet: "III" },
                                Stop { id: "sw_bassoon16_on", level: "sw_bassoon16_db", name: "Basson", feet: "16" },
                                Stop { id: "sw_trompette8_on", level: "sw_trompette8_db", name: "Trompette", feet: "8" },
                                Stop { id: "sw_oboe8_on", level: "sw_oboe8_db", name: "Hautbois", feet: "8" },
                                Stop { id: "sw_vox8_on", level: "sw_vox8_db", name: "Vox Humana", feet: "8" },
                            ],
                        },
                        Section {
                            title: "Positive",
                            columns: 3,
                            controls: vec![
                                Stop { id: "po_gedackt8_on", level: "po_gedackt8_db", name: "Gedackt", feet: "8" },
                                Stop { id: "po_flute4_on", level: "po_flute4_db", name: "Koppelflöte", feet: "4" },
                                Stop { id: "po_nazard_on", level: "po_nazard_db", name: "Nasat", feet: "2 2/3" },
                                Stop { id: "po_flute2_on", level: "po_flute2_db", name: "Waldflöte", feet: "2" },
                                Stop { id: "po_tierce_on", level: "po_tierce_db", name: "Terz", feet: "1 3/5" },
                                Stop { id: "po_larigot_on", level: "po_larigot_db", name: "Larigot", feet: "1 1/3" },
                                Stop { id: "po_cymbal_on", level: "po_cymbal_db", name: "Zimbel", feet: "III" },
                                Stop { id: "po_cromorne8_on", level: "po_cromorne8_db", name: "Cromorne", feet: "8" },
                            ],
                        },
                        Section {
                            title: "Pedal",
                            columns: 3,
                            controls: vec![
                                Stop { id: "pd_subbass16_on", level: "pd_subbass16_db", name: "Subbass", feet: "16" },
                                Stop { id: "pd_principal16_on", level: "pd_principal16_db", name: "Principalbass", feet: "16" },
                                Stop { id: "pd_octave8_on", level: "pd_octave8_db", name: "Octavbass", feet: "8" },
                                Stop { id: "pd_choral4_on", level: "pd_choral4_db", name: "Choralbass", feet: "4" },
                                Stop { id: "pd_untersatz32_on", level: "pd_untersatz32_db", name: "Untersatz", feet: "32" },
                                Stop { id: "pd_posaune16_on", level: "pd_posaune16_db", name: "Posaune", feet: "16" },
                            ],
                        },
                    ],
                },
                Page {
                    title: "Console",
                    sections: vec![
                        Section {
                            title: "Couplers",
                            columns: 6,
                            controls: vec![
                                Switch("sw_gt", "Swell / Great"),
                                Switch("po_gt", "Pos. / Great"),
                                Switch("sw_po", "Swell / Pos."),
                                Switch("gt_pd", "Great / Pedal"),
                                Switch("sw_pd", "Swell / Pedal"),
                                Switch("sw_oct", "Swell 4\u{2032}"),
                            ],
                        },
                        Section {
                            title: "Tremulant",
                            columns: 5,
                            controls: vec![
                                Switch("trem_gt", "Great"),
                                Switch("trem_sw", "Swell"),
                                Switch("trem_po", "Positive"),
                                Knob("trem_rate", "Rate"),
                                Knob("trem_depth", "Depth"),
                            ],
                        },
                        Section {
                            title: "Playing",
                            columns: 2,
                            controls: vec![
                                Choice("family", "Organ"),
                                Choice("keyboard", "Keyboard"),
                                Knob("expression", "Swell box"),
                            ],
                        },
                    ],
                },
                Page {
                    title: "Drawbars",
                    sections: vec![
                        Section {
                            title: "Organ",
                            columns: 1,
                            controls: vec![
                                Choice("family", "Type"),
                            ],
                        },
                        Section {
                            title: "Drawbars",
                            columns: 9,
                            controls: vec![
                                Knob("bar1", "16\u{2032}"),
                                Knob("bar2", "5 1/3\u{2032}"),
                                Knob("bar3", "8\u{2032}"),
                                Knob("bar4", "4\u{2032}"),
                                Knob("bar5", "2 2/3\u{2032}"),
                                Knob("bar6", "2\u{2032}"),
                                Knob("bar7", "1 3/5\u{2032}"),
                                Knob("bar8", "1 1/3\u{2032}"),
                                Knob("bar9", "1\u{2032}"),
                            ],
                        },
                        Section {
                            title: "Percussion",
                            columns: 3,
                            controls: vec![
                                Knob("tw_percussion", "Level"),
                                Switch("tw_third", "Third"),
                                Switch("tw_long", "Long"),
                            ],
                        },
                        Section {
                            title: "Tone",
                            columns: 5,
                            controls: vec![
                                Knob("tw_click", "Key click"),
                                Knob("tw_edge", "Reed edge"),
                                Knob("tw_leak", "Leakage"),
                                Knob("tw_chorus", "Chorus"),
                                Knob("tw_drive", "Drive"),
                            ],
                        },
                        Section {
                            title: "Rotary speaker",
                            columns: 3,
                            controls: vec![
                                Knob("tw_rotary", "Amount"),
                                Switch("tw_fast", "Fast"),
                                Knob("tw_cabin", "Room"),
                            ],
                        },
                    ],
                },
                Page {
                    title: "Voicing",
                    sections: vec![
                        Section {
                            title: "Pipes",
                            columns: 6,
                            controls: vec![
                                Knob("scale", "Pipe width"),
                                Knob("brightness", "Brightness"),
                                Knob("reed", "Reed edge"),
                                Knob("chiff", "Chiff"),
                                Knob("speech", "Speech time"),
                                Knob("detune", "Drift"),
                            ],
                        },
                        Section {
                            title: "Wind and action",
                            columns: 3,
                            controls: vec![
                                Knob("wind", "Wind sag"),
                                Knob("breath", "Breath"),
                                Knob("action", "Key action"),
                            ],
                        },
                        Section {
                            title: "Tuning",
                            columns: 2,
                            controls: vec![
                                Choice("temperament", "Temperament"),
                                Knob("tuning", "Pitch"),
                            ],
                        },
                        Section {
                            title: "Church",
                            columns: 5,
                            controls: vec![
                                Knob("room", "Reverb"),
                                Knob("decay", "Decay"),
                                Knob("warmth", "Warmth"),
                                Knob("width", "Width"),
                                Knob("gain", "Volume"),
                            ],
                        },
                    ],
                },
            ],
        }
    }

    fn create(sample_rate: f32, params: &OrganParams) -> Self {
        Self {
            engine: Engine::new(sample_rate, settings(params)),
            wheels: tonewheel::Engine::new(sample_rate, wheels(params)),
            family: params.family.value(),
            keyboard: params.keyboard.value(),
            owner: [[None; 128]; 16],
        }
    }

    fn update(&mut self, params: &OrganParams) {
        self.engine.set(settings(params));
        self.wheels.set(wheels(params));
        let family = params.family.value();
        if family != self.family {
            self.family = family;
            self.engine.all_notes_off();
            self.wheels.all_notes_off();
            self.owner = [[None; 128]; 16];
        }
        let keyboard = params.keyboard.value();
        if keyboard != self.keyboard {
            self.keyboard = keyboard;
            self.engine.all_notes_off();
            self.owner = [[None; 128]; 16];
        }
    }

    fn reset(&mut self) {
        self.engine.reset();
        self.wheels.reset();
        self.owner = [[None; 128]; 16];
    }

    fn note_on(&mut self, channel: u8, key: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(channel, key);
        }
        if self.family == Family::Drawbars {
            return self.wheels.note_on(key);
        }
        let division = self.division(channel, key);
        self.owner[channel as usize & 15][key as usize & 127] = Some(division);
        self.engine.note_on(division, key);
    }

    fn note_off(&mut self, channel: u8, key: u8) {
        if self.family == Family::Drawbars {
            return self.wheels.note_off(key);
        }
        if let Some(division) = self.owner[channel as usize & 15][key as usize & 127].take() {
            self.engine.note_off(division, key);
        }
    }

    fn control(&mut self, _channel: u8, cc: u8, value: f32) {
        match cc {
            1 => self.wheels.rotor_speed(value),
            64 => self.wheels.sustain_pedal(value),
            120 => self.reset(),
            123 => {
                self.engine.all_notes_off();
                self.wheels.all_notes_off();
            }
            _ => {}
        }
    }

    fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        match self.family {
            Family::Pipes => self.engine.render(left, right),
            Family::Drawbars => self.wheels.render(left, right),
        }
    }

    fn glow(&self, manual: usize, key: u8) -> f32 {
        if self.family == Family::Drawbars {
            return (manual == 0 && self.wheels.is_down(key)) as u8 as f32;
        }
        match key.checked_sub(FIRST_KEY) {
            Some(k) if (k as usize) < KEYS => {
                self.engine.is_sounding(DIVISIONS[manual.min(3)], k as usize) as u8 as f32
            }
            _ => 0.0,
        }
    }

    fn voices(&self) -> usize {
        match self.family {
            Family::Pipes => self.engine.active_pipes(),
            Family::Drawbars => self.wheels.active(),
        }
    }
}

pub type ZestOrgan = Shell<Organ>;

nice_export_clap!(ZestOrgan);
nice_export_vst3!(ZestOrgan);
