use crate::{DRUMS, Face, Instrument, Shell, backdrop, player, stage, ui};
use nice_plug::params::internals::ParamPtr;
use nice_plug::prelude::*;
use nice_plug_iced::iced::PollSubNotifier;
use nice_plug_iced::{IcedEditor, IcedEditorState};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const FADE: f32 = 0.35;
const PEDAL: u8 = 64;

static FIRST: AtomicUsize = AtomicUsize::new(0);

pub(crate) type Next<'a> = &'a mut dyn FnMut() -> Option<NoteEvent<()>>;

pub(crate) trait Slot: Send {
    fn face(&self) -> Face;
    fn params(&self) -> Arc<dyn Params>;
    fn adopt(&mut self, editor: Arc<IcedEditorState>, notifier: PollSubNotifier);
    fn start(&mut self, sample_rate: f32);
    fn clear(&mut self);
    fn calm(&mut self);
    fn pedal(&mut self, value: f32);
    fn turn(&mut self, audio: &mut [&mut [f32]], next: Next);
    fn ring(&mut self, left: &mut [f32], right: &mut [f32]);
}

pub struct Seat(Box<dyn Slot>);

pub fn seat<I: Instrument>() -> Seat {
    Seat(Box::new(Shell::<I>::default()))
}

pub trait Lineup: Send + 'static {
    const NAME: &'static str;
    fn seats() -> Vec<Seat>;
    fn install() -> Option<fn() -> String> {
        None
    }
}

fn note() -> Option<PathBuf> {
    backdrop::folder().map(|f| f.join("instrument"))
}

pub fn last() -> Option<String> {
    std::fs::read_to_string(note()?).ok().map(|s| s.trim().to_string())
}

pub fn open_on(seat: usize) {
    FIRST.store(seat, Relaxed);
}

#[derive(Clone)]
pub(crate) struct Rack {
    pub faces: Vec<Face>,
    pub own: Vec<Option<String>>,
    pub choice: Arc<AtomicUsize>,
    pub install: Option<fn() -> String>,
    pub status: String,
}

impl Rack {
    pub fn current(&self) -> usize {
        self.choice.load(Relaxed)
    }

    pub fn choose(&self, seat: usize) {
        self.choice.store(seat, Relaxed);
        if let Some(path) = note() {
            let _ = path.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(path, self.faces[seat].layout.title.to_lowercase());
        }
    }
}

struct Everything(Vec<(String, Arc<dyn Params>)>);

unsafe impl Params for Everything {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        let named = |(name, params): &(String, Arc<dyn Params>)| {
            let own = params.param_map().into_iter();
            own.map(|(id, ptr, _)| (format!("{name}_{id}"), ptr, name.clone())).collect::<Vec<_>>()
        };
        self.0.iter().flat_map(named).collect()
    }
}

pub struct Suite<L: Lineup> {
    slots: Vec<Box<dyn Slot>>,
    params: Arc<Everything>,
    choice: Arc<AtomicUsize>,
    now: usize,
    leaving: Option<(usize, usize)>,
    pedal: f32,
    spare: [Vec<f32>; 2],
    fade: usize,
    editor: Arc<IcedEditorState>,
    notifier: PollSubNotifier,
    lineup: std::marker::PhantomData<L>,
    deck: player::Deck,
    beats: Option<usize>,
    sample_rate: f32,
}

impl<L: Lineup> Default for Suite<L> {
    fn default() -> Self {
        let editor = IcedEditorState::from_size(ui::SIZE, 1.0);
        let notifier = PollSubNotifier::new();
        let mut slots: Vec<Box<dyn Slot>> = L::seats().into_iter().map(|s| s.0).collect();
        for slot in &mut slots {
            slot.adopt(editor.clone(), notifier.clone());
        }
        let params = slots.iter().map(|s| (s.face().layout.title.to_lowercase(), s.params())).collect();
        let beats = slots.iter().position(|s| s.face().layout.title == DRUMS);
        let now = FIRST.load(Relaxed).min(slots.len() - 1);
        Self {
            slots,
            params: Arc::new(Everything(params)),
            choice: Arc::new(AtomicUsize::new(now)),
            now,
            leaving: None,
            pedal: 0.0,
            spare: [Vec::new(), Vec::new()],
            fade: 1,
            editor,
            notifier,
            lineup: std::marker::PhantomData,
            deck: player::Deck::new(Arc::default()),
            beats,
            sample_rate: 48_000.0,
        }
    }
}

impl<L: Lineup> Suite<L> {
    fn change(&mut self, to: usize) {
        let from = std::mem::replace(&mut self.now, to);
        self.slots[from].calm();
        if let Some((old, _)) = self.leaving.replace((from, self.fade))
            && old != to
            && old != from
        {
            self.slots[old].clear();
        }
        self.slots[to].pedal(self.pedal);
    }

    fn fade_out(&mut self, audio: &mut [&mut [f32]]) {
        let Some((old, mut left)) = self.leaving else { return };
        let [a, b, ..] = audio else { return };
        let [x, y] = &mut self.spare;
        for (a, b) in a.chunks_mut(x.len()).zip(b.chunks_mut(y.len())) {
            let n = a.len();
            x[..n].fill(0.0);
            y[..n].fill(0.0);
            self.slots[old].ring(&mut x[..n], &mut y[..n]);
            for i in 0..n {
                let gain = left as f32 / self.fade as f32;
                a[i] = (a[i] + x[i] * gain * gain).clamp(-1.0, 1.0);
                b[i] = (b[i] + y[i] * gain * gain).clamp(-1.0, 1.0);
                left = left.saturating_sub(1);
            }
        }
        self.leaving = (left > 0).then_some((old, left));
        if left == 0 {
            self.slots[old].clear();
        }
    }
}

impl<L: Lineup> Plugin for Suite<L> {
    const NAME: &'static str = L::NAME;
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
        let faces: Vec<Face> = self.slots.iter().map(|s| s.face()).collect();
        let rack = Rack {
            own: vec![None; faces.len()],
            choice: self.choice.clone(),
            install: L::install(),
            status: String::new(),
            faces,
        };
        let face = rack.faces[rack.current()].clone();
        let state = ui::EditorState::new(self.params.clone(), face, Some(rack), self.deck.remote().clone());
        crate::open(L::NAME, self.editor.clone(), self.notifier.clone(), state)
    }

    fn activate(
        &mut self,
        _layout: &AudioIOLayout,
        config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        std::thread::scope(|scope| {
            for slot in &mut self.slots {
                scope.spawn(|| slot.start(config.sample_rate));
            }
        });
        let most = (config.max_buffer_size as usize).max(32);
        self.spare = [vec![0.0; most], vec![0.0; most]];
        self.fade = (FADE * config.sample_rate) as usize;
        self.leaving = None;
        self.sample_rate = config.sample_rate;
        self.deck.remote().begin();
        true
    }

    fn reset(&mut self) {
        for slot in &mut self.slots {
            slot.clear();
        }
        self.leaving = None;
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let choice = self.choice.load(Relaxed).min(self.slots.len() - 1);
        if choice != self.now {
            self.change(choice);
        }
        if self.leaving.is_some_and(|(old, _)| old == self.now) {
            self.leaving = None;
        }
        self.deck.remote().for_drums(self.beats == Some(self.now));
        self.deck.advance(buffer.samples(), self.sample_rate);
        let (pedal, deck) = (&mut self.pedal, &mut self.deck);
        let mut held = None;
        let mut next = || {
            let event = deck.merge(&mut held, &mut || context.next_event());
            if let Some(NoteEvent::MidiCC { cc: PEDAL, value, .. }) = event {
                *pedal = value;
            }
            event
        };
        self.slots[self.now].turn(buffer.as_slice(), &mut next);
        self.fade_out(buffer.as_slice());
        ProcessStatus::KeepAlive
    }
}

pub(crate) fn backdrop_for(stage: &mut stage::Stage, retro: bool) {
    use stage::Tint;
    match (retro, stage.options.tint) {
        (true, Tint::Accent) => stage.options.tint = Tint::Retro,
        (false, Tint::Retro) => stage.options.tint = Tint::Accent,
        _ => {}
    }
}
