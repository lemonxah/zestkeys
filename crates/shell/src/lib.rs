pub mod audit;
mod backdrop;
mod inputs;
mod player;
mod song;
pub mod params;
pub mod rack;
mod shelf;
mod stage;
mod standalone;
mod ui;

pub use player::is_song;
pub use nice_plug;
pub use standalone::{run, run_with};

use nice_plug::params::internals::ParamPtr;
use nice_plug::prelude::*;
use nice_plug_iced::{
    IcedEditor, IcedEditorState, IcedNiceSettings, application, create_iced_editor,
    iced::PollSubNotifier,
};
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, AtomicU8, AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Strings,
    Pipes,
    Frets { open: &'static [u8] },
    Pads { names: &'static [&'static str] },
    Scope,
    Screen,
    Holes,
}

pub(crate) const DRUMS: &str = "Drums";

pub const TRACE: usize = 256;
pub const LANES: usize = 3;

pub const DETAILS: usize = 16;
pub const FIRST_PIANO_KEY: u8 = 21;
pub const LAST_PIANO_KEY: u8 = 108;

#[derive(Clone, Copy, Debug)]
pub enum Control {
    Knob(&'static str, &'static str),
    Switch(&'static str, &'static str),
    Choice(&'static str, &'static str),
    Stop {
        id: &'static str,
        level: &'static str,
        name: &'static str,
        feet: &'static str,
    },
}

#[derive(Clone, Debug)]
pub struct Section {
    pub title: &'static str,
    pub columns: usize,
    pub controls: Vec<Control>,
}

#[derive(Clone, Debug)]
pub struct Page {
    pub title: &'static str,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub title: &'static str,
    pub accent: [f32; 3],
    pub scene: Scene,
    pub range: (u8, u8),
    pub manuals: &'static [&'static str],
    pub pages: Vec<Page>,
}

pub struct Preset {
    pub name: &'static str,
    pub values: &'static [(&'static str, f32)],
}

pub trait Instrument: Send + Sized + 'static {
    type Settings: Params + Default;

    const NAME: &'static str;
    const DESCRIPTION: &'static str;
    const ABOUT: &'static str;
    const CLAP_ID: &'static str;
    const VST3_ID: [u8; 16];
    const PRESETS: &'static [Preset];
    const CONTROLS: &'static [(u8, &'static str)];

    fn layout() -> Layout;
    fn create(sample_rate: f32, params: &Self::Settings) -> Self;
    fn update(&mut self, params: &Self::Settings);
    fn reset(&mut self);
    fn note_on(&mut self, channel: u8, key: u8, velocity: f32);
    fn note_off(&mut self, channel: u8, key: u8);
    fn control(&mut self, channel: u8, cc: u8, value: f32);
    fn bend(&mut self, _channel: u8, _value: f32) {}
    fn pressure(&mut self, _channel: u8, _key: Option<u8>, _value: f32) {}
    fn render(&mut self, left: &mut [f32], right: &mut [f32]);
    fn glow(&self, manual: usize, key: u8) -> f32;
    fn detail(&self, _index: usize) -> f32 {
        0.0
    }
    fn voices(&self) -> usize;
    fn range(&self) -> Option<(u8, u8)> {
        None
    }
    fn traces(&self) -> &[[f32; TRACE]] {
        &[]
    }
}

#[derive(Clone)]
pub(crate) struct Face {
    pub map: Vec<(String, ParamPtr, String)>,
    pub shared: Arc<Shared>,
    pub layout: Arc<Layout>,
    pub presets: Arc<PresetValues>,
    pub names: Vec<&'static str>,
    pub about: &'static str,
}

pub(crate) struct Shared {
    glow: [AtomicU8; 128],
    detail: [AtomicU32; DETAILS],
    held: [AtomicU8; 128],
    traces: [[AtomicU32; TRACE]; LANES],
    events: [AtomicU64; EVENTS],
    written: AtomicU32,
    touch: [AtomicU8; 128],
    manual: AtomicU8,
    peak: [AtomicU32; 2],
    voices: AtomicU32,
    range: AtomicU32,
    last_cc: AtomicU32,
    preset: AtomicI32,
    moved: [AtomicU64; 4],
}

const EVENTS: usize = 1024;

pub(crate) fn clock() -> f64 {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}

pub(crate) struct KeyEvent {
    pub key: u8,
    pub velocity: u8,
    pub time: f64,
}

impl KeyEvent {
    fn pack(&self) -> u64 {
        ((self.time * 10_000.0) as u64) << 16 | (self.key as u64) << 8 | self.velocity as u64
    }

    fn unpack(raw: u64) -> Self {
        Self {
            key: (raw >> 8) as u8,
            velocity: raw as u8,
            time: (raw >> 16) as f64 / 10_000.0,
        }
    }
}

impl Shared {
    fn key(&self, key: u8, velocity: f32, offset: f64) {
        let velocity = if velocity > 0.0 { (velocity * 127.0).round().max(1.0) as u8 } else { 0 };
        self.held[key as usize & 127].store(velocity, Relaxed);
        let at = self.written.load(Relaxed);
        let event = KeyEvent { key, velocity, time: clock() + offset };
        self.events[at as usize % EVENTS].store(event.pack(), Relaxed);
        self.written.store(at.wrapping_add(1), Release);
    }

    fn read(&self, from: &mut u32, mut f: impl FnMut(KeyEvent)) {
        let to = self.written.load(Acquire);
        if to.wrapping_sub(*from) > EVENTS as u32 {
            *from = to.wrapping_sub(EVENTS as u32);
        }
        while *from != to {
            f(KeyEvent::unpack(self.events[*from as usize % EVENTS].load(Relaxed)));
            *from = from.wrapping_add(1);
        }
    }

    fn release_all(&self) {
        for key in 0..128u8 {
            if self.held[key as usize].load(Relaxed) > 0 {
                self.key(key, 0.0, 0.0);
            }
        }
    }

    fn new() -> Self {
        Self {
            glow: std::array::from_fn(|_| AtomicU8::new(0)),
            detail: std::array::from_fn(|_| AtomicU32::new(0)),
            held: std::array::from_fn(|_| AtomicU8::new(0)),
            traces: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(0))),
            events: std::array::from_fn(|_| AtomicU64::new(0)),
            written: AtomicU32::new(0),
            touch: std::array::from_fn(|_| AtomicU8::new(0)),
            manual: AtomicU8::new(0),
            peak: [AtomicU32::new(0), AtomicU32::new(0)],
            voices: AtomicU32::new(0),
            range: AtomicU32::new(0),
            last_cc: AtomicU32::new(u32::MAX),
            preset: AtomicI32::new(0),
            moved: std::array::from_fn(|_| AtomicU64::new(0)),
        }
    }

    pub fn range(&self) -> Option<(u8, u8)> {
        let raw = self.range.load(Relaxed);
        (raw > 0).then_some((raw as u8, (raw >> 8) as u8))
    }

    fn mark(&self, param: usize) {
        if let Some(word) = self.moved.get(param / 64) {
            word.fetch_or(1 << (param % 64), Relaxed);
        }
    }
}

pub(crate) struct PresetValues(Vec<Vec<(usize, f32)>>);

pub struct Shell<I: Instrument> {
    params: Arc<I::Settings>,
    map: Vec<(String, ParamPtr, String)>,
    controls: [Option<usize>; 128],
    presets: Arc<PresetValues>,
    engine: Option<I>,
    shared: Arc<Shared>,
    touched: [u8; 128],
    touched_manual: u8,
    pressed: [bool; 128],
    editor: Arc<IcedEditorState>,
    notifier: PollSubNotifier,
    sample_rate: f32,
    peak: [f32; 2],
    since_glow: usize,
    deck: Option<player::Deck>,
    remote: Arc<player::Remote>,
}

impl<I: Instrument> Default for Shell<I> {
    fn default() -> Self {
        let params = Arc::new(I::Settings::default());
        let map = params.param_map();
        let mut controls = [None; 128];
        for (cc, id) in I::CONTROLS {
            controls[*cc as usize] = map.iter().position(|(i, _, _)| i == id);
        }
        let presets = I::PRESETS
            .iter()
            .map(|p| {
                map.iter()
                    .enumerate()
                    .map(|(i, (id, ptr, _))| {
                        let named = p.values.iter().find(|(n, _)| n == id);
                        let value = match named {
                            Some((_, v)) => unsafe { ptr.preview_normalized(*v) },
                            None => unsafe { ptr.default_normalized_value() },
                        };
                        (i, value)
                    })
                    .collect()
            })
            .collect();
        let remote = Arc::new(player::Remote::default());
        remote.for_drums(I::layout().title == DRUMS);
        Self {
            deck: Some(player::Deck::new(remote.clone())),
            remote,
            params,
            map,
            controls,
            presets: Arc::new(PresetValues(presets)),
            engine: None,
            shared: Arc::new(Shared::new()),
            touched: [0; 128],
            touched_manual: 0,
            pressed: [false; 128],
            editor: IcedEditorState::from_size(ui::SIZE, 1.0),
            notifier: PollSubNotifier::new(),
            sample_rate: 48_000.0,
            peak: [0.0; 2],
            since_glow: 0,
        }
    }
}

impl<I: Instrument> Shell<I> {
    fn assign(&self, param: usize, normalized: f32) {
        unsafe { self.map[param].1._internal_set_normalized_value(normalized) };
        self.shared.mark(param);
    }

    fn controller(&mut self, channel: u8, cc: u8, value: f32) {
        self.shared
            .last_cc
            .store((cc as u32) << 8 | (value * 127.0).round() as u32, Relaxed);
        if cc == 120 || cc == 123 {
            self.shared.release_all();
        }
        let was = std::mem::replace(&mut self.pressed[cc as usize & 127], value >= 0.5);
        if let Some(param) = self.controls[cc as usize & 127] {
            let ptr = self.map[param].1;
            if matches!(ptr, ParamPtr::BoolParam(_)) {
                if value >= 0.5 && !was {
                    let now = unsafe { ptr.unmodulated_normalized_value() };
                    self.assign(param, if now >= 0.5 { 0.0 } else { 1.0 });
                }
            } else {
                self.assign(param, value);
            }
            if let Some(engine) = &mut self.engine {
                engine.update(&self.params);
            }
        } else if let Some(engine) = &mut self.engine {
            engine.control(channel, cc, value);
        }
    }

    fn handle(&mut self, event: NoteEvent<()>) {
        match event {
            NoteEvent::MidiCC { channel, cc, value, .. } => {
                self.controller(channel, cc, value);
                return;
            }
            NoteEvent::MidiProgramChange { program, .. } => {
                let presets = self.presets.clone();
                if let Some(values) = presets.0.get(program as usize) {
                    for (param, value) in values {
                        self.assign(*param, *value);
                    }
                    self.shared.preset.store(program as i32, Relaxed);
                    if let Some(engine) = &mut self.engine {
                        engine.update(&self.params);
                    }
                }
                return;
            }
            _ => {}
        }
        let offset = event.timing() as f64 / self.sample_rate as f64;
        let Some(engine) = &mut self.engine else { return };
        match event {
            NoteEvent::NoteOn { channel, key, velocity, .. } => {
                self.shared.key(key.number_or_middle_c(), velocity, offset);
                engine.note_on(channel.number().unwrap_or(0), key.number_or_middle_c(), velocity);
            }
            NoteEvent::NoteOff { channel, key, .. } | NoteEvent::Choke { channel, key, .. } => {
                self.shared.key(key.number_or_middle_c(), 0.0, offset);
                engine.note_off(channel.number().unwrap_or(0), key.number_or_middle_c());
            }
            NoteEvent::PolyPressure { channel, key, pressure, .. } => {
                engine.pressure(channel.number().unwrap_or(0), key.number(), pressure);
            }
            NoteEvent::MidiChannelPressure { channel, pressure, .. } => {
                engine.pressure(channel, None, pressure);
            }
            NoteEvent::MidiPitchBend { channel, value, .. } => {
                engine.bend(channel, value * 2.0 - 1.0);
            }
            _ => {}
        }
    }

    fn touch(&mut self) {
        let manual = self.shared.manual.load(Relaxed);
        let Some(engine) = &mut self.engine else { return };
        for key in 0..128u8 {
            let now = self.shared.touch[key as usize].load(Relaxed);
            let was = &mut self.touched[key as usize];
            if *was > 0 && (now == 0 || manual != self.touched_manual) {
                self.shared.key(key, 0.0, 0.0);
                engine.note_off(self.touched_manual, key);
                *was = 0;
            }
            if now > 0 && *was == 0 {
                self.shared.key(key, now as f32 / 127.0, 0.0);
                engine.note_on(manual, key, now as f32 / 127.0);
                *was = now;
            }
        }
        self.touched_manual = manual;
    }
}

impl<I: Instrument> rack::Slot for Shell<I> {
    fn face(&self) -> Face {
        Face {
            map: self.map.clone(),
            shared: self.shared.clone(),
            layout: Arc::new(I::layout()),
            presets: self.presets.clone(),
            names: I::PRESETS.iter().map(|p| p.name).collect(),
            about: I::ABOUT,
        }
    }

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn adopt(&mut self, editor: Arc<IcedEditorState>, notifier: PollSubNotifier) {
        self.editor = editor;
        self.notifier = notifier;
    }

    fn start(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
        self.engine = Some(I::create(sample_rate, &self.params));
        self.touched = [0; 128];
    }

    fn clear(&mut self) {
        if let Some(engine) = &mut self.engine {
            engine.reset();
        }
        self.shared.release_all();
        self.touched = [0; 128];
        self.peak = [0.0; 2];
    }

    fn calm(&mut self) {
        if let Some(engine) = &mut self.engine {
            engine.control(0, 64, 0.0);
            for channel in 0..16 {
                for key in 0..128u8 {
                    engine.note_off(channel, key);
                }
            }
        }
        self.shared.release_all();
        self.touched = [0; 128];
        self.peak = [0.0; 2];
    }

    fn pedal(&mut self, value: f32) {
        if let Some(engine) = &mut self.engine {
            engine.control(0, 64, value);
        }
    }

    fn ring(&mut self, left: &mut [f32], right: &mut [f32]) {
        if let Some(engine) = &mut self.engine {
            engine.render(left, right);
        }
    }

    fn turn(&mut self, audio: &mut [&mut [f32]], next_event: rack::Next) {
        if let Some(engine) = &mut self.engine {
            engine.update(&self.params);
        }
        self.touch();
        let total = audio.first().map_or(0, |a| a.len());
        let mut at = 0;
        let mut next = next_event();
        while at < total {
            while let Some(event) = next.take() {
                if event.timing() as usize > at {
                    next = Some(event);
                    break;
                }
                self.handle(event);
                next = next_event();
            }
            let end = next
                .as_ref()
                .map_or(total, |e| (e.timing() as usize).clamp(at + 1, total));
            if let [left, right, ..] = &mut *audio
                && let Some(engine) = &mut self.engine
            {
                engine.render(&mut left[at..end], &mut right[at..end]);
                for (side, channel) in [&left[at..end], &right[at..end]].into_iter().enumerate() {
                    self.peak[side] = channel.iter().fold(self.peak[side], |p, x| p.max(x.abs()));
                }
            }
            at = end;
        }
        while let Some(event) = next.take() {
            self.handle(event);
            next = next_event();
        }

        self.since_glow += total;
        if self.editor.is_open()
            && self.since_glow as f32 > self.sample_rate / 60.0
            && let Some(engine) = &self.engine
        {
            let manual = self.shared.manual.load(Relaxed) as usize;
            for key in 0..128u8 {
                let v = (engine.glow(manual, key).clamp(0.0, 1.0) * 255.0) as u8;
                self.shared.glow[key as usize].store(v, Relaxed);
            }
            for (i, slot) in self.shared.detail.iter().enumerate() {
                slot.store(engine.detail(i).to_bits(), Relaxed);
            }
            for (lane, shown) in engine.traces().iter().zip(&self.shared.traces) {
                for (x, slot) in lane.iter().zip(shown) {
                    slot.store(x.to_bits(), Relaxed);
                }
            }
            let fall = (-(self.since_glow as f32) / self.sample_rate / 0.25).exp();
            for side in 0..2 {
                self.shared.peak[side].store(self.peak[side].to_bits(), Relaxed);
                self.peak[side] *= fall;
            }
            self.shared.voices.store(engine.voices() as u32, Relaxed);
            let range = engine.range().map_or(0, |(low, high)| low as u32 | (high as u32) << 8);
            self.shared.range.store(range, Relaxed);
            self.since_glow = 0;
            self.notifier.notify();
        }
    }
}

pub(crate) fn open(
    name: &'static str,
    editor: Arc<IcedEditorState>,
    notifier: PollSubNotifier,
    state: ui::EditorState,
) -> Option<IcedEditor> {
    create_iced_editor(
        editor,
        state,
        notifier,
        IcedNiceSettings::new()
            .with_tile(name)
            .with_resize_hint(ui::RESIZE)
            .with_poll_interval(std::time::Duration::from_millis(16)),
        |state, ctx| {
            Ok(application(state, ctx, ui::Gui::new, ui::Gui::update, ui::Gui::view)
                .theme(ui::Gui::theme)
                .style(ui::Gui::style)
                .scale_factor(ui::Gui::scale_factor)
                .subscription(ui::Gui::subscription)
                .run())
        },
    )
}

impl<I: Instrument> Plugin for Shell<I> {
    const NAME: &'static str = I::NAME;
    const VENDOR: &'static str = "ZestKeys";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type Editor = IcedEditor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        let state = ui::EditorState::new(self.params.clone(), rack::Slot::face(self), None, self.remote.clone());
        open(I::NAME, self.editor.clone(), self.notifier.clone(), state)
    }

    fn activate(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        rack::Slot::start(self, config.sample_rate);
        self.remote.begin();
        true
    }

    fn reset(&mut self) {
        rack::Slot::clear(self);
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(mut deck) = self.deck.take() else { return ProcessStatus::KeepAlive };
        deck.advance(buffer.samples(), self.sample_rate);
        let mut held = None;
        rack::Slot::turn(self, buffer.as_slice(), &mut || deck.merge(&mut held, &mut || context.next_event()));
        self.deck = Some(deck);
        ProcessStatus::KeepAlive
    }
}

impl<I: Instrument> ClapPlugin for Shell<I> {
    const CLAP_ID: &'static str = I::CLAP_ID;
    const CLAP_DESCRIPTION: Option<&'static str> = Some(I::DESCRIPTION);
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Stereo];
}

impl<I: Instrument> Vst3Plugin for Shell<I> {
    const VST3_CLASS_ID: [u8; 16] = I::VST3_ID;
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}
