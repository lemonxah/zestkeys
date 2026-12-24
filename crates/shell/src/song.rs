use std::path::Path;

pub const DRUM_CHANNEL: u8 = 9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Off(u8),
    On(u8, f32),
    Control(u8, f32),
    Bend(f32),
    Press(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub at: f64,
    pub part: u16,
    pub act: Act,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub channel: u8,
    pub notes: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Song {
    pub name: String,
    pub parts: Vec<Part>,
    pub moments: Vec<Moment>,
    pub length: f64,
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Option<u8> {
        let b = *self.data.get(self.at)?;
        self.at += 1;
        Some(b)
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let slice = self.data.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    fn number(&mut self, n: usize) -> Option<u32> {
        Some(self.take(n)?.iter().fold(0, |a, b| a << 8 | *b as u32))
    }

    fn length(&mut self) -> Option<u32> {
        let mut value = 0;
        for _ in 0..4 {
            let b = self.byte()?;
            value = value << 7 | (b & 127) as u32;
            if b < 128 {
                return Some(value);
            }
        }
        None
    }
}

enum Raw {
    Tempo(u32),
    Play(u8, Act),
}

struct Track {
    name: String,
    events: Vec<(u64, Raw)>,
}

fn track(data: &[u8]) -> Track {
    let mut out = Track { name: String::new(), events: Vec::new() };
    let mut r = Reader { data, at: 0 };
    let mut tick = 0u64;
    let mut status = 0u8;
    while let Some(()) = step(&mut r, &mut tick, &mut status, &mut out) {}
    out
}

fn step(r: &mut Reader, tick: &mut u64, status: &mut u8, out: &mut Track) -> Option<()> {
    *tick += r.length()? as u64;
    let first = r.byte()?;
    let lead = if first >= 128 {
        first
    } else {
        r.at -= 1;
        *status
    };
    match lead {
        0xFF => {
            let kind = r.byte()?;
            let size = r.length()? as usize;
            let body = r.take(size)?;
            match (kind, body) {
                (0x51, [a, b, c]) => {
                    let tempo = (*a as u32) << 16 | (*b as u32) << 8 | *c as u32;
                    out.events.push((*tick, Raw::Tempo(tempo.max(1))));
                }
                (0x03, name) if out.name.is_empty() => {
                    out.name = String::from_utf8_lossy(name).trim_matches(|c: char| c.is_whitespace() || c == '\0').into();
                }
                (0x2F, _) => return None,
                _ => {}
            }
        }
        0xF0 | 0xF7 => {
            let size = r.length()? as usize;
            r.take(size)?;
        }
        0x80..=0xEF => {
            *status = lead;
            let a = r.byte()? & 127;
            let b = if matches!(lead >> 4, 0xC | 0xD) { 0 } else { r.byte()? & 127 };
            let act = match lead >> 4 {
                0x9 if b > 0 => Act::On(a, b as f32 / 127.0),
                0x8 | 0x9 => Act::Off(a),
                0xB if matches!(a, 1 | 11 | 64 | 66 | 67) => Act::Control(a, b as f32 / 127.0),
                0xD => Act::Press(a as f32 / 127.0),
                0xE => Act::Bend(((b as i32) << 7 | a as i32) as f32 / 16_384.0),
                _ => return Some(()),
            };
            out.events.push((*tick, Raw::Play(lead & 15, act)));
        }
        _ => return None,
    }
    Some(())
}

impl Song {
    pub fn open(path: &Path) -> Result<Self, String> {
        let data = std::fs::read(path).map_err(|e| format!("Could not read the file: {e}"))?;
        let mut song = Self::parse(&data)?;
        song.name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        Ok(song)
    }

    pub fn parse(data: &[u8]) -> Result<Self, String> {
        let wrong = || "This is not a MIDI file".to_string();
        let start = data.windows(4).take(256).position(|w| w == b"MThd").ok_or_else(wrong)?;
        let mut r = Reader { data, at: start + 4 };
        let size = r.number(4).ok_or_else(wrong)? as usize;
        let mut head = Reader { data: r.take(size).ok_or_else(wrong)?, at: 0 };
        let kind = head.number(2).ok_or_else(wrong)?;
        head.number(2).ok_or_else(wrong)?;
        let division = head.number(2).ok_or_else(wrong)?;
        if kind > 1 {
            return Err("This kind of MIDI file is not supported".into());
        }
        let mut tracks = Vec::new();
        while let (Some(name), Some(size)) = (r.take(4), r.number(4)) {
            let rest = data.len() - r.at;
            let body = r.take((size as usize).min(rest)).unwrap_or_default();
            if name == b"MTrk" {
                tracks.push(track(body));
            }
        }

        let mut parts: Vec<(usize, Part)> = Vec::new();
        let mut order: Vec<(u64, u8, u16, Act)> = Vec::new();
        let mut tempos = vec![(0u64, 500_000u32)];
        for (t, track) in tracks.iter().enumerate() {
            for (tick, raw) in &track.events {
                match raw {
                    Raw::Tempo(tempo) => tempos.push((*tick, *tempo)),
                    Raw::Play(channel, act) => {
                        let found = parts.iter().position(|(at, p)| *at == t && p.channel == *channel);
                        let part = found.unwrap_or_else(|| {
                            let name = track.name.clone();
                            parts.push((t, Part { name, channel: *channel, notes: 0 }));
                            parts.len() - 1
                        });
                        parts[part].1.notes += matches!(act, Act::On(..)) as usize;
                        let rank = match act {
                            Act::Off(_) => 0,
                            Act::Control(..) | Act::Bend(_) | Act::Press(_) => 1,
                            Act::On(..) => 2,
                        };
                        order.push((*tick, rank, part as u16, *act));
                    }
                }
            }
        }
        if parts.iter().all(|(_, p)| p.notes == 0) {
            return Err("This MIDI file has no notes".into());
        }
        order.sort_by_key(|(tick, rank, ..)| (*tick, *rank));
        tempos.sort_by_key(|(tick, _)| *tick);

        let smpte = division & 0x8000 != 0;
        let fixed = {
            let frames = (-((division >> 8) as u8 as i8 as i32)).max(1) as f64;
            let frames = if frames == 29.0 { 30_000.0 / 1001.0 } else { frames };
            1.0 / (frames * (division & 255).max(1) as f64)
        };
        let beat = (division & 0x7FFF).max(1) as f64;
        let (mut next, mut from, mut base, mut unit) = (0, 0u64, 0.0f64, 0.0f64);
        let mut moments = Vec::with_capacity(order.len());
        for (tick, _, part, act) in order {
            while let Some((at, tempo)) = tempos.get(next).filter(|(at, _)| *at <= tick) {
                base += (at - from) as f64 * unit;
                from = *at;
                unit = if smpte { fixed } else { *tempo as f64 * 1.0e-6 / beat };
                next += 1;
            }
            moments.push(Moment { at: base + (tick - from) as f64 * unit, part, act });
        }

        let mut kept = vec![u16::MAX; parts.len()];
        let mut shown = Vec::new();
        for (i, (_, part)) in parts.into_iter().enumerate() {
            if part.notes > 0 {
                kept[i] = shown.len() as u16;
                shown.push(part);
            }
        }
        for (i, part) in shown.iter_mut().enumerate() {
            if part.name.is_empty() {
                part.name = if part.channel == DRUM_CHANNEL { "Drums".into() } else { format!("Part {}", i + 1) };
            }
        }
        moments.retain_mut(|m| {
            m.part = kept[m.part as usize];
            m.part != u16::MAX
        });
        let first = moments.iter().find(|m| matches!(m.act, Act::On(..))).map_or(0.0, |m| m.at);
        let skip = (first - 0.5).max(0.0);
        for m in &mut moments {
            m.at = (m.at - skip).max(0.0);
        }
        let length = moments.last().map_or(0.0, |m| m.at);
        Ok(Self { name: String::new(), parts: shown, moments, length })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn file(kind: u16, division: u16, tracks: &[&[u8]]) -> Vec<u8> {
        let mut out = b"MThd\0\0\0\x06".to_vec();
        for n in [kind, tracks.len() as u16, division] {
            out.extend(n.to_be_bytes());
        }
        for t in tracks {
            out.extend(b"MTrk");
            out.extend((t.len() as u32).to_be_bytes());
            out.extend(*t);
        }
        out
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1.0e-9
    }

    #[test]
    fn follows_tempo_changes_across_tracks() {
        let tempo: &[u8] = &[0, 0xFF, 0x51, 3, 0x07, 0xA1, 0x20, 96, 0xFF, 0x51, 3, 0x0F, 0x42, 0x40, 0, 0xFF, 0x2F, 0];
        let notes: &[u8] = &[0, 0x90, 60, 100, 96, 60, 0, 0, 62, 100, 96, 62, 0, 0, 0xFF, 0x2F, 0];
        let song = Song::parse(&file(1, 96, &[tempo, notes])).unwrap();
        let at: Vec<f64> = song.moments.iter().map(|m| m.at).collect();
        assert!(close(at[0], 0.0) && close(at[1], 0.5) && close(at[2], 0.5) && close(at[3], 1.5), "{at:?}");
        assert_eq!(song.moments[1].act, Act::Off(60));
        assert_eq!(song.moments[2].act, Act::On(62, 100.0 / 127.0));
        assert_eq!(song.parts.len(), 1);
        assert_eq!(song.parts[0].notes, 2);
    }

    #[test]
    fn splits_channels_and_keeps_names() {
        let notes: &[u8] = &[0, 0xFF, 3, 4, b'K', b'e', b'y', b's', 0, 0x90, 60, 90, 0, 0x99, 36, 90, 10, 0x80, 60, 0, 0, 0x89, 36, 0];
        let song = Song::parse(&file(0, 96, &[notes])).unwrap();
        assert_eq!(song.parts.iter().map(|p| p.channel).collect::<Vec<_>>(), [0, 9]);
        assert_eq!(song.parts[0].name, "Keys");
    }

    #[test]
    fn skips_long_silence_at_the_start() {
        let notes: &[u8] = &[0x8C, 0x00, 0x90, 60, 90, 96, 0x80, 60, 0];
        let song = Song::parse(&file(0, 96, &[notes])).unwrap();
        assert!(close(song.moments[0].at, 0.5) && close(song.length, 1.0));
    }

    #[test]
    fn survives_damaged_files() {
        assert!(Song::parse(b"").is_err());
        assert!(Song::parse(b"RIFF nothing here").is_err());
        assert!(Song::parse(&file(2, 96, &[])).is_err());
        let notes: &[u8] = &[0, 0x90, 60, 90, 96, 0x80, 60, 0, 0, 0xB0, 64, 127, 5, 0xE0, 0, 64, 0, 0xF0, 2, 1, 0xF7, 0, 0xFF, 0x2F, 0];
        let whole = file(1, 96, &[notes, notes]);
        for cut in 0..whole.len() {
            let _ = Song::parse(&whole[..cut]);
        }
        let mut seed = 7u32;
        for _ in 0..20_000 {
            let mut bad = whole.clone();
            for _ in 0..3 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let at = (seed >> 8) as usize % bad.len();
                bad[at] = seed as u8;
            }
            if let Ok(song) = Song::parse(&bad) {
                assert!(song.moments.windows(2).all(|w| w[0].at <= w[1].at && w[0].at.is_finite()));
            }
        }
    }
}
