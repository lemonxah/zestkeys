use nice_plug::prelude::*;

pub fn percent(name: &str, default: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max })
        .with_unit(" %")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

pub fn linear(name: &str, default: f32, min: f32, max: f32, unit: &'static str) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max })
        .with_unit(unit)
        .with_value_to_string(formatters::v2s_f32_rounded(2))
}

pub fn skewed(name: &str, default: f32, min: f32, max: f32, unit: &'static str) -> FloatParam {
    let factor = FloatRange::skew_factor(-1.2);
    FloatParam::new(name, default, FloatRange::Skewed { min, max, factor })
        .with_unit(unit)
        .with_value_to_string(formatters::v2s_f32_rounded(2))
}

pub fn decibels(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max })
        .with_unit(" dB")
        .with_value_to_string(formatters::v2s_f32_rounded(1))
}

pub fn gain(db: f32) -> f32 {
    util::db_to_gain(db)
}
