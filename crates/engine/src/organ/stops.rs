#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Division {
    Great,
    Swell,
    Positive,
    Pedal,
}

pub const DIVISIONS: [Division; 4] = [
    Division::Great,
    Division::Swell,
    Division::Positive,
    Division::Pedal,
];

impl Division {
    pub fn name(self) -> &'static str {
        match self {
            Division::Great => "Great",
            Division::Swell => "Swell",
            Division::Positive => "Positive",
            Division::Pedal => "Pedal",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pipe {
    Open { slope: f64, scale: f64 },
    Stopped { slope: f64, scale: f64, chimney: f64 },
    Conical { slope: f64, formant: f64 },
    Cylindrical { slope: f64, formant: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pitch {
    Unison(f64),
    Mixture(&'static [[f64; 4]; 6], usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub id: &'static str,
    pub name: &'static str,
    pub feet: &'static str,
    pub division: Division,
    pub pipe: Pipe,
    pub pitch: Pitch,
    pub level: f64,
    pub chiff: f64,
    pub cents: f64,
    pub default: bool,
}

const MIXTURE: [[f64; 4]; 6] = [
    [6.0, 8.0, 12.0, 16.0],
    [4.0, 6.0, 8.0, 12.0],
    [3.0, 4.0, 6.0, 8.0],
    [2.0, 3.0, 4.0, 6.0],
    [2.0, 3.0, 4.0, 4.0],
    [1.0, 2.0, 3.0, 4.0],
];

const CYMBAL: [[f64; 4]; 6] = [
    [12.0, 16.0, 24.0, 32.0],
    [8.0, 12.0, 16.0, 24.0],
    [6.0, 8.0, 12.0, 16.0],
    [4.0, 6.0, 8.0, 12.0],
    [3.0, 4.0, 6.0, 8.0],
    [2.0, 3.0, 4.0, 6.0],
];

const PRINCIPAL: Pipe = Pipe::Open { slope: 0.95, scale: 0.0 };
const FLUTE: Pipe = Pipe::Open { slope: 2.1, scale: 7.0 };
const STRING: Pipe = Pipe::Open { slope: 0.35, scale: -11.0 };
const GEDACKT: Pipe = Pipe::Stopped { slope: 1.7, scale: 2.0, chimney: 0.0 };
const CHIMNEY: Pipe = Pipe::Stopped { slope: 1.45, scale: 2.0, chimney: 0.35 };
const TRUMPET: Pipe = Pipe::Conical { slope: 0.55, formant: 1300.0 };
const OBOE: Pipe = Pipe::Conical { slope: 0.75, formant: 1050.0 };
const CROMORNE: Pipe = Pipe::Cylindrical { slope: 0.6, formant: 1100.0 };
const VOX: Pipe = Pipe::Cylindrical { slope: 0.7, formant: 650.0 };

const fn stop(
    id: &'static str,
    name: &'static str,
    feet: &'static str,
    division: Division,
    pipe: Pipe,
    ratio: f64,
    level: f64,
    chiff: f64,
) -> Stop {
    Stop {
        id,
        name,
        feet,
        division,
        pipe,
        pitch: Pitch::Unison(ratio),
        level,
        chiff,
        cents: 0.0,
        default: false,
    }
}

const fn mixture(
    id: &'static str,
    name: &'static str,
    feet: &'static str,
    division: Division,
    table: &'static [[f64; 4]; 6],
    ranks: usize,
    level: f64,
) -> Stop {
    Stop {
        id,
        name,
        feet,
        division,
        pipe: PRINCIPAL,
        pitch: Pitch::Mixture(table, ranks),
        level,
        chiff: 0.15,
        cents: 0.0,
        default: false,
    }
}

const fn celeste(mut s: Stop, cents: f64) -> Stop {
    s.cents = cents;
    s
}

const fn drawn(mut s: Stop) -> Stop {
    s.default = true;
    s
}

use Division::{Great, Pedal, Positive, Swell};

pub const STOPS: [Stop; 36] = [
    stop("gt_bourdon16", "Bourdon", "16", Great, GEDACKT, 0.5, -5.0, 0.3),
    drawn(stop("gt_principal8", "Principal", "8", Great, PRINCIPAL, 1.0, 0.0, 0.3)),
    drawn(stop("gt_rohrflute8", "Rohrflöte", "8", Great, CHIMNEY, 1.0, -3.0, 0.7)),
    stop("gt_gamba8", "Gamba", "8", Great, STRING, 1.0, -7.0, 0.2),
    drawn(stop("gt_octave4", "Octave", "4", Great, PRINCIPAL, 2.0, -3.0, 0.3)),
    stop("gt_twelfth", "Quint", "2 2/3", Great, PRINCIPAL, 3.0, -8.0, 0.2),
    stop("gt_fifteenth2", "Super Octave", "2", Great, PRINCIPAL, 4.0, -6.0, 0.2),
    mixture("gt_mixture", "Mixture", "IV", Great, &MIXTURE, 4, -10.0),
    stop("gt_trumpet16", "Fagott", "16", Great, TRUMPET, 0.5, -5.0, 0.0),
    stop("gt_trumpet8", "Trumpet", "8", Great, TRUMPET, 1.0, -1.0, 0.0),
    stop("sw_geigen8", "Geigen", "8", Swell, Pipe::Open { slope: 0.8, scale: -4.0 }, 1.0, -3.0, 0.2),
    drawn(stop("sw_flute8", "Bourdon", "8", Swell, GEDACKT, 1.0, -4.0, 0.4)),
    stop("sw_salicional8", "Salicional", "8", Swell, STRING, 1.0, -9.0, 0.1),
    celeste(stop("sw_celeste8", "Voix Céleste", "8", Swell, STRING, 1.0, -9.0, 0.1), 9.0),
    drawn(stop("sw_flute4", "Flûte", "4", Swell, FLUTE, 2.0, -6.0, 0.5)),
    stop("sw_principal4", "Prestant", "4", Swell, PRINCIPAL, 2.0, -6.0, 0.2),
    stop("sw_piccolo2", "Octavin", "2", Swell, FLUTE, 4.0, -8.0, 0.4),
    mixture("sw_mixture", "Plein Jeu", "III", Swell, &MIXTURE, 3, -11.0),
    stop("sw_bassoon16", "Basson", "16", Swell, OBOE, 0.5, -6.0, 0.0),
    stop("sw_trompette8", "Trompette", "8", Swell, TRUMPET, 1.0, -2.0, 0.0),
    stop("sw_oboe8", "Hautbois", "8", Swell, OBOE, 1.0, -5.0, 0.0),
    stop("sw_vox8", "Vox Humana", "8", Swell, VOX, 1.0, -7.0, 0.0),
    drawn(stop("po_gedackt8", "Gedackt", "8", Positive, GEDACKT, 1.0, -3.0, 0.9)),
    drawn(stop("po_flute4", "Koppelflöte", "4", Positive, FLUTE, 2.0, -5.0, 0.8)),
    stop("po_nazard", "Nasat", "2 2/3", Positive, FLUTE, 3.0, -8.0, 0.4),
    stop("po_flute2", "Waldflöte", "2", Positive, FLUTE, 4.0, -7.0, 0.5),
    stop("po_tierce", "Terz", "1 3/5", Positive, FLUTE, 5.0, -10.0, 0.3),
    stop("po_larigot", "Larigot", "1 1/3", Positive, FLUTE, 6.0, -10.0, 0.3),
    mixture("po_cymbal", "Zimbel", "III", Positive, &CYMBAL, 3, -13.0),
    stop("po_cromorne8", "Cromorne", "8", Positive, CROMORNE, 1.0, -4.0, 0.0),
    drawn(stop("pd_subbass16", "Subbass", "16", Pedal, GEDACKT, 0.5, 0.0, 0.2)),
    stop("pd_principal16", "Principalbass", "16", Pedal, PRINCIPAL, 0.5, 0.0, 0.2),
    drawn(stop("pd_octave8", "Octavbass", "8", Pedal, PRINCIPAL, 1.0, -3.0, 0.2)),
    stop("pd_choral4", "Choralbass", "4", Pedal, PRINCIPAL, 2.0, -5.0, 0.2),
    stop("pd_untersatz32", "Untersatz", "32", Pedal, GEDACKT, 0.25, 0.0, 0.1),
    stop("pd_posaune16", "Posaune", "16", Pedal, TRUMPET, 0.5, 1.0, 0.0),
];
