use crate::song::{Act, DRUM_CHANNEL, Song};
use nice_plug::midi::{Channel, Key, NoteEvent, VoiceID};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

pub const ALL: u32 = u32::MAX;
const MOST: usize = 512;
const NONE: u64 = u64::MAX;
static FIRST: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn is_song(name: &str) -> bool {
    let name = name.to_lowercase();
    name.ends_with(".mid") || name.ends_with(".midi")
}

pub fn split_song(args: Vec<String>) -> Vec<String> {
    let (songs, rest): (Vec<_>, Vec<_>) = args.into_iter().enumerate().partition(|(i, a)| *i > 0 && is_song(a));
    if let (Some((_, song)), Ok(mut first)) = (songs.into_iter().next(), FIRST.lock()) {
        *first = Some(PathBuf::from(song));
    }
    rest.into_iter().map(|(_, a)| a).collect()
}

#[derive(Default)]
struct Desk {
    song: Option<Arc<Song>>,
    spent: Option<Arc<Song>>,
    fresh: bool,
    busy: bool,
    fault: Option<String>,
}

pub struct Remote {
    desk: Mutex<Desk>,
    playing: AtomicBool,
    place: AtomicU64,
    seek: AtomicU64,
    speed: AtomicU32,
    part: AtomicU32,
    drums: AtomicBool,
}

impl Default for Remote {
    fn default() -> Self {
        Self {
            desk: Mutex::default(),
            playing: AtomicBool::new(false),
            place: AtomicU64::new(0),
            seek: AtomicU64::new(NONE),
            speed: AtomicU32::new(1.0f32.to_bits()),
            part: AtomicU32::new(ALL),
            drums: AtomicBool::new(false),
        }
    }
}

impl Remote {
    pub fn ask(self: &Arc<Self>) {
        self.work(|| {
            rfd::FileDialog::new()
                .set_title("Open a MIDI file")
                .add_filter("MIDI files", &["mid", "midi", "MID", "MIDI", "kar"])
                .pick_file()
        });
    }

    pub fn begin(self: &Arc<Self>) {
        let song = FIRST.lock().ok().and_then(|mut first| first.take());
        if let Some(song) = song {
            self.work(|| Some(song));
        }
    }

    fn work(self: &Arc<Self>, path: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        if let Ok(mut desk) = self.desk.lock() {
            if desk.busy {
                return;
            }
            desk.busy = true;
        }
        let remote = self.clone();
        std::thread::spawn(move || {
            let song = path().map(|p| Song::open(&p));
            match song {
                Some(Ok(song)) => remote.load(song),
                Some(Err(fault)) => {
                    if let Ok(mut desk) = remote.desk.lock() {
                        desk.fault = Some(fault);
                    }
                }
                None => {}
            }
            if let Ok(mut desk) = remote.desk.lock() {
                desk.busy = false;
            }
        });
    }

    pub fn load(&self, song: Song) {
        self.playing.store(false, Relaxed);
        self.part.store(ALL, Relaxed);
        self.place.store(0.0f64.to_bits(), Relaxed);
        if let Ok(mut desk) = self.desk.lock() {
            desk.spent = None;
            desk.song = Some(Arc::new(song));
            desk.fresh = true;
            desk.fault = None;
        }
        self.seek.store(0.0f64.to_bits(), Relaxed);
        self.playing.store(true, Relaxed);
    }

    pub fn song(&self) -> Option<Arc<Song>> {
        self.desk.lock().ok()?.song.clone()
    }

    pub fn fault(&self) -> Option<String> {
        self.desk.lock().ok()?.fault.clone()
    }

    pub fn playing(&self) -> bool {
        self.playing.load(Relaxed)
    }

    pub fn toggle(&self) {
        let Some(song) = self.song() else { return };
        let play = !self.playing();
        if play && self.place() >= song.length {
            self.jump(0.0);
        }
        self.playing.store(play, Relaxed);
    }

    pub fn place(&self) -> f64 {
        f64::from_bits(self.place.load(Relaxed))
    }

    pub fn jump(&self, seconds: f64) {
        self.place.store(seconds.to_bits(), Relaxed);
        self.seek.store(seconds.to_bits(), Relaxed);
    }

    pub fn speed(&self) -> f32 {
        f32::from_bits(self.speed.load(Relaxed))
    }

    pub fn set_speed(&self, speed: f32) {
        self.speed.store(speed.clamp(0.25, 2.0).to_bits(), Relaxed);
    }

    pub fn part(&self) -> Option<usize> {
        usize::try_from(self.part.load(Relaxed)).ok().filter(|p| *p != ALL as usize)
    }

    pub fn next_part(&self, back: bool) {
        let Some(song) = self.song() else { return };
        let count = song.parts.len() + 1;
        let now = self.part().map_or(0, |p| p + 1);
        let next = if back { (now + count - 1) % count } else { (now + 1) % count };
        self.part.store(if next == 0 { ALL } else { next as u32 - 1 }, Relaxed);
    }

    pub fn for_drums(&self, drums: bool) {
        self.drums.store(drums, Relaxed);
    }
}

pub struct Deck {
    remote: Arc<Remote>,
    song: Option<Arc<Song>>,
    at: f64,
    next: usize,
    down: [u8; 128],
    part: u32,
    drums: bool,
    pedalled: bool,
    bent: bool,
    waved: bool,
    pressed: bool,
    running: bool,
    queue: Vec<NoteEvent<()>>,
    taken: usize,
}

fn note(timing: u32, key: u8, velocity: Option<f32>) -> NoteEvent<()> {
    let (voice_id, channel, key) = (VoiceID::Wildcard, Channel::Number(0), Key::Number(key));
    match velocity {
        Some(velocity) => NoteEvent::NoteOn { timing, voice_id, channel, key, velocity },
        None => NoteEvent::NoteOff { timing, voice_id, channel, key, velocity: 0.0 },
    }
}

impl Deck {
    pub fn new(remote: Arc<Remote>) -> Self {
        Self {
            remote,
            song: None,
            at: 0.0,
            next: 0,
            down: [0; 128],
            part: ALL,
            drums: false,
            pedalled: false,
            bent: false,
            waved: false,
            pressed: false,
            running: false,
            queue: Vec::with_capacity(MOST + 256),
            taken: 0,
        }
    }

    pub fn remote(&self) -> &Arc<Remote> {
        &self.remote
    }

    fn quiet(&mut self) {
        for key in 0..128u8 {
            if std::mem::take(&mut self.down[key as usize]) > 0 {
                self.queue.push(note(0, key, None));
            }
        }
        if std::mem::take(&mut self.pedalled) {
            for cc in [64, 66, 67] {
                self.queue.push(NoteEvent::MidiCC { timing: 0, channel: 0, cc, value: 0.0 });
            }
        }
        if std::mem::take(&mut self.waved) {
            self.queue.push(NoteEvent::MidiCC { timing: 0, channel: 0, cc: 1, value: 0.0 });
        }
        if std::mem::take(&mut self.pressed) {
            self.queue.push(NoteEvent::MidiChannelPressure { timing: 0, channel: 0, pressure: 0.0 });
        }
        if std::mem::take(&mut self.bent) {
            self.queue.push(NoteEvent::MidiPitchBend { timing: 0, channel: 0, value: 0.5 });
        }
    }

    fn wanted(song: &Song, part: u32, drums: bool, of: u16) -> bool {
        if part != ALL {
            return of as u32 == part;
        }
        let beats = |p: &crate::song::Part| p.channel == DRUM_CHANNEL;
        let mixed = song.parts.iter().any(beats) && !song.parts.iter().all(beats);
        !mixed || beats(&song.parts[of as usize]) == drums
    }

    pub fn advance(&mut self, samples: usize, sample_rate: f32) {
        self.queue.clear();
        self.taken = 0;
        let remote = self.remote.clone();
        if let Ok(mut desk) = remote.desk.try_lock()
            && std::mem::take(&mut desk.fresh)
        {
            desk.spent = std::mem::replace(&mut self.song, desk.song.clone());
            drop(desk);
            self.next = 0;
            self.at = 0.0;
            self.quiet();
        }
        let Some(song) = self.song.clone() else { return };
        let sought = self.remote.seek.swap(NONE, Relaxed);
        if sought != NONE {
            self.quiet();
            self.at = f64::from_bits(sought).clamp(0.0, song.length);
            self.next = song.moments.partition_point(|m| m.at < self.at);
            let last = |wanted: u8| {
                let moments = song.moments[..self.next].iter().rev();
                let mut own = moments.filter(|m| Self::wanted(&song, self.part, self.drums, m.part));
                own.find_map(|m| match m.act {
                    Act::Control(cc, v) if cc == wanted => Some(v),
                    _ => None,
                })
            };
            let (wheel, pedal) = (last(1), last(64));
            if let Some(value) = wheel.filter(|v| *v > 0.0) {
                self.waved = true;
                self.queue.push(NoteEvent::MidiCC { timing: 0, channel: 0, cc: 1, value });
            }
            if let Some(value) = pedal.filter(|v| *v > 0.0) {
                self.pedalled = true;
                self.queue.push(NoteEvent::MidiCC { timing: 0, channel: 0, cc: 64, value });
            }
        }
        let (part, drums) = (self.remote.part.load(Relaxed), self.remote.drums.load(Relaxed));
        if (part, drums) != (self.part, self.drums) {
            self.quiet();
            (self.part, self.drums) = (part, drums);
        }
        let playing = self.remote.playing();
        if self.running && !playing {
            self.quiet();
        }
        self.running = playing;
        if !playing {
            return;
        }
        let single = part != ALL || song.parts.len() == 1;
        let step = self.remote.speed() as f64 / sample_rate as f64;
        let end = self.at + samples as f64 * step;
        while let Some(m) = song.moments.get(self.next).filter(|m| m.at < end) {
            if self.queue.len() >= MOST {
                break;
            }
            self.next += 1;
            if !Self::wanted(&song, part, drums, m.part) {
                continue;
            }
            let timing = (((m.at - self.at) / step).round() as u32).min(samples.saturating_sub(1) as u32);
            match m.act {
                Act::On(key, velocity) => {
                    let down = &mut self.down[key as usize];
                    if *down > 0 {
                        self.queue.push(note(timing, key, None));
                    }
                    *down = down.saturating_add(1);
                    self.queue.push(note(timing, key, Some(velocity)));
                }
                Act::Off(key) => {
                    let down = &mut self.down[key as usize];
                    if *down == 1 {
                        self.queue.push(note(timing, key, None));
                    }
                    *down = down.saturating_sub(1);
                }
                Act::Control(cc, value) => {
                    self.pedalled |= cc >= 64;
                    if cc == 1 {
                        self.waved = value > 0.0;
                    }
                    self.queue.push(NoteEvent::MidiCC { timing, channel: 0, cc, value });
                }
                Act::Press(pressure) if single => {
                    self.pressed = pressure > 0.0;
                    self.queue.push(NoteEvent::MidiChannelPressure { timing, channel: 0, pressure });
                }
                Act::Bend(value) if single => {
                    self.bent = value != 0.5;
                    self.queue.push(NoteEvent::MidiPitchBend { timing, channel: 0, value });
                }
                Act::Bend(_) | Act::Press(_) => {}
            }
        }
        self.at = end;
        if self.next >= song.moments.len() {
            self.remote.playing.store(false, Relaxed);
            self.running = false;
            self.at = song.length;
            self.quiet_at(samples);
        }
        if self.remote.seek.load(Relaxed) == NONE {
            self.remote.place.store(self.at.to_bits(), Relaxed);
        }
    }

    fn quiet_at(&mut self, samples: usize) {
        let from = self.queue.len();
        self.quiet();
        let last = samples.saturating_sub(1) as u32;
        for event in &mut self.queue[from..] {
            match event {
                NoteEvent::NoteOff { timing, .. }
                | NoteEvent::MidiCC { timing, .. }
                | NoteEvent::MidiChannelPressure { timing, .. }
                | NoteEvent::MidiPitchBend { timing, .. } => *timing = last,
                _ => {}
            }
        }
    }

    pub fn merge(&mut self, held: &mut Option<NoteEvent<()>>, live: &mut dyn FnMut() -> Option<NoteEvent<()>>) -> Option<NoteEvent<()>> {
        if held.is_none() {
            *held = live();
        }
        let own = self.queue.get(self.taken).copied();
        match (own, *held) {
            (Some(a), Some(b)) if b.timing() < a.timing() => held.take(),
            (Some(a), _) => {
                self.taken += 1;
                Some(a)
            }
            (None, _) => held.take(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::tests::file;

    const RATE: f32 = 48_000.0;

    #[test]
    fn takes_a_song_from_the_command_line() {
        let args = ["zestkeys", "--backend", "jack", "My Song.MID"].map(String::from).to_vec();
        assert_eq!(split_song(args), ["zestkeys", "--backend", "jack"]);
        assert_eq!(FIRST.lock().unwrap().take(), Some(PathBuf::from("My Song.MID")));
    }

    fn deck(notes: &[&[u8]]) -> (Arc<Remote>, Deck) {
        let remote = Arc::new(Remote::default());
        remote.load(Song::parse(&file(1, 96, notes)).unwrap());
        (remote.clone(), Deck::new(remote))
    }

    fn run(deck: &mut Deck, blocks: usize) -> Vec<(u64, u8, bool)> {
        let mut out = Vec::new();
        for b in 0..blocks {
            deck.advance(256, RATE);
            for e in &deck.queue {
                let at = b as u64 * 256 + e.timing() as u64;
                match e {
                    NoteEvent::NoteOn { key, .. } => out.push((at, key.number().unwrap(), true)),
                    NoteEvent::NoteOff { key, .. } => out.push((at, key.number().unwrap(), false)),
                    _ => {}
                }
            }
        }
        out
    }

    const TUNE: &[u8] = &[0, 0x90, 60, 100, 96, 60, 0, 0, 62, 100, 96, 62, 0];
    const BEAT: &[u8] = &[0, 0x99, 36, 100, 48, 36, 0];

    #[test]
    fn plays_on_the_sample_and_stops() {
        let (remote, mut deck) = deck(&[TUNE]);
        let heard = run(&mut deck, 400);
        assert_eq!(heard, [(0, 60, true), (24_000, 60, false), (24_000, 62, true), (48_000, 62, false)]);
        assert!(!remote.playing());
        remote.toggle();
        assert_eq!(run(&mut deck, 400).len(), 4);
    }

    #[test]
    fn speed_changes_the_time_only() {
        let (remote, mut deck) = deck(&[TUNE]);
        remote.set_speed(2.0);
        let heard = run(&mut deck, 400);
        assert_eq!(heard.iter().map(|h| h.0).collect::<Vec<_>>(), [0, 12_000, 12_000, 24_000]);
    }

    #[test]
    fn pause_and_seek_release_every_note() {
        let (remote, mut deck) = deck(&[TUNE]);
        assert_eq!(run(&mut deck, 10), [(0, 60, true)]);
        remote.toggle();
        assert_eq!(run(&mut deck, 10), [(0, 60, false)]);
        remote.toggle();
        remote.jump(0.6);
        assert_eq!(run(&mut deck, 400).iter().filter(|h| h.2).count(), 0);
        remote.jump(0.0);
        remote.toggle();
        assert_eq!(run(&mut deck, 10), [(0, 60, true)]);
        remote.jump(0.45);
        let heard = run(&mut deck, 400);
        assert_eq!((heard[0].1, heard[0].2), (60, false));
        assert_eq!(heard.iter().filter(|h| h.2).count(), 1);
    }

    #[test]
    fn wheel_and_pressure_play_and_let_go() {
        let expressive: &[u8] = &[0, 0x90, 60, 100, 0, 0xB0, 1, 127, 24, 0xD0, 127, 0x81, 0x40, 0x80, 60, 0];
        let (remote, mut deck) = deck(&[expressive]);
        let hear = |deck: &mut Deck, blocks: usize| {
            let (mut wheel, mut press) = (Vec::new(), Vec::new());
            for _ in 0..blocks {
                deck.advance(256, RATE);
                for e in &deck.queue {
                    match e {
                        NoteEvent::MidiCC { cc: 1, value, .. } => wheel.push(*value),
                        NoteEvent::MidiChannelPressure { pressure, .. } => press.push(*pressure),
                        _ => {}
                    }
                }
            }
            (wheel, press)
        };
        assert_eq!(hear(&mut deck, 100), (vec![1.0], vec![1.0]));
        remote.toggle();
        assert_eq!(hear(&mut deck, 2), (vec![0.0], vec![0.0]));
        remote.jump(0.5);
        remote.toggle();
        assert_eq!(hear(&mut deck, 2).0, [1.0]);
        assert_eq!(hear(&mut deck, 400).0, [0.0]);
    }

    #[test]
    fn drums_and_tunes_stay_apart() {
        let (remote, mut melody) = deck(&[TUNE, BEAT]);
        assert!(run(&mut melody, 400).iter().all(|h| h.1 != 36));
        let (drums, mut kit) = deck(&[TUNE, BEAT]);
        drums.for_drums(true);
        let heard = run(&mut kit, 400);
        assert!(!heard.is_empty() && heard.iter().all(|h| h.1 == 36));
        remote.next_part(true);
        remote.toggle();
        assert!(run(&mut melody, 400).iter().all(|h| h.1 == 36));
    }

    #[test]
    fn shared_keys_end_with_the_last_part() {
        let long: &[u8] = &[0, 0x91, 60, 100, 0x81, 0x40, 60, 0];
        let (_, mut deck) = deck(&[TUNE, long]);
        let heard: Vec<_> = run(&mut deck, 400).into_iter().filter(|h| h.1 == 60).collect();
        assert_eq!(heard.iter().filter(|h| h.2).count(), 2);
        assert_eq!(heard.last().unwrap(), &(48_000, 60, false));
    }

    #[test]
    fn live_playing_mixes_in_time_order() {
        let (_, mut deck) = deck(&[TUNE]);
        deck.advance(256, RATE);
        let mut live = vec![note(200, 70, Some(1.0)), note(0, 69, Some(1.0))];
        let mut held = None;
        let mut times = Vec::new();
        while let Some(e) = deck.merge(&mut held, &mut || live.pop()) {
            times.push(e.timing());
        }
        assert_eq!(times, [0, 0, 200]);
    }
}
