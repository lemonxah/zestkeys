use crate::backdrop::{self, Picker};
use crate::inputs::{self, Device};
use crate::player::Remote;
use crate::rack::{self, Rack};
use crate::shelf::{self, Own, Shelf};
use crate::stage::{Backdrop, Overlay, Screen, Stage, components};
use crate::{
    Control, DETAILS, Face, FIRST_PIANO_KEY, LAST_PIANO_KEY, Layout, PresetValues, Scene, Shared, clock,
};
use nice_plug::editor::dpi::LogicalSize;
use nice_plug::params::internals::ParamPtr;
use nice_plug::prelude::{Params, ResizeHint};
use nice_plug_iced::iced::{
    self, Color, Element, Fill, Pixels, Point, Radians, Rectangle, Renderer, Size, Subscription,
    Theme, Vector, alignment, mouse,
    theme::Style,
    widget::{canvas, shader::Shader, stack},
    widget::canvas::{Action, Canvas, Event, Frame, Geometry, LineCap, Path, Stroke, Text, path},
};
use nice_plug_iced::{IcedNiceContext, PersistentState};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

pub const WIDTH: f32 = 1200.0;
pub const HEIGHT: f32 = 780.0;
pub const SIZE: LogicalSize<f32> = LogicalSize::new(WIDTH, HEIGHT);
pub const RESIZE: ResizeHint =
    ResizeHint::resizable().with_min_logical_size(LogicalSize::new(800.0, 520.0));

const HEADER: f32 = 62.0;
const SCENE_TALL: f32 = 252.0;
const SCENE_SHORT: f32 = 118.0;
const KEYS: Rectangle = Rectangle { x: 20.0, y: 646.0, width: WIDTH - 40.0, height: 98.0 };
const MARGIN: f32 = 20.0;
const SPAN: f32 = WIDTH - 40.0;
const STAGE: Rectangle = Rectangle { x: 262.0, y: 14.0, width: 160.0, height: 34.0 };
const SWAP: Rectangle = Rectangle { x: 112.0, y: 14.0, width: 138.0, height: 34.0 };
const TILE: Size = Size { width: 226.0, height: 74.0 };
const TILES: usize = 5;
const SLOT: Rectangle = Rectangle { x: 440.0, y: 14.0, width: 320.0, height: 34.0 };
const NAME: Rectangle = Rectangle { x: 476.0, y: 17.0, width: 248.0, height: 28.0 };
const MIDI: Rectangle = Rectangle { x: 774.0, y: 14.0, width: 132.0, height: 34.0 };
const MIDI_ROW: Size = Size { width: 380.0, height: 36.0 };
const MIDI_HEAD: f32 = 34.0;
const MIDI_MOST: usize = 12;
const OPEN: Rectangle = Rectangle { x: 20.0, y: 749.0, width: 120.0, height: 25.0 };
const PLAY: Rectangle = Rectangle { x: 146.0, y: 749.0, width: 34.0, height: 25.0 };
const TAPE: Rectangle = Rectangle { x: 186.0, y: 749.0, width: 420.0, height: 25.0 };
const PACE: Rectangle = Rectangle { x: 612.0, y: 749.0, width: 64.0, height: 25.0 };
const PART: Rectangle = Rectangle { x: 682.0, y: 749.0, width: 210.0, height: 25.0 };
const PACES: [f32; 9] = [0.25, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.25, 1.5];
const MENU_ROWS: usize = 15;
const MENU_ROW: Size = Size { width: 208.0, height: 30.0 };
const MENU_HEAD: f32 = 28.0;
const MENU_FOOT: f32 = 46.0;
const CELL: Size = Size { width: 82.0, height: 92.0 };
const START: f32 = 0.75 * std::f32::consts::PI;
const SWEEP: f32 = 1.5 * std::f32::consts::PI;

const INK: Color = Color::from_rgb(0.055, 0.058, 0.066);
const PLATE: Color = Color::from_rgb(0.088, 0.093, 0.105);
const RIDGE: Color = Color::from_rgb(0.16, 0.168, 0.187);
const BONE: Color = Color::from_rgb(0.93, 0.915, 0.88);
const ASH: Color = Color::from_rgb(0.60, 0.61, 0.63);

pub struct EditorState {
    pub _keep: Arc<dyn Params>,
    pub map: Vec<(String, ParamPtr, String)>,
    pub shared: Arc<Shared>,
    pub layout: Arc<Layout>,
    pub presets: Arc<PresetValues>,
    pub own: Option<String>,
    pub names: Vec<&'static str>,
    pub page: usize,
    pub stage: Stage,
    pub picker: Picker,
    pub on_stage: bool,
    pub seen: u32,
    pub rack: Option<Rack>,
    pub player: Arc<Remote>,
}

impl EditorState {
    pub fn new(keep: Arc<dyn Params>, face: Face, rack: Option<Rack>, player: Arc<Remote>) -> Self {
        Self {
            _keep: keep,
            page: 0,
            own: None,
            stage: Stage::new(face.layout.scene == Scene::Screen),
            picker: Picker::default(),
            on_stage: false,
            seen: face.shared.written.load(Relaxed),
            map: face.map,
            shared: face.shared,
            layout: face.layout,
            presets: face.presets,
            names: face.names,
            rack,
            player,
        }
    }

    fn wear(&mut self, face: Face) {
        self.seen = face.shared.written.load(Relaxed);
        self.map = face.map;
        self.shared = face.shared;
        self.layout = face.layout;
        self.presets = face.presets;
        self.names = face.names;
        self.page = 0;
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Open,
    Play,
    Seek(f32),
    Pace(bool),
    Part(bool),
    Inputs(bool),
    Input(usize),
    Poll,
    Resized,
    Begin(usize),
    Set(usize, f32),
    End(usize),
    Once(usize, f32),
    Preset(usize),
    Menu(bool),
    Own(usize),
    Drop(usize),
    Scroll(i8),
    Type(char),
    Rub,
    Save,
    Page(usize),
    Manual(u8),
    Stage(bool),
    Tint,
    Backdrop,
    Overlay,
    Speed,
    Keys,
    Load,
    Choose(bool),
    Instrument(usize),
    Install,
}

struct Cell {
    area: Rectangle,
    control: Control,
    param: usize,
    level: Option<usize>,
}

struct Plate {
    area: Rectangle,
    title: &'static str,
}

pub struct Gui {
    state: PersistentState<EditorState>,
    ctx: IcedNiceContext,
    cells: Vec<Cell>,
    plates: Vec<Plate>,
    shown: Shown,
    menu: bool,
    wiring: bool,
    devices: Vec<Device>,
    choosing: bool,
    shelf: Shelf,
    own: Vec<Own>,
    draft: String,
    fresh: bool,
    doomed: Option<usize>,
    scroll: usize,
}

#[derive(Clone)]
struct Shown {
    glow: [f32; 128],
    held: [f32; 128],
    detail: [f32; DETAILS],
    peak: [f32; 2],
    voices: u32,
    last_cc: Option<(u8, u8)>,
}

impl Shown {
    fn new() -> Self {
        Self {
            glow: [0.0; 128],
            held: [0.0; 128],
            detail: [0.0; DETAILS],
            peak: [0.0; 2],
            voices: 0,
            last_cc: None,
        }
    }
}

fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgb(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t)
}

fn scene_height(layout: &Layout) -> f32 {
    let tall = matches!(layout.scene, Scene::Screen | Scene::Frets { .. });
    if layout.pages.len() > 1 && !tall { SCENE_SHORT } else { SCENE_TALL }
}

pub fn spill(layout: &Layout) -> Vec<String> {
    let tabs = if layout.pages.len() > 1 { 38.0 } else { 0.0 };
    let top = HEADER + scene_height(layout) + 16.0 + tabs;
    let mut faults = Vec::new();
    for page in &layout.pages {
        let (mut x, mut y, mut tall) = (MARGIN, top, 0.0f32);
        for section in &page.sections {
            let rows = section.controls.len().div_ceil(section.columns);
            let width = section.columns as f32 * CELL.width + 20.0;
            if x + width > MARGIN + SPAN + 1.0 {
                x = MARGIN;
                y += tall + 12.0;
                tall = 0.0;
            }
            x += width + 12.0;
            tall = tall.max(rows as f32 * CELL.height + 34.0);
            if y + tall > KEYS.y + 1.0 || width > SPAN + 1.0 {
                faults.push(format!("{} / {} does not fit", page.title, section.title));
            }
        }
    }
    faults
}

impl Gui {
    fn remember(&self) {
        let stage = &self.state.stage;
        backdrop::save(&stage.options, stage.photo.as_ref().map(|p| p.path.as_path()));
    }

    fn scene(&self) -> Rectangle {
        let layout = &self.state.layout;
        Rectangle { x: 0.0, y: HEADER, width: WIDTH, height: scene_height(layout) }
    }

    fn panel(&self) -> f32 {
        let scene = self.scene();
        scene.y + scene.height + 16.0
    }

    pub fn new(state: PersistentState<EditorState>, ctx: IcedNiceContext) -> Self {
        let shelf = Shelf::new(state.layout.title);
        let mut gui = Self {
            own: shelf.read(),
            shelf,
            draft: String::new(),
            fresh: true,
            doomed: None,
            scroll: 0,
            state,
            ctx,
            cells: Vec::new(),
            plates: Vec::new(),
            shown: Shown::new(),
            menu: false,
            wiring: false,
            devices: Vec::new(),
            choosing: false,
        };
        let saved = backdrop::restore(&mut gui.state.stage.options);
        if let Some(path) = saved {
            gui.state.picker.load(path);
        }
        gui.arrange();
        gui
    }

    fn position(&self) -> usize {
        let factory = self.state.names.len();
        match usize::try_from(self.state.shared.preset.load(Relaxed)) {
            Ok(i) => i,
            Err(_) => {
                let own = self.own.iter().position(|o| Some(&o.name) == self.state.own.as_ref());
                own.map_or(0, |i| factory + i)
            }
        }
    }

    fn title(&self) -> String {
        match usize::try_from(self.state.shared.preset.load(Relaxed)) {
            Ok(i) => self.state.names.get(i).copied().unwrap_or("").to_string(),
            Err(_) => self.state.own.clone().unwrap_or_default(),
        }
    }

    fn name_draft(&mut self) {
        self.draft = shelf::unused(&self.own);
        self.fresh = true;
    }

    fn find(&self, id: &str) -> usize {
        self.state.map.iter().position(|(i, _, _)| i == id).unwrap_or(0)
    }

    fn arrange(&mut self) {
        let layout = self.state.layout.clone();
        let top = self.panel() + if layout.pages.len() > 1 { 38.0 } else { 0.0 };
        let (mut x, mut y) = (MARGIN, top);
        let mut tall = 0.0f32;
        let mut cells = Vec::new();
        let mut plates = Vec::new();
        for section in &layout.pages[self.state.page.min(layout.pages.len() - 1)].sections {
            let rows = section.controls.len().div_ceil(section.columns);
            let width = section.columns as f32 * CELL.width + 20.0;
            let height = rows as f32 * CELL.height + 34.0;
            if x + width > MARGIN + SPAN + 1.0 {
                x = MARGIN;
                y += tall + 12.0;
                tall = 0.0;
            }
            plates.push(Plate {
                area: Rectangle { x, y, width, height },
                title: section.title,
            });
            for (i, control) in section.controls.iter().enumerate() {
                let column = (i % section.columns) as f32;
                let row = (i / section.columns) as f32;
                let (id, level) = match control {
                    Control::Knob(id, _) | Control::Switch(id, _) | Control::Choice(id, _) => {
                        (*id, None)
                    }
                    Control::Stop { id, level, .. } => (*id, Some(self.find(level))),
                };
                cells.push(Cell {
                    area: Rectangle {
                        x: x + 10.0 + column * CELL.width,
                        y: y + 28.0 + row * CELL.height,
                        width: CELL.width,
                        height: CELL.height,
                    },
                    control: *control,
                    param: self.find(id),
                    level,
                });
            }
            x += width + 12.0;
            tall = tall.max(height);
        }
        self.cells = cells;
        self.plates = plates;
    }

    pub fn theme(&self) -> Option<Theme> {
        Some(Theme::Dark)
    }

    pub fn style(&self, _theme: &Theme) -> Style {
        let clear = self.state.on_stage && self.state.stage.options.overlay == Overlay::Transparent;
        Style {
            background_color: if clear { Color::TRANSPARENT } else { INK },
            text_color: BONE,
        }
    }

    pub fn scale_factor(&self) -> f32 {
        self.ctx.user_scale_factor()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            iced::poll_events().map(|_| Message::Poll),
            iced::window_resized().map(|_| Message::Resized),
        ])
    }

    fn write(&self, param: usize, value: f32) {
        let ptr = self.state.map[param].1;
        unsafe { self.ctx.nice_context.raw_set_parameter_normalized(ptr, value) };
    }

    fn gesture(&self, param: usize, open: bool) {
        let ptr = self.state.map[param].1;
        unsafe {
            if open {
                self.ctx.nice_context.raw_begin_set_parameter(ptr);
            } else {
                self.ctx.nice_context.raw_end_set_parameter(ptr);
            }
        }
    }

    fn once(&self, param: usize, value: f32) {
        self.gesture(param, true);
        self.write(param, value);
        self.gesture(param, false);
    }

    fn switch(&mut self, to: usize) {
        self.choosing = false;
        let Some(mut rack) = self.state.rack.take() else { return };
        let from = rack.current();
        if from != to {
            for key in &self.state.shared.touch {
                key.store(0, Relaxed);
            }
            for key in 0..128 {
                self.state.stage.release(key, clock());
            }
            rack.own[from] = self.state.own.take();
            self.state.own = rack.own[to].clone();
            self.state.wear(rack.faces[to].clone());
            rack.choose(to);
            let retro = self.state.layout.scene == Scene::Screen;
            rack::backdrop_for(&mut self.state.stage, retro);
            self.shown = Shown::new();
            self.shelf = Shelf::new(self.state.layout.title);
            self.own = self.shelf.read();
            self.arrange();
        }
        self.state.rack = Some(rack);
    }

    pub fn update(&mut self, message: Message) {
        let shared = self.state.shared.clone();
        match message {
            Message::Poll => {
                if self.wiring {
                    self.devices = inputs::devices();
                }
                for (w, word) in shared.moved.iter().enumerate() {
                    let mut bits = word.swap(0, Relaxed);
                    while bits != 0 {
                        let param = w * 64 + bits.trailing_zeros() as usize;
                        bits &= bits - 1;
                        if let Some((_, ptr, _)) = self.state.map.get(param) {
                            self.once(param, unsafe { ptr.unmodulated_normalized_value() });
                        }
                    }
                }
                let raw = shared.last_cc.swap(u32::MAX, Relaxed);
                if raw != u32::MAX {
                    let cc = (raw >> 8) as u8;
                    self.shown.last_cc = Some((cc, raw as u8));
                }
                for (shown, glow) in self.shown.glow.iter_mut().zip(&shared.glow) {
                    let now = glow.load(Relaxed) as f32 / 255.0;
                    *shown = now.max(*shown * 0.8);
                }
                for (shown, held) in self.shown.held.iter_mut().zip(&shared.held) {
                    let now = held.load(Relaxed) as f32 / 127.0;
                    *shown = if now > 0.0 { 0.55 + 0.45 * now } else { *shown * 0.55 };
                }
                for (shown, detail) in self.shown.detail.iter_mut().zip(&shared.detail) {
                    *shown = f32::from_bits(detail.load(Relaxed));
                }
                let mut seen = self.state.seen;
                let stage = &mut self.state.stage;
                shared.read(&mut seen, |e| {
                    if e.velocity > 0 {
                        stage.press(e.key, e.velocity as f32 / 127.0, e.time);
                    } else {
                        stage.release(e.key, e.time);
                    }
                });
                stage.tidy(clock());
                self.state.seen = seen;
                if let Some((photo, chosen)) = self.state.picker.take() {
                    self.state.stage.photo = Some(photo);
                    if chosen {
                        self.state.stage.options.backdrop = Backdrop::Image;
                        self.remember();
                    }
                }
                for (shown, peak) in self.shown.peak.iter_mut().zip(&shared.peak) {
                    *shown = f32::from_bits(peak.load(Relaxed));
                }
                self.shown.voices = shared.voices.load(Relaxed);
            }
            Message::Resized => self.ctx.sync_window_size(),
            Message::Begin(p) => self.gesture(p, true),
            Message::Set(p, v) => self.write(p, v),
            Message::End(p) => self.gesture(p, false),
            Message::Once(p, v) => self.once(p, v),
            Message::Open => self.state.player.ask(),
            Message::Play => self.state.player.toggle(),
            Message::Seek(t) => {
                if let Some(song) = self.state.player.song() {
                    self.state.player.jump(t as f64 * song.length);
                }
            }
            Message::Pace(up) => {
                let now = self.state.player.speed();
                let near = PACES.iter().position(|p| (p - now).abs() < 0.01).unwrap_or(6);
                let next = if up { (near + 1) % PACES.len() } else { (near + PACES.len() - 1) % PACES.len() };
                self.state.player.set_speed(PACES[next]);
            }
            Message::Part(back) => self.state.player.next_part(back),
            Message::Inputs(open) => {
                self.wiring = open;
                self.devices = inputs::devices();
            }
            Message::Input(i) => {
                if let Some(device) = self.devices.get(i) {
                    inputs::link(&device.port, !device.linked);
                }
            }
            Message::Menu(open) => {
                self.menu = open;
                self.doomed = None;
                self.scroll = 0;
                if open {
                    self.own = self.shelf.read();
                    let current = self.position();
                    self.name_draft();
                    if current >= self.state.names.len() {
                        self.draft = self.title();
                    }
                }
            }
            Message::Own(i) => {
                self.menu = false;
                if let Some(own) = self.own.get(i) {
                    for (param, (id, ptr, _)) in self.state.map.iter().enumerate() {
                        let value = match own.values.iter().find(|(name, _)| name == id) {
                            Some((_, v)) => unsafe { ptr.preview_normalized(*v) },
                            None => unsafe { ptr.default_normalized_value() },
                        };
                        self.once(param, value);
                    }
                    self.state.own = Some(own.name.clone());
                    shared.preset.store(-1, Relaxed);
                }
            }
            Message::Drop(i) => {
                if self.doomed != Some(i) {
                    self.doomed = Some(i);
                } else if let Some(own) = self.own.get(i) {
                    self.shelf.remove(&own.name);
                    self.own = self.shelf.read();
                    self.doomed = None;
                    self.name_draft();
                }
            }
            Message::Scroll(step) => self.scroll = self.scroll.saturating_add_signed(step as isize),
            Message::Type(c) => {
                if std::mem::take(&mut self.fresh) {
                    self.draft.clear();
                }
                shelf::extend(&mut self.draft, c);
            }
            Message::Rub => {
                if std::mem::take(&mut self.fresh) {
                    self.draft.clear();
                }
                self.draft.pop();
            }
            Message::Save => {
                let map = self.state.map.iter();
                let own = Own {
                    name: self.draft.trim().to_string(),
                    values: map.map(|(id, ptr, _)| (id.clone(), unsafe { ptr.unmodulated_plain_value() })).collect(),
                };
                if self.shelf.write(&own) {
                    self.menu = false;
                    self.own = self.shelf.read();
                    self.state.own = Some(own.name);
                    shared.preset.store(-1, Relaxed);
                }
            }
            Message::Preset(i) => {
                self.menu = false;
                let presets = self.state.presets.clone();
                if let Some(values) = presets.0.get(i) {
                    for (param, value) in values {
                        self.once(*param, *value);
                    }
                    shared.preset.store(i as i32, Relaxed);
                }
            }
            Message::Page(p) => {
                self.state.page = p;
                self.arrange();
            }
            Message::Manual(m) => shared.manual.store(m, Relaxed),
            Message::Stage(on) => self.state.on_stage = on,
            Message::Tint => {
                let o = &mut self.state.stage.options;
                o.tint = o.tint.next();
                self.remember();
            }
            Message::Load => self.state.picker.ask(),
            Message::Choose(open) => {
                self.choosing = open;
                if let Some(rack) = &mut self.state.rack {
                    rack.status.clear();
                }
            }
            Message::Instrument(i) => self.switch(i),
            Message::Install => {
                if let Some(rack) = &mut self.state.rack
                    && let Some(install) = rack.install
                {
                    rack.status = install();
                }
            }
            Message::Backdrop => {
                let image = self.state.stage.photo.is_some();
                let o = &mut self.state.stage.options;
                o.backdrop = o.backdrop.next(image);
                self.remember();
            }
            Message::Overlay => {
                let o = &mut self.state.stage.options;
                o.overlay = o.overlay.next();
            }
            Message::Keys => {
                let o = &mut self.state.stage.options;
                o.keys = !o.keys;
                self.remember();
            }
            Message::Speed => {
                let o = &mut self.state.stage.options;
                o.speed = if o.speed > 300.0 { 90.0 } else { o.speed * 1.4 };
                self.remember();
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let face = Canvas::new(self).width(Fill).height(Fill);
        if !self.state.on_stage {
            if self.choosing {
                return stack![face, Canvas::new(Choose(self)).width(Fill).height(Fill)].into();
            }
            if self.wiring {
                return stack![face, Canvas::new(Wiring(self)).width(Fill).height(Fill)].into();
            }
            if self.menu {
                return stack![face, Canvas::new(Menu(self)).width(Fill).height(Fill)].into();
            }
            return face.into();
        }
        let screen = Screen(move |bounds: Rectangle| {
            let frame = self.frame(bounds);
            self.state.stage.picture(clock(), components(self.accent()), frame.keys.y, WIDTH, |key| {
                let area = Self::key_area(key, frame.keys);
                (area.x, area.width, Self::is_black(key))
            })
        });
        stack![Shader::new(screen).width(Fill).height(Fill), face].into()
    }

    fn frame(&self, bounds: Rectangle) -> View {
        if self.state.on_stage {
            let k = bounds.width / WIDTH;
            let height = bounds.height / k;
            let shown = self.state.stage.options.keys;
            let tall = if shown { (height * 0.2).min(128.0) } else { 0.0 };
            View {
                k,
                offset: Vector::ZERO,
                keys: Rectangle { x: 0.0, y: height - tall, width: WIDTH, height: tall },
            }
        } else {
            let k = (bounds.width / WIDTH).min(bounds.height / HEIGHT);
            View {
                k,
                offset: Vector::new(
                    (bounds.width - WIDTH * k) * 0.5,
                    (bounds.height - HEIGHT * k) * 0.5,
                ),
                keys: KEYS,
            }
        }
    }

    fn stage_tab(i: usize) -> Rectangle {
        Rectangle { x: 14.0 + i as f32 * 168.0, y: 14.0, width: 162.0, height: 30.0 }
    }

    fn accent(&self) -> Color {
        let [r, g, b] = self.state.layout.accent;
        Color::from_rgb(r, g, b)
    }

    fn value(&self, param: usize) -> f32 {
        unsafe { self.state.map[param].1.unmodulated_normalized_value() }
    }

    fn page_tab(&self, i: usize) -> Rectangle {
        Rectangle { x: MARGIN + i as f32 * 138.0, y: self.panel(), width: 130.0, height: 28.0 }
    }

    fn manual_tab(&self, i: usize) -> Rectangle {
        let n = self.state.layout.manuals.len() as f32;
        Rectangle {
            x: MARGIN + SPAN - (n - i as f32) * 92.0 + 8.0,
            y: self.panel(),
            width: 84.0,
            height: 28.0,
        }
    }

    fn preset_arrow(&self, side: usize) -> Rectangle {
        Rectangle { x: [440.0, 726.0][side], y: 16.0, width: 34.0, height: 30.0 }
    }

    fn is_black(key: u8) -> bool {
        matches!(key % 12, 1 | 3 | 6 | 8 | 10)
    }

    fn key_area(key: u8, keys: Rectangle) -> Rectangle {
        let whites = |to: u8| (FIRST_PIANO_KEY..to).filter(|k| !Self::is_black(*k)).count() as f32;
        let w = keys.width / 52.0;
        let x = keys.x + whites(key) * w;
        if Self::is_black(key) {
            Rectangle { x: x - w * 0.31, y: keys.y, width: w * 0.62, height: keys.height * 0.63 }
        } else {
            Rectangle { x, y: keys.y, width: w - 1.0, height: keys.height }
        }
    }

    fn key_at(&self, p: Point, keys: Rectangle) -> Option<(u8, f32)> {
        let hit = |black: bool| {
            (FIRST_PIANO_KEY..=LAST_PIANO_KEY)
                .filter(|k| Self::is_black(*k) == black)
                .find(|k| Self::key_area(*k, keys).contains(p))
        };
        let key = hit(true).or_else(|| hit(false))?;
        let area = Self::key_area(key, keys);
        Some((key, (0.25 + 0.75 * (p.y - area.y) / area.height).clamp(0.05, 1.0)))
    }

    fn play(&self, key: Option<(u8, f32)>, state: &mut Interaction) {
        let next = key.map(|(k, _)| k);
        if state.key == next {
            return;
        }
        if let Some(old) = state.key {
            self.state.shared.touch[old as usize].store(0, Relaxed);
        }
        if let Some((k, v)) = key {
            self.state.shared.touch[k as usize].store((v * 127.0) as u8, Relaxed);
        }
        state.key = next;
    }

    fn tick(&self, param: usize, forward: bool) -> f32 {
        let now = self.value(param);
        match unsafe { self.state.map[param].1.step_count() } {
            Some(n) if n > 0 => {
                let step = (now * n as f32).round() as usize;
                let next = if forward { (step + 1) % (n + 1) } else { (step + n) % (n + 1) };
                next as f32 / n as f32
            }
            _ => now,
        }
    }
}

#[derive(Default)]
pub struct Interaction {
    drag: Option<Drag>,
    key: Option<u8>,
    playing: bool,
    seeking: bool,
    fine: bool,
    click: Option<(usize, Instant)>,
    moved: Option<Instant>,
}

struct View {
    k: f32,
    offset: Vector,
    keys: Rectangle,
}

struct Drag {
    param: usize,
    from: f32,
    value: f32,
}

struct Pen<'a> {
    frame: &'a mut Frame,
}

impl Pen<'_> {
    fn fill(&mut self, r: Rectangle, radius: f32, c: Color) {
        let path = Path::rounded_rectangle(r.position(), r.size(), radius.into());
        self.frame.fill(&path, c);
    }

    fn arc(&mut self, centre: Point, radius: f32, from: f32, to: f32, c: Color, width: f32) {
        if to - from < 0.01 {
            return;
        }
        let path = Path::new(|b| {
            b.arc(path::Arc {
                center: centre,
                radius,
                start_angle: Radians(from),
                end_angle: Radians(to),
            })
        });
        let stroke = Stroke::default()
            .with_color(c)
            .with_width(width)
            .with_line_cap(LineCap::Round);
        self.frame.stroke(&path, stroke);
    }

    fn line(&mut self, a: Point, b: Point, c: Color, width: f32) {
        self.frame
            .stroke(&Path::line(a, b), Stroke::default().with_color(c).with_width(width));
    }

    fn chevron(&mut self, c: Point, up: bool, ink: Color) {
        let tip = if up { -1.0 } else { 1.0 };
        let shape = Path::new(|b| {
            b.move_to(Point::new(c.x, c.y + tip * 4.0));
            b.line_to(Point::new(c.x - 6.0, c.y - tip * 3.0));
            b.line_to(Point::new(c.x + 6.0, c.y - tip * 3.0));
            b.close();
        });
        self.frame.fill(&shape, ink);
    }

    fn text(&mut self, s: impl Into<String>, at: Point, size: f32, c: Color, x: Align) {
        self.write(s, at, size, c, x, iced::Font::default());
    }

    fn pixel(&mut self, s: impl Into<String>, at: Point, c: Color, x: Align) {
        let font = iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::MONOSPACE };
        self.write(s, at, 15.0, c, x, font);
    }

    fn write(&mut self, s: impl Into<String>, at: Point, size: f32, c: Color, x: Align, font: iced::Font) {
        self.frame.fill_text(Text {
            font,
            content: s.into(),
            position: at,
            color: c,
            size: Pixels(size),
            align_x: match x {
                Align::Left => iced::widget::text::Alignment::Left,
                Align::Centre => iced::widget::text::Alignment::Center,
                Align::Right => iced::widget::text::Alignment::Right,
            },
            align_y: alignment::Vertical::Center,
            ..Text::default()
        });
    }
}

#[derive(Clone, Copy)]
enum Align {
    Left,
    Centre,
    Right,
}

impl Gui {
    fn draw_header(&self, pen: &mut Pen) {
        let accent = self.accent();
        pen.text("ZESTKEYS", Point::new(22.0, 22.0), 12.0, accent, Align::Left);
        pen.text(self.state.layout.title, Point::new(21.0, 42.0), 22.0, BONE, Align::Left);
        if self.state.rack.is_some() {
            pen.fill(SWAP, 6.0, with_alpha(accent, 0.18));
            pen.text("Instruments", Point::new(SWAP.x + 12.0, SWAP.center_y()), 14.0, BONE, Align::Left);
            pen.chevron(Point::new(SWAP.x + SWAP.width - 15.0, SWAP.center_y()), self.choosing, accent);
        }
        pen.fill(STAGE, 6.0, with_alpha(accent, 0.18));
        pen.text("Stage view", STAGE.center(), 14.0, BONE, Align::Centre);
        pen.fill(SLOT, 6.0, PLATE);
        pen.fill(NAME, 5.0, RIDGE);
        for (side, tip) in [(0, -1.0f32), (1, 1.0)] {
            let c = self.preset_arrow(side).center();
            let arrow = Path::new(|b| {
                b.move_to(Point::new(c.x + tip * 5.0, c.y));
                b.line_to(Point::new(c.x - tip * 3.5, c.y - 6.0));
                b.line_to(Point::new(c.x - tip * 3.5, c.y + 6.0));
                b.close();
            });
            pen.frame.fill(&arrow, BONE);
        }
        if inputs::available() {
            pen.fill(MIDI, 6.0, with_alpha(accent, 0.18));
            pen.text("MIDI inputs", Point::new(MIDI.x + 14.0, MIDI.center_y()), 14.0, BONE, Align::Left);
            pen.chevron(Point::new(MIDI.x + MIDI.width - 16.0, MIDI.center_y()), self.wiring, accent);
        }
        let name = self.title();
        pen.text(name, NAME.center(), 15.0, BONE, Align::Centre);
        pen.chevron(Point::new(NAME.x + NAME.width - 16.0, NAME.center_y()), self.menu, accent);
        pen.text(
            format!("{} sounding", self.shown.voices),
            Point::new(WIDTH - 200.0, 31.0),
            12.0,
            ASH,
            Align::Right,
        );
        for side in 0..2 {
            let r = Rectangle {
                x: WIDTH - 180.0,
                y: 24.0 + side as f32 * 9.0,
                width: 158.0,
                height: 5.0,
            };
            pen.fill(r, 2.0, RIDGE);
            let db = 20.0 * self.shown.peak[side].max(1.0e-6).log10();
            let t = ((db + 54.0) / 54.0).clamp(0.0, 1.0);
            let c = if db > -1.0 { Color::from_rgb(0.92, 0.34, 0.25) } else { accent };
            if t > 0.02 {
                pen.fill(Rectangle { width: r.width * t, ..r }, 2.0, c);
            }
        }
    }

    fn draw_scene(&self, pen: &mut Pen) {
        let scene = self.scene();
        let accent = self.accent();
        let (low, high) = self.state.layout.range;
        pen.fill(scene, 0.0, Color::from_rgb(0.036, 0.038, 0.044));
        let count = (high - low) as f32 + 1.0;
        match self.state.layout.scene {
            Scene::Strings => {
                for key in low..=high {
                    let t = (key - low) as f32 / count;
                    let area = Self::key_area(key, KEYS);
                    let x = area.x + area.width * 0.5;
                    let glow = self.shown.glow[key as usize];
                    let length = scene.height * (0.80 * (1.0 - t).powf(0.75) + 0.14);
                    let bottom = scene.y + scene.height;
                    let top = bottom - length;
                    let copper = Color::from_rgb(0.55, 0.36, 0.24);
                    let steel = Color::from_rgb(0.46, 0.48, 0.52);
                    let base = if t < 0.3 { copper } else { steel };
                    let c = with_alpha(blend(base, accent, glow), 0.4 + 0.6 * glow);
                    let width = (2.4 * (1.0 - t)).max(0.9);
                    let swing = glow * 5.0;
                    let string = |bow: f32| {
                        Path::new(|b| {
                            b.move_to(Point::new(x, top));
                            b.quadratic_curve_to(
                                Point::new(x + bow, (top + bottom) * 0.5),
                                Point::new(x, bottom),
                            );
                        })
                    };
                    if swing > 0.3 {
                        for bow in [-swing, swing] {
                            pen.frame.stroke(
                                &string(bow),
                                Stroke::default().with_color(c).with_width(width * 0.7),
                            );
                        }
                    } else {
                        pen.line(Point::new(x, top), Point::new(x, bottom), c, width);
                    }
                    pen.frame.fill(&Path::circle(Point::new(x, top), 1.8), with_alpha(BONE, 0.5));
                }
            }
            Scene::Pipes => {
                for key in low..=high {
                    let i = key - low;
                    let rank = if i % 2 == 0 { i as f32 / 2.0 } else { count - 1.0 - i as f32 / 2.0 };
                    let t = i as f32 / count;
                    let step = (scene.width - 40.0) / count;
                    let x = 20.0 + (rank.round() + 0.5) * step;
                    let glow = self.shown.glow[key as usize];
                    let height = scene.height * (0.9 * 2.0f32.powf(-t * 1.9) + 0.03);
                    let width = step * (0.86 - 0.42 * t);
                    let bottom = scene.y + scene.height;
                    let tin = Color::from_rgb(0.40, 0.42, 0.45);
                    let body = blend(tin, accent, glow * 0.9);
                    let mouth = bottom - 20.0;
                    pen.fill(
                        Rectangle { x: x - width / 2.0, y: bottom - height, width, height: height - 20.0 },
                        1.5,
                        body,
                    );
                    pen.fill(
                        Rectangle {
                            x: x - width * 0.32,
                            y: bottom - height + 2.0,
                            width: width * 0.16,
                            height: height - 28.0,
                        },
                        0.5,
                        with_alpha(BONE, 0.22),
                    );
                    let foot = Path::new(|b| {
                        b.move_to(Point::new(x - width / 2.0, mouth));
                        b.line_to(Point::new(x + width / 2.0, mouth));
                        b.line_to(Point::new(x + 1.2, bottom));
                        b.line_to(Point::new(x - 1.2, bottom));
                        b.close();
                    });
                    pen.frame.fill(&foot, blend(body, INK, 0.35));
                    pen.fill(
                        Rectangle { x: x - width * 0.32, y: mouth - 4.5, width: width * 0.64, height: 3.5 },
                        1.0,
                        blend(INK, BONE, glow),
                    );
                }
            }
            Scene::Frets { open } => {
                let (left, right) = (60.0, WIDTH - 60.0);
                let fret = |n: f32| left + (right - left) * (1.0 - 2.0f32.powf(-n / 12.0)) / 0.78;
                let neck = Rectangle {
                    x: left,
                    y: scene.y + 9.0,
                    width: right - left,
                    height: scene.height - 18.0,
                };
                pen.fill(neck, 3.0, Color::from_rgb(0.135, 0.092, 0.066));
                for n in 0..=24 {
                    let x = fret(n as f32);
                    if x <= right {
                        let nut = n == 0;
                        let c = if nut { BONE } else { Color::from_rgb(0.45, 0.44, 0.42) };
                        let (a, b) = (neck.y, neck.y + neck.height);
                        pen.line(Point::new(x, a), Point::new(x, b), c, if nut { 4.0 } else { 1.6 });
                    }
                    if matches!(n, 3 | 5 | 7 | 9 | 12 | 15 | 17 | 19 | 21) {
                        let x = (fret(n as f32 - 1.0) + x) * 0.5;
                        let dot = Path::circle(Point::new(x, neck.center_y()), 4.0);
                        pen.frame.fill(&dot, with_alpha(BONE, 0.35));
                    }
                }
                let gap = neck.height / open.len() as f32;
                for i in 0..open.len() {
                    let y = neck.y + (open.len() - 1 - i) as f32 * gap + gap * 0.5;
                    let raw = self.shown.detail[i];
                    let (stop, glow) = (raw.trunc(), raw.fract().abs());
                    let steel = Color::from_rgb(0.66, 0.66, 0.68);
                    let c = blend(steel, accent, glow);
                    let width = 1.0 + 1.9 * (1.0 - i as f32 / open.len() as f32);
                    let x = fret((stop - 0.45).max(0.0)).min(right);
                    pen.line(Point::new(left - 40.0, y), Point::new(x, y), steel, width);
                    let swing = (clock() as f32 * 70.0 + i as f32).sin() * glow * 5.0;
                    let string = Path::new(|b| {
                        b.move_to(Point::new(x, y));
                        b.quadratic_curve_to(
                            Point::new((x + WIDTH) * 0.5, y + swing),
                            Point::new(WIDTH, y),
                        );
                    });
                    pen.frame.stroke(&string, Stroke::default().with_color(c).with_width(width));
                    if glow > 0.08 && stop > 0.0 {
                        pen.frame.fill(&Path::circle(Point::new(x, y), 6.5), with_alpha(accent, 0.3 + 0.7 * glow));
                    }
                }
            }
            Scene::Holes => {
                let middle = scene.center_y();
                let (left, right) = (scene.x + 24.0, scene.x + scene.width - 24.0);
                let bore = |x: f32| {
                    let t = (x - left) / (right - left);
                    scene.height * (0.13 + 0.10 * (1.0 - t) + 0.17 * (-t * 14.0).exp())
                };
                let body = Path::new(|b| {
                    b.move_to(Point::new(left, middle - bore(left)));
                    for i in 1..=60 {
                        let x = left + (right - left) * i as f32 / 60.0;
                        b.line_to(Point::new(x, middle - bore(x)));
                    }
                    for i in (0..=60).rev() {
                        let x = left + (right - left) * i as f32 / 60.0;
                        b.line_to(Point::new(x, middle + bore(x)));
                    }
                    b.close();
                });
                pen.frame.fill(&body, blend(INK, accent, 0.20));
                pen.frame.stroke(&body, Stroke::default().with_color(with_alpha(accent, 0.45)).with_width(1.4));
                let glow = |key: u8| self.shown.glow[key as usize];
                let sounding = (low..=high).rev().find(|k| glow(*k) > 0.04);
                for key in low..=high {
                    let area = Self::key_area(key, KEYS);
                    let centre = Point::new(area.x + area.width * 0.5, middle);
                    let size = (bore(centre.x) * 0.36).min(4.6);
                    let own = glow(key);
                    let open = sounding.is_some_and(|k| key < k);
                    let rim = Path::circle(centre, size);
                    let c = if open { INK } else { blend(Color::from_rgb(0.62, 0.60, 0.55), accent, own) };
                    pen.frame.fill(&rim, c);
                    pen.frame.stroke(&rim, Stroke::default().with_color(with_alpha(BONE, 0.45)).with_width(1.0));
                }
                if let Some(key) = sounding {
                    let area = Self::key_area(key, KEYS);
                    let from = area.x + area.width * 0.5;
                    let swing = (clock() as f32 * 40.0).sin();
                    for side in [-1.0f32, 1.0] {
                        let wave = Path::new(|b| {
                            for i in 0..=80 {
                                let t = i as f32 / 80.0;
                                let x = from + (right - from) * t;
                                let y = middle + side * swing * bore(x) * 0.8 * (t * std::f32::consts::PI).sin();
                                if i == 0 {
                                    b.move_to(Point::new(x, y));
                                } else {
                                    b.line_to(Point::new(x, y));
                                }
                            }
                        });
                        let c = with_alpha(accent, 0.25 + 0.6 * glow(key));
                        pen.frame.stroke(&wave, Stroke::default().with_color(c).with_width(1.8));
                    }
                }
            }
            Scene::Pads { names } => {
                let rows = if scene.height > 200.0 { 2 } else { 1 };
                let columns = names.len().div_ceil(rows);
                let step = (scene.width - 40.0) / columns as f32;
                let size = if rows > 1 { 38.0 } else { 27.0 };
                for (i, name) in names.iter().enumerate() {
                    let hit = self.shown.detail[i].clamp(0.0, 1.0);
                    let centre = Point::new(
                        20.0 + ((i % columns) as f32 + 0.5) * step,
                        scene.y + 52.0 + (i / columns) as f32 * 122.0,
                    );
                    let radius = size + hit * 6.0;
                    if hit > 0.02 {
                        pen.frame.fill(&Path::circle(centre, radius + 9.0), with_alpha(accent, hit * 0.4));
                    }
                    pen.frame.fill(&Path::circle(centre, radius), blend(RIDGE, accent, hit));
                    pen.frame.fill(&Path::circle(centre, radius - 4.0), blend(PLATE, BONE, hit * 0.8));
                    let at = Point::new(centre.x, centre.y + size + 22.0);
                    pen.text(*name, at, 11.5, blend(ASH, BONE, hit), Align::Centre);
                }
            }
            Scene::Scope => {
                let mid = scene.y + scene.height * 0.5;
                for i in 1..8 {
                    let x = scene.width * i as f32 / 8.0;
                    pen.line(Point::new(x, scene.y), Point::new(x, scene.y + scene.height), with_alpha(BONE, 0.04), 1.0);
                }
                pen.line(Point::new(0.0, mid), Point::new(WIDTH, mid), with_alpha(BONE, 0.08), 1.0);
                let area = Rectangle { x: 20.0, y: scene.y + 6.0, width: WIDTH - 40.0, height: scene.height - 12.0 };
                self.draw_trace(pen, 0, area, 1.6, with_alpha(accent, 0.22), 7.0);
                self.draw_trace(pen, 0, area, 1.6, accent, 1.8);
            }
            Scene::Screen => self.draw_screen(pen, scene),
        }
        pen.fill(
            Rectangle { x: 0.0, y: scene.y + scene.height, width: WIDTH, height: 2.0 },
            0.0,
            with_alpha(accent, 0.55),
        );
    }

    fn draw_trace(&self, pen: &mut Pen, lane: usize, area: Rectangle, gain: f32, c: Color, width: f32) {
        let trace = &self.state.shared.traces[lane];
        let path = Path::new(|b| {
            for (i, x) in trace.iter().enumerate() {
                let y = (f32::from_bits(x.load(Relaxed)) * gain).clamp(-1.0, 1.0);
                let p = Point::new(
                    area.x + area.width * i as f32 / (trace.len() - 1) as f32,
                    area.center_y() - y * area.height * 0.5,
                );
                if i == 0 { b.move_to(p) } else { b.line_to(p) }
            }
        });
        pen.frame.stroke(&path, Stroke::default().with_color(c).with_width(width));
    }

    fn draw_screen(&self, pen: &mut Pen, scene: Rectangle) {
        let border = Color::from_rgb8(0x78, 0x69, 0xC4);
        let blue = Color::from_rgb8(0x40, 0x31, 0x8D);
        let bars = [0x6C5EB5u32, 0x70A4B2, 0x9AD284, 0xB8C76F, 0x9A6759, 0x68372B, 0x6F3D86, 0x588D43];
        let time = clock() as f32;
        let loud = (self.shown.peak[0].max(self.shown.peak[1]) * 1.3).min(1.0);
        pen.fill(scene, 0.0, border);
        if self.shown.voices > 0 {
            for i in 0..16 {
                let t = i as f32 / 16.0;
                let y = scene.y + scene.height * (0.5 + 0.5 * (time * 1.7 + t * 5.0).sin()) - 5.0;
                let c = bars[i % bars.len()];
                let c = Color::from_rgb8((c >> 16) as u8, (c >> 8) as u8, c as u8);
                for (inset, alpha) in [(0.0, 0.35), (3.0, 0.6), (5.0, 0.9)] {
                    let bar = Rectangle {
                        x: 0.0,
                        y: (y + inset).clamp(scene.y, scene.y + scene.height - 1.0),
                        width: WIDTH,
                        height: (14.0f32 - 2.0 * inset).min(scene.y + scene.height - y - inset).max(0.0),
                    };
                    pen.fill(bar, 0.0, with_alpha(c, alpha * loud));
                }
            }
        }
        let inner = Rectangle { x: 90.0, y: scene.y + 18.0, width: WIDTH - 180.0, height: scene.height - 36.0 };
        pen.fill(inner, 0.0, blue);
        let left = inner.x + 16.0;
        let centre = inner.center_x();
        pen.pixel("**** ZESTKEYS 64 BASIC V2 ****", Point::new(centre, inner.y + 18.0), border, Align::Centre);
        let free = 38911 - self.shown.voices as i32 * 1024;
        let line = format!("64K RAM SYSTEM  {free} BASIC BYTES FREE");
        pen.pixel(line, Point::new(centre, inner.y + 38.0), border, Align::Centre);
        let name = self.title().to_uppercase();
        pen.pixel(format!("LOAD \"{name}\",8,1"), Point::new(left, inner.y + 60.0), border, Align::Left);
        pen.pixel("READY.", Point::new(left, inner.y + 78.0), border, Align::Left);
        if time.fract() < 0.5 {
            pen.fill(Rectangle { x: left, y: inner.y + 88.0, width: 10.0, height: 14.0 }, 0.0, border);
        }
        let step = (inner.width - 32.0) / 3.0;
        let tints = [0x9AD284u32, 0x70A4B2, 0xB8C76F];
        for (lane, c) in tints.into_iter().enumerate() {
            let area = Rectangle {
                x: left + lane as f32 * step + 4.0,
                y: inner.y + 112.0,
                width: step - 14.0,
                height: inner.height - 122.0,
            };
            let c = Color::from_rgb8((c >> 16) as u8, (c >> 8) as u8, c as u8);
            pen.fill(area, 0.0, Color::from_rgba8(0, 0, 0, 0.28));
            self.draw_trace(pen, lane, area, 0.9, c, 2.0);
            let label = format!("VOICE {}", lane + 1);
            pen.pixel(label, Point::new(area.x + 8.0, area.y + 12.0), with_alpha(c, 0.8), Align::Left);
        }
    }

    fn draw_tab(&self, pen: &mut Pen, r: Rectangle, title: &str, on: bool) {
        if on {
            pen.fill(r, 5.0, RIDGE);
        }
        pen.text(title, r.center(), 13.0, if on { BONE } else { ASH }, Align::Centre);
    }

    fn draw_cell(&self, pen: &mut Pen, cell: &Cell, state: &Interaction, hover: bool) {
        let accent = self.accent();
        let ptr = self.state.map[cell.param].1;
        let dragged = state.drag.as_ref().filter(|d| d.param == cell.param);
        let value = dragged.map_or_else(|| self.value(cell.param), |d| d.value);
        let shown = |p: ParamPtr, v: f32| unsafe { p.normalized_value_to_string(v, true) };
        let middle = cell.area.center_x();
        let label = Point::new(middle, cell.area.y + 80.0);
        match cell.control {
            Control::Knob(_, name) => {
                let centre = Point::new(middle, cell.area.y + 36.0);
                pen.arc(centre, 26.0, START, START + SWEEP, RIDGE, 3.5);
                let origin = unsafe { ptr.preview_plain(0.0) };
                let zero = if origin < 0.0 { unsafe { ptr.preview_normalized(0.0) } } else { 0.0 };
                let at = |v: f32| START + SWEEP * v;
                pen.arc(centre, 26.0, at(value.min(zero)), at(value.max(zero)), accent, 3.5);
                pen.frame.fill(
                    &Path::circle(centre, 19.5),
                    if hover { Color::from_rgb(0.21, 0.22, 0.245) } else { RIDGE },
                );
                let a = at(value);
                let tip = |r: f32| Point::new(centre.x + a.cos() * r, centre.y + a.sin() * r);
                pen.line(tip(8.0), tip(16.5), BONE, 2.4);
                let detail = hover || dragged.is_some();
                let text = if detail { shown(ptr, value) } else { name.to_string() };
                pen.text(text, label, 12.0, if detail { BONE } else { ASH }, Align::Centre);
            }
            Control::Switch(_, name) => {
                let r = Rectangle { x: middle - 21.0, y: cell.area.y + 25.0, width: 42.0, height: 22.0 };
                let on = value >= 0.5;
                pen.fill(r, 11.0, if on { accent } else { RIDGE });
                let x = if on { r.x + 31.0 } else { r.x + 11.0 };
                pen.frame.fill(&Path::circle(Point::new(x, r.center_y()), 8.0), if on { INK } else { ASH });
                pen.text(name, label, 12.0, if on || hover { BONE } else { ASH }, Align::Centre);
            }
            Control::Choice(_, name) => {
                let r = Rectangle {
                    x: cell.area.x + 2.0,
                    y: cell.area.y + 22.0,
                    width: cell.area.width - 4.0,
                    height: 28.0,
                };
                pen.fill(r, 5.0, if hover { Color::from_rgb(0.21, 0.22, 0.245) } else { RIDGE });
                pen.text(shown(ptr, value), r.center(), 11.5, BONE, Align::Centre);
                pen.text(name, label, 12.0, ASH, Align::Centre);
            }
            Control::Stop { name, feet, .. } => {
                let on = value >= 0.5;
                let centre = Point::new(middle, cell.area.y + 38.0);
                let radius = if on { 29.0 } else { 26.0 };
                if on {
                    pen.frame.fill(&Path::circle(centre, 34.0), with_alpha(accent, 0.28));
                }
                pen.frame.fill(&Path::circle(centre, radius + 2.0), Color::from_rgb(0.30, 0.19, 0.11));
                let ivory = if on { BONE } else { Color::from_rgb(0.50, 0.485, 0.45) };
                pen.frame.fill(&Path::circle(centre, radius - 2.0), ivory);
                pen.text(feet, centre, 14.0, INK, Align::Centre);
                if let Some(level) = cell.level {
                    let v = self.value(level);
                    let zero = unsafe { self.state.map[level].1.default_normalized_value() };
                    if (v - zero).abs() > 0.005 {
                        let (a, b) = (START + SWEEP * v.min(zero), START + SWEEP * v.max(zero));
                        pen.arc(centre, 34.0, a, b, accent, 2.5);
                    }
                }
                let text = match cell.level {
                    Some(level) if hover => shown(self.state.map[level].1, self.value(level)),
                    _ => name.to_string(),
                };
                pen.text(text, label, 12.0, if on || hover { BONE } else { ASH }, Align::Centre);
            }
        }
    }

    fn draw_keys(&self, pen: &mut Pen, keys: Rectangle) {
        let accent = self.accent();
        let (low, high) = self.state.shared.range().unwrap_or(self.state.layout.range);
        pen.fill(Rectangle { height: keys.height + 2.0, ..keys }, 0.0, INK);
        for black in [false, true] {
            for key in (FIRST_PIANO_KEY..=LAST_PIANO_KEY).filter(|k| Self::is_black(*k) == black) {
                let r = Self::key_area(key, keys);
                let held = self.shown.held[key as usize];
                let usable = (low..=high).contains(&key);
                let base = match (black, usable) {
                    (true, true) => Color::from_rgb(0.10, 0.10, 0.115),
                    (true, false) => Color::from_rgb(0.12, 0.12, 0.13),
                    (false, true) => BONE,
                    (false, false) => Color::from_rgb(0.36, 0.36, 0.36),
                };
                let sink = if held > 0.3 { 2.0 } else { 0.0 };
                if black {
                    let bed = Rectangle { x: r.x - 1.0, width: r.width + 2.0, height: r.height + 1.5, ..r };
                    pen.fill(bed, 1.5, INK);
                }
                let r = Rectangle { height: r.height - sink, ..r };
                pen.fill(r, 2.5, blend(base, accent, held * 0.92));
                if black && usable && held < 0.3 {
                    let top = Rectangle {
                        x: r.x + r.width * 0.2,
                        y: r.y,
                        width: r.width * 0.6,
                        height: r.height - 7.0,
                    };
                    pen.fill(top, 1.5, Color::from_rgb(0.17, 0.17, 0.19));
                }
                if key % 12 == 0 {
                    let at = Point::new(r.center_x(), r.y + keys.height - 9.0);
                    let ink = Color::from_rgb(0.36, 0.35, 0.33);
                    pen.text(format!("C{}", key as i32 / 12 - 1), at, 9.0, ink, Align::Centre);
                }
            }
        }
    }

    fn draw_status(&self, pen: &mut Pen) {
        let y = HEIGHT - 16.0;
        let accent = self.accent();
        let player = &self.state.player;
        pen.fill(OPEN, 5.0, with_alpha(accent, 0.18));
        pen.text("Open MIDI file", OPEN.center(), 12.5, BONE, Align::Centre);
        if let Some(song) = player.song() {
            pen.fill(PLAY, 5.0, with_alpha(accent, if player.playing() { 0.45 } else { 0.18 }));
            let c = PLAY.center();
            if player.playing() {
                for x in [-5.0, 1.5] {
                    pen.fill(Rectangle { x: c.x + x, y: c.y - 6.0, width: 3.5, height: 12.0 }, 1.0, BONE);
                }
            } else {
                let arrow = Path::new(|b| {
                    b.move_to(Point::new(c.x + 6.0, c.y));
                    b.line_to(Point::new(c.x - 4.5, c.y - 6.5));
                    b.line_to(Point::new(c.x - 4.5, c.y + 6.5));
                    b.close();
                });
                pen.frame.fill(&arrow, BONE);
            }
            let done = (player.place() / song.length.max(0.001)).clamp(0.0, 1.0) as f32;
            pen.fill(TAPE, 5.0, PLATE);
            if done > 0.012 {
                pen.fill(Rectangle { width: TAPE.width * done, ..TAPE }, 5.0, with_alpha(accent, 0.35));
            }
            let clip = |s: &str, most: usize| -> String {
                if s.chars().count() > most { s.chars().take(most - 1).chain(['…']).collect() } else { s.into() }
            };
            let time = |s: f64| format!("{}:{:02}", s as u64 / 60, s as u64 % 60);
            pen.text(clip(&song.name, 42), Point::new(TAPE.x + 10.0, y - 2.0), 12.0, BONE, Align::Left);
            let clock = format!("{} / {}", time(player.place()), time(song.length));
            pen.text(clock, Point::new(TAPE.x + TAPE.width - 10.0, y - 2.0), 12.0, BONE, Align::Right);
            pen.fill(PACE, 5.0, PLATE);
            pen.text(format!("{:.0} %", player.speed() * 100.0), PACE.center(), 12.0, BONE, Align::Centre);
            pen.fill(PART, 5.0, PLATE);
            let part = match player.part().and_then(|p| song.parts.get(p)) {
                Some(part) => clip(&part.name, 26),
                None => "All parts".into(),
            };
            pen.text(part, PART.center(), 12.0, BONE, Align::Centre);
        } else {
            let hint = "Drag to adjust, Shift for fine, scroll to nudge, double-click to reset";
            let line = player.fault().unwrap_or(hint.into());
            pen.text(line, Point::new(OPEN.x + OPEN.width + 16.0, y - 2.0), 12.0, ASH, Align::Left);
        }
        let held: Vec<String> = (0..128u8)
            .filter(|k| self.state.shared.held[*k as usize].load(Relaxed) > 0)
            .take(if self.state.player.song().is_some() { 7 } else { 10 })
            .map(|k| {
                let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
                format!("{}{}", names[k as usize % 12], k as i32 / 12 - 1)
            })
            .collect();
        let midi = match self.shown.last_cc {
            _ if !held.is_empty() => held.join("  "),
            Some((cc, v)) => format!("Controller {cc}: {v}"),
            None => String::new(),
        };
        pen.text(midi, Point::new(WIDTH - 20.0, y), 12.0, BONE, Align::Right);
    }
}

struct Choose<'a>(&'a Gui);

#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Instrument(usize),
    Install,
    Inside,
    Outside,
}

impl Choose<'_> {
    fn faces(&self) -> &[Face] {
        self.0.state.rack.as_ref().map_or(&[], |r| &r.faces)
    }

    fn panel(&self) -> Rectangle {
        let rows = self.faces().len().div_ceil(TILES) as f32;
        let foot = if self.0.state.rack.as_ref().is_some_and(|r| r.install.is_some()) { 44.0 } else { 0.0 };
        Rectangle {
            x: MARGIN,
            y: SWAP.y + SWAP.height + 6.0,
            width: TILES as f32 * TILE.width + 16.0,
            height: rows * TILE.height + 16.0 + foot,
        }
    }

    fn tile(&self, i: usize) -> Rectangle {
        let panel = self.panel();
        Rectangle {
            x: panel.x + 11.0 + (i % TILES) as f32 * TILE.width,
            y: panel.y + 11.0 + (i / TILES) as f32 * TILE.height,
            width: TILE.width - 6.0,
            height: TILE.height - 6.0,
        }
    }

    fn install(&self) -> Option<Rectangle> {
        self.0.state.rack.as_ref()?.install?;
        let panel = self.panel();
        Some(Rectangle { x: panel.x + 11.0, y: panel.y + panel.height - 42.0, width: 220.0, height: 32.0 })
    }

    fn spot(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Tile {
        let View { k, offset, .. } = self.0.frame(bounds);
        let Some(p) = cursor.position_in(bounds) else { return Tile::Outside };
        let p = Point::new((p.x - offset.x) / k, (p.y - offset.y) / k);
        if let Some(i) = (0..self.faces().len()).find(|i| self.tile(*i).contains(p)) {
            return Tile::Instrument(i);
        }
        match self.install() {
            Some(area) if area.contains(p) => Tile::Install,
            _ if self.panel().contains(p) => Tile::Inside,
            _ => Tile::Outside,
        }
    }
}

impl canvas::Program<Message> for Choose<'_> {
    type State = ();

    fn update(
        &self,
        _state: &mut (),
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        use iced::keyboard::{Event::KeyPressed, Key, key::Named};
        let publish = |m| Some(Action::publish(m).and_capture());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) => match self.spot(bounds, cursor) {
                Tile::Instrument(i) => publish(Message::Instrument(i)),
                Tile::Install => publish(Message::Install),
                Tile::Inside => Some(Action::capture()),
                Tile::Outside => publish(Message::Choose(false)),
            },
            Event::Mouse(mouse::Event::CursorMoved { .. }) => Some(Action::request_redraw()),
            Event::Mouse(mouse::Event::WheelScrolled { .. }) => Some(Action::capture()),
            Event::Keyboard(KeyPressed { key: Key::Named(Named::Escape), .. }) => publish(Message::Choose(false)),
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let gui = self.0;
        let Some(rack) = &gui.state.rack else { return Vec::new() };
        let View { k, offset, .. } = gui.frame(bounds);
        let mut frame = Frame::new(renderer, bounds.size());
        frame.translate(offset);
        frame.scale(k);
        let mut pen = Pen { frame: &mut frame };
        let panel = self.panel();
        let rim = Rectangle {
            x: panel.x - 1.0,
            y: panel.y - 1.0,
            width: panel.width + 2.0,
            height: panel.height + 2.0,
        };
        pen.fill(rim, 9.0, blend(RIDGE, gui.accent(), 0.35));
        pen.fill(panel, 8.0, PLATE);
        let over = self.spot(bounds, cursor);
        for (i, face) in rack.faces.iter().enumerate() {
            let area = self.tile(i);
            let [r, g, b] = face.layout.accent;
            let accent = Color::from_rgb(r, g, b);
            let lit = over == Tile::Instrument(i);
            let current = i == rack.current();
            let ground = if current { blend(PLATE, accent, 0.28) } else if lit { RIDGE } else { INK };
            pen.fill(area, 6.0, ground);
            pen.fill(Rectangle { width: 4.0, ..area }, 2.0, accent);
            let left = area.x + 18.0;
            pen.text(face.layout.title, Point::new(left, area.y + 24.0), 19.0, blend(accent, BONE, 0.25), Align::Left);
            pen.text(face.about, Point::new(left, area.y + 48.0), 11.5, blend(ASH, BONE, 0.3), Align::Left);
        }
        if let Some(area) = self.install() {
            let strength = if over == Tile::Install { 0.55 } else { 0.32 };
            pen.fill(area, 5.0, with_alpha(gui.accent(), strength));
            pen.text("Install plugins for my DAW", area.center(), 13.0, BONE, Align::Centre);
            let at = Point::new(area.x + area.width + 16.0, area.center_y());
            pen.text(rack.status.as_str(), at, 13.0, ASH, Align::Left);
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(&self, _state: &(), bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        match self.spot(bounds, cursor) {
            Tile::Inside | Tile::Outside => mouse::Interaction::Idle,
            _ => mouse::Interaction::Pointer,
        }
    }
}

struct Wiring<'a>(&'a Gui);

#[derive(Clone, Copy, PartialEq)]
enum Wire {
    Device(usize),
    Inside,
    Outside,
}

impl Wiring<'_> {
    fn shown(&self) -> &[Device] {
        let devices = &self.0.devices;
        &devices[..devices.len().min(MIDI_MOST)]
    }

    fn panel(&self) -> Rectangle {
        let rows = self.shown().len().max(1) as f32;
        Rectangle {
            x: MIDI.x,
            y: MIDI.y + MIDI.height + 6.0,
            width: MIDI_ROW.width + 16.0,
            height: MIDI_HEAD + rows * MIDI_ROW.height + 10.0,
        }
    }

    fn row(&self, i: usize) -> Rectangle {
        let panel = self.panel();
        let y = panel.y + MIDI_HEAD + i as f32 * MIDI_ROW.height;
        Rectangle { x: panel.x + 8.0, y: y + 1.0, width: MIDI_ROW.width, height: MIDI_ROW.height - 2.0 }
    }

    fn spot(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Wire {
        let View { k, offset, .. } = self.0.frame(bounds);
        let Some(p) = cursor.position_in(bounds) else { return Wire::Outside };
        let p = Point::new((p.x - offset.x) / k, (p.y - offset.y) / k);
        match (0..self.shown().len()).find(|i| self.row(*i).contains(p)) {
            Some(i) => Wire::Device(i),
            None if self.panel().contains(p) => Wire::Inside,
            None => Wire::Outside,
        }
    }
}

impl canvas::Program<Message> for Wiring<'_> {
    type State = ();

    fn update(
        &self,
        _state: &mut (),
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        use iced::keyboard::{Event::KeyPressed, Key, key::Named};
        let publish = |m| Some(Action::publish(m).and_capture());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) => match self.spot(bounds, cursor) {
                Wire::Device(i) => publish(Message::Input(i)),
                Wire::Inside => Some(Action::capture()),
                Wire::Outside => publish(Message::Inputs(false)),
            },
            Event::Mouse(mouse::Event::CursorMoved { .. }) => Some(Action::request_redraw()),
            Event::Mouse(mouse::Event::WheelScrolled { .. }) => Some(Action::capture()),
            Event::Keyboard(KeyPressed { key: Key::Named(Named::Escape), .. }) => publish(Message::Inputs(false)),
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let gui = self.0;
        let View { k, offset, .. } = gui.frame(bounds);
        let mut frame = Frame::new(renderer, bounds.size());
        frame.translate(offset);
        frame.scale(k);
        let mut pen = Pen { frame: &mut frame };
        let panel = self.panel();
        let accent = gui.accent();
        let rim = Rectangle {
            x: panel.x - 1.0,
            y: panel.y - 1.0,
            width: panel.width + 2.0,
            height: panel.height + 2.0,
        };
        pen.fill(rim, 9.0, blend(RIDGE, accent, 0.35));
        pen.fill(panel, 8.0, PLATE);
        let left = panel.x + 20.0;
        pen.text("Play from", Point::new(left, panel.y + 19.0), 12.0, accent, Align::Left);
        let over = self.spot(bounds, cursor);
        for (i, device) in self.shown().iter().enumerate() {
            let row = self.row(i);
            let hover = over == Wire::Device(i);
            if hover {
                pen.fill(row, 5.0, RIDGE);
            }
            let ink = if device.linked || hover { BONE } else { ASH };
            let name: String = device.label.chars().take(42).collect();
            pen.text(name, Point::new(left, row.center_y()), 14.0, ink, Align::Left);
            let switch = Rectangle { x: row.x + row.width - 50.0, y: row.center_y() - 10.0, width: 38.0, height: 20.0 };
            pen.fill(switch, 10.0, if device.linked { accent } else { blend(RIDGE, ASH, 0.25) });
            let x = if device.linked { switch.x + 28.0 } else { switch.x + 10.0 };
            pen.frame.fill(&Path::circle(Point::new(x, switch.center_y()), 7.0), if device.linked { INK } else { ASH });
        }
        if gui.devices.is_empty() {
            let at = Point::new(left, self.row(0).center_y());
            pen.text("No MIDI devices yet. Plug one in and it appears here.", at, 13.0, ASH, Align::Left);
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(&self, _state: &(), bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        match self.spot(bounds, cursor) {
            Wire::Device(_) => mouse::Interaction::Pointer,
            _ => mouse::Interaction::Idle,
        }
    }
}

struct Menu<'a>(&'a Gui);

#[derive(Clone, Copy, PartialEq)]
enum Spot {
    Factory(usize),
    Own(usize),
    Cross(usize),
    Save,
    Inside,
    Outside,
}

impl Menu<'_> {
    fn grid(&self) -> (usize, usize) {
        let count = self.0.state.names.len();
        let columns = count.div_ceil(MENU_ROWS).max(2);
        (columns, count.div_ceil(columns))
    }

    fn own_rows(&self) -> (usize, usize) {
        let (columns, rows) = self.grid();
        let rows = rows as f32 * MENU_ROW.height;
        let room = HEIGHT - 12.0 - (SLOT.y + SLOT.height + 6.0) - rows - MENU_HEAD - MENU_FOOT - 16.0;
        let needed = self.0.own.len().div_ceil(columns);
        (needed.min((room / MENU_ROW.height) as usize), needed)
    }

    fn first_row(&self) -> usize {
        let (shown, needed) = self.own_rows();
        self.0.scroll.min(needed - shown)
    }

    fn panel(&self) -> Rectangle {
        let (columns, rows) = self.grid();
        let width = columns as f32 * MENU_ROW.width + 16.0;
        let x = (SLOT.center_x() - width * 0.5).clamp(MARGIN, WIDTH - MARGIN - width);
        let own = self.own_rows().0;
        let head = if own > 0 { MENU_HEAD } else { 0.0 };
        let height = (rows + own) as f32 * MENU_ROW.height + head + MENU_FOOT + 16.0;
        Rectangle { x, y: SLOT.y + SLOT.height + 6.0, width, height }
    }

    fn cell(&self, column: usize, y: f32) -> Rectangle {
        let x = self.panel().x + 8.0 + column as f32 * MENU_ROW.width;
        Rectangle { x: x + 2.0, y: y + 1.0, width: MENU_ROW.width - 4.0, height: MENU_ROW.height - 2.0 }
    }

    fn factory(&self, i: usize) -> Rectangle {
        let rows = self.grid().1;
        self.cell(i / rows, self.panel().y + 8.0 + (i % rows) as f32 * MENU_ROW.height)
    }

    fn own_top(&self) -> f32 {
        self.panel().y + 8.0 + self.grid().1 as f32 * MENU_ROW.height
    }

    fn own(&self, i: usize) -> Option<Rectangle> {
        let columns = self.grid().0;
        let row = (i / columns).checked_sub(self.first_row())?;
        let y = self.own_top() + MENU_HEAD + row as f32 * MENU_ROW.height;
        (row < self.own_rows().0).then(|| self.cell(i % columns, y))
    }

    fn cross(row: Rectangle) -> Rectangle {
        Rectangle { x: row.x + row.width - 26.0, width: 24.0, ..row }
    }

    fn foot(&self) -> (Rectangle, Rectangle) {
        let panel = self.panel();
        let y = panel.y + panel.height - MENU_FOOT + 6.0;
        let save = Rectangle { x: panel.x + panel.width - 118.0, y, width: 108.0, height: 32.0 };
        let field = Rectangle { x: panel.x + 10.0, y, width: panel.width - 138.0, height: 32.0 };
        (field, save)
    }

    fn spot(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Spot {
        let View { k, offset, .. } = self.0.frame(bounds);
        let Some(p) = cursor.position_in(bounds) else { return Spot::Outside };
        let p = Point::new((p.x - offset.x) / k, (p.y - offset.y) / k);
        if let Some(i) = (0..self.0.state.names.len()).find(|i| self.factory(*i).contains(p)) {
            return Spot::Factory(i);
        }
        let hit = (0..self.0.own.len()).find_map(|i| self.own(i).filter(|r| r.contains(p)).map(|r| (i, r)));
        match hit {
            Some((i, row)) if Self::cross(row).contains(p) => Spot::Cross(i),
            Some((i, _)) => Spot::Own(i),
            None if self.foot().1.contains(p) => Spot::Save,
            None if self.panel().contains(p) => Spot::Inside,
            None => Spot::Outside,
        }
    }

    fn draw_row(&self, pen: &mut Pen, row: Rectangle, name: &str, current: bool, over: bool) {
        if current {
            pen.fill(row, 5.0, with_alpha(self.0.accent(), 0.24));
        } else if over {
            pen.fill(row, 5.0, RIDGE);
        }
        let ink = if current || over { BONE } else { blend(ASH, BONE, 0.45) };
        pen.text(name, Point::new(row.x + 12.0, row.center_y()), 14.0, ink, Align::Left);
    }
}

impl canvas::Program<Message> for Menu<'_> {
    type State = ();

    fn update(
        &self,
        _state: &mut (),
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        use iced::keyboard::{Event::KeyPressed, Key, key::Named};
        let publish = |m| Some(Action::publish(m).and_capture());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) => match self.spot(bounds, cursor) {
                Spot::Factory(i) => publish(Message::Preset(i)),
                Spot::Own(i) => publish(Message::Own(i)),
                Spot::Cross(i) => publish(Message::Drop(i)),
                Spot::Save => publish(Message::Save),
                Spot::Inside => Some(Action::capture()),
                Spot::Outside => publish(Message::Menu(false)),
            },
            Event::Mouse(mouse::Event::CursorMoved { .. }) => Some(Action::request_redraw()),
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let (shown, needed) = self.own_rows();
                let up = match delta {
                    mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. } => *y > 0.0,
                };
                if up && self.0.scroll > 0 {
                    publish(Message::Scroll(-1))
                } else if !up && self.first_row() + shown < needed {
                    publish(Message::Scroll(1))
                } else {
                    Some(Action::capture())
                }
            }
            Event::Keyboard(KeyPressed { key, text, modifiers, .. }) => match key {
                Key::Named(Named::Escape) => publish(Message::Menu(false)),
                Key::Named(Named::Enter) => publish(Message::Save),
                Key::Named(Named::Backspace) => publish(Message::Rub),
                _ if modifiers.control() || modifiers.alt() || modifiers.logo() => None,
                _ => {
                    let c = text.as_ref()?.chars().next()?;
                    if shelf::allowed(c) { publish(Message::Type(c)) } else { Some(Action::capture()) }
                }
            },
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let gui = self.0;
        let View { k, offset, .. } = gui.frame(bounds);
        let mut frame = Frame::new(renderer, bounds.size());
        frame.translate(offset);
        frame.scale(k);
        let mut pen = Pen { frame: &mut frame };
        let panel = self.panel();
        let accent = gui.accent();
        let rim = Rectangle {
            x: panel.x - 1.0,
            y: panel.y - 1.0,
            width: panel.width + 2.0,
            height: panel.height + 2.0,
        };
        pen.fill(rim, 9.0, blend(RIDGE, accent, 0.35));
        pen.fill(panel, 8.0, PLATE);
        let over = self.spot(bounds, cursor);
        let current = gui.position();
        for (i, name) in gui.state.names.iter().enumerate() {
            self.draw_row(&mut pen, self.factory(i), name, i == current, over == Spot::Factory(i));
        }
        let (shown, needed) = self.own_rows();
        if shown > 0 {
            let y = self.own_top() + MENU_HEAD * 0.5 + 2.0;
            pen.text("Your presets", Point::new(panel.x + 22.0, y), 12.0, accent, Align::Left);
            if needed > shown {
                let x = panel.x + panel.width - 22.0;
                pen.text("Scroll for more", Point::new(x, y), 12.0, ASH, Align::Right);
            }
        }
        for (i, own) in gui.own.iter().enumerate() {
            let Some(row) = self.own(i) else { continue };
            let hover = matches!(over, Spot::Own(o) | Spot::Cross(o) if o == i);
            let doomed = gui.doomed == Some(i);
            let chosen = gui.state.names.len() + i == current;
            self.draw_row(&mut pen, row, if doomed { "Delete this preset?" } else { &own.name }, chosen, hover);
            if hover || doomed {
                let c = Self::cross(row).center();
                let red = Color::from_rgb(0.92, 0.34, 0.25);
                let ink = if doomed || over == Spot::Cross(i) { red } else { ASH };
                pen.line(Point::new(c.x - 4.5, c.y - 4.5), Point::new(c.x + 4.5, c.y + 4.5), ink, 2.0);
                pen.line(Point::new(c.x - 4.5, c.y + 4.5), Point::new(c.x + 4.5, c.y - 4.5), ink, 2.0);
            }
        }
        let (field, save) = self.foot();
        pen.fill(field, 5.0, INK);
        let left = field.x + 12.0;
        if gui.draft.is_empty() {
            pen.text("Type a name", Point::new(left, field.center_y()), 14.0, ASH, Align::Left);
        } else {
            let ink = if gui.fresh { blend(ASH, BONE, 0.45) } else { BONE };
            pen.text(gui.draft.as_str(), Point::new(left, field.center_y()), 14.0, ink, Align::Left);
        }
        let known = gui.own.iter().any(|o| o.name == gui.draft.trim());
        let strength = if over == Spot::Save { 0.55 } else { 0.32 };
        pen.fill(save, 5.0, with_alpha(accent, strength));
        pen.text(if known { "Replace" } else { "Save preset" }, save.center(), 13.0, BONE, Align::Centre);
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(&self, _state: &(), bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        match self.spot(bounds, cursor) {
            Spot::Inside | Spot::Outside => mouse::Interaction::Idle,
            _ => mouse::Interaction::Pointer,
        }
    }
}

impl canvas::Program<Message> for Gui {
    type State = Interaction;

    fn update(
        &self,
        state: &mut Interaction,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let View { k, offset, keys } = self.frame(bounds);
        let place = |p: Point| {
            Point::new((p.x - bounds.x - offset.x) / k, (p.y - bounds.y - offset.y) / k)
        };
        let at = cursor.position().map(place);
        let publish = |m| Some(Action::publish(m).and_capture());
        match event {
            Event::Keyboard(iced::keyboard::Event::ModifiersChanged(m)) => {
                state.fine = m.shift();
                None
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let p = at?;
                if let Some(hit) = self.key_at(p, keys) {
                    state.playing = true;
                    self.play(Some(hit), state);
                    return Some(Action::capture());
                }
                if self.state.on_stage {
                    let actions = [
                        Message::Stage(false),
                        Message::Tint,
                        Message::Backdrop,
                        Message::Overlay,
                        Message::Speed,
                        Message::Keys,
                        Message::Load,
                    ];
                    let hit = (0..actions.len()).find(|i| Self::stage_tab(*i).contains(p))?;
                    return publish(actions[hit]);
                }
                if STAGE.contains(p) {
                    return publish(Message::Stage(true));
                }
                if OPEN.contains(p) {
                    return publish(Message::Open);
                }
                if self.state.player.song().is_some() {
                    if TAPE.contains(p) {
                        state.seeking = true;
                        return publish(Message::Seek(((p.x - TAPE.x) / TAPE.width).clamp(0.0, 1.0)));
                    }
                    let actions = [(PLAY, Message::Play), (PACE, Message::Pace(true)), (PART, Message::Part(false))];
                    if let Some((_, message)) = actions.into_iter().find(|(area, _)| area.contains(p)) {
                        return publish(message);
                    }
                }
                if self.state.rack.is_some() && SWAP.contains(p) {
                    return publish(Message::Choose(true));
                }
                if inputs::available() && MIDI.contains(p) {
                    return publish(Message::Inputs(true));
                }
                if NAME.contains(p) {
                    return publish(Message::Menu(true));
                }
                let factory = self.state.names.len();
                let count = factory + self.own.len();
                let preset = self.position();
                for (side, step) in [(0, count - 1), (1, 1)] {
                    if self.preset_arrow(side).contains(p) {
                        let next = (preset + step) % count;
                        return publish(match next.checked_sub(factory) {
                            Some(own) => Message::Own(own),
                            None => Message::Preset(next),
                        });
                    }
                }
                if self.state.layout.pages.len() > 1 {
                    for i in 0..self.state.layout.pages.len() {
                        if self.page_tab(i).contains(p) {
                            return publish(Message::Page(i));
                        }
                    }
                }
                for i in 0..self.state.layout.manuals.len() {
                    if self.manual_tab(i).contains(p) {
                        return publish(Message::Manual(i as u8));
                    }
                }
                let cell = self.cells.iter().find(|c| c.area.contains(p))?;
                let param = cell.param;
                let again = state
                    .click
                    .replace((param, Instant::now()))
                    .is_some_and(|(q, t)| q == param && t.elapsed() < Duration::from_millis(350));
                match cell.control {
                    Control::Knob(..) if again => {
                        let ptr = self.state.map[param].1;
                        publish(Message::Once(param, unsafe { ptr.default_normalized_value() }))
                    }
                    Control::Knob(..) => {
                        state.drag = Some(Drag { param, from: p.y, value: self.value(param) });
                        publish(Message::Begin(param))
                    }
                    Control::Choice(..) => publish(Message::Once(param, self.tick(param, true))),
                    Control::Switch(..) | Control::Stop { .. } => {
                        let on = self.value(param) >= 0.5;
                        publish(Message::Once(param, if on { 0.0 } else { 1.0 }))
                    }
                }
            }
            Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Space),
                ..
            }) if self.state.player.song().is_some() => publish(Message::Play),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.seeking = false;
                if state.playing {
                    state.playing = false;
                    self.play(None, state);
                }
                let drag = state.drag.take()?;
                publish(Message::End(drag.param))
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let p = at?;
                state.moved = Some(Instant::now());
                if state.seeking {
                    return publish(Message::Seek(((p.x - TAPE.x) / TAPE.width).clamp(0.0, 1.0)));
                }
                if state.playing {
                    self.play(self.key_at(p, keys), state);
                }
                if let Some(drag) = &mut state.drag {
                    let speed = if state.fine { 0.0008 } else { 0.006 };
                    drag.value = (drag.value + (drag.from - p.y) * speed).clamp(0.0, 1.0);
                    drag.from = p.y;
                    return publish(Message::Set(drag.param, drag.value));
                }
                Some(Action::request_redraw())
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if !self.state.on_stage => {
                let p = at?;
                if self.state.player.song().is_some() && (PACE.contains(p) || PART.contains(p)) {
                    let up = match delta {
                        mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. } => *y > 0.0,
                    };
                    return publish(if PACE.contains(p) { Message::Pace(up) } else { Message::Part(up) });
                }
                let cell = self.cells.iter().find(|c| c.area.contains(p))?;
                let up = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => *y,
                    mouse::ScrollDelta::Pixels { y, .. } => *y / 40.0,
                };
                if let Control::Choice(..) = cell.control {
                    return publish(Message::Once(cell.param, self.tick(cell.param, up < 0.0)));
                }
                let param = match cell.control {
                    Control::Knob(..) => cell.param,
                    _ => cell.level?,
                };
                let step = if state.fine { 0.004 } else { 0.03 };
                publish(Message::Once(param, (self.value(param) + up * step).clamp(0.0, 1.0)))
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Interaction,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let View { k, offset, keys } = self.frame(bounds);
        let mut frame = Frame::new(renderer, bounds.size());
        let on_stage = self.state.on_stage;
        if !on_stage {
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), INK);
        }
        frame.translate(offset);
        frame.scale(k);
        let at = cursor.position_in(bounds).map(|p| {
            Point::new((p.x - offset.x) / k, (p.y - offset.y) / k)
        });
        let mut pen = Pen { frame: &mut frame };
        if on_stage {
            if self.state.stage.options.keys {
                self.draw_keys(&mut pen, keys);
            }
            if state.moved.is_some_and(|t| t.elapsed() < Duration::from_millis(2500)) {
                let o = self.state.stage.options;
                let speed = format!("Speed: {:.0} %", o.speed / 1.7);
                let keys = if o.keys { "Keyboard: shown" } else { "Keyboard: hidden" };
                let names = [
                    "Back to controls",
                    o.tint.name(),
                    o.backdrop.name(),
                    o.overlay.name(),
                    &speed,
                    keys,
                    "Load image...",
                ];
                for (i, name) in names.into_iter().enumerate() {
                    let r = Self::stage_tab(i);
                    let hover = at.is_some_and(|p| r.contains(p));
                    pen.fill(r, 6.0, with_alpha(if hover { RIDGE } else { PLATE }, 0.92));
                    pen.text(name, r.center(), 12.5, BONE, Align::Centre);
                }
            }
            return vec![frame.into_geometry()];
        }
        self.draw_header(&mut pen);
        self.draw_scene(&mut pen);
        let layout = &self.state.layout;
        if layout.pages.len() > 1 {
            for (i, page) in layout.pages.iter().enumerate() {
                self.draw_tab(&mut pen, self.page_tab(i), page.title, i == self.state.page);
            }
        }
        if !layout.manuals.is_empty() {
            let manual = self.state.shared.manual.load(Relaxed) as usize;
            for (i, name) in layout.manuals.iter().enumerate() {
                self.draw_tab(&mut pen, self.manual_tab(i), name, i == manual);
            }
        }
        for plate in &self.plates {
            pen.fill(plate.area, 8.0, PLATE);
            let p = Point::new(plate.area.x + 14.0, plate.area.y + 16.0);
            pen.text(plate.title, p, 13.0, BONE, Align::Left);
        }
        for cell in &self.cells {
            let hover = at.is_some_and(|p| cell.area.contains(p)) && state.drag.is_none();
            self.draw_cell(&mut pen, cell, state, hover);
        }
        self.draw_keys(&mut pen, keys);
        self.draw_status(&mut pen);
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &Interaction,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.drag.is_some() {
            return mouse::Interaction::ResizingVertically;
        }
        let View { k, offset, keys } = self.frame(bounds);
        let over = cursor.position_in(bounds).is_some_and(|p| {
            let p = Point::new((p.x - offset.x) / k, (p.y - offset.y) / k);
            keys.contains(p)
                || (!self.state.on_stage
                    && (STAGE.contains(p) || (self.state.rack.is_some() && SWAP.contains(p)) || SLOT.contains(p) || OPEN.contains(p) || (self.state.player.song().is_some() && [PLAY, TAPE, PACE, PART].iter().any(|r| r.contains(p))) || (inputs::available() && MIDI.contains(p)) || self.cells.iter().any(|c| c.area.contains(p))))
        });
        if over { mouse::Interaction::Pointer } else { mouse::Interaction::default() }
    }
}
