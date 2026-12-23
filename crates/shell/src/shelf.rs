use crate::backdrop;
use std::path::PathBuf;

const LONGEST: usize = 26;
const ENDING: &str = "preset";

#[derive(Clone, Debug, PartialEq)]
pub struct Own {
    pub name: String,
    pub values: Vec<(String, f32)>,
}

pub struct Shelf(Option<PathBuf>);

pub fn allowed(c: char) -> bool {
    c.is_alphanumeric() || " -_'&+()#!,".contains(c)
}

pub fn extend(name: &mut String, c: char) {
    if allowed(c) && name.chars().count() < LONGEST {
        name.push(c);
    }
}

impl Shelf {
    pub fn new(instrument: &str) -> Self {
        let folder = backdrop::folder().map(|f| f.join("presets").join(instrument.to_lowercase()));
        Self(folder)
    }

    pub fn read(&self) -> Vec<Own> {
        let Some(files) = self.0.as_ref().and_then(|f| std::fs::read_dir(f).ok()) else {
            return Vec::new();
        };
        let mut own: Vec<Own> = files
            .flatten()
            .filter_map(|file| {
                let path = file.path();
                if path.extension()? != ENDING {
                    return None;
                }
                let text = std::fs::read_to_string(&path).ok()?;
                let values = text
                    .lines()
                    .filter_map(|line| line.split_once('='))
                    .filter_map(|(id, v)| Some((id.to_string(), v.parse::<f32>().ok()?)))
                    .filter(|(_, v)| v.is_finite())
                    .collect();
                Some(Own { name: path.file_stem()?.to_str()?.to_string(), values })
            })
            .collect();
        own.sort_by_key(|o| (o.name.to_lowercase(), o.name.clone()));
        own
    }

    fn path(&self, name: &str) -> Option<PathBuf> {
        let safe = !name.trim().is_empty() && name.chars().all(allowed);
        safe.then(|| self.0.as_ref().map(|f| f.join(format!("{name}.{ENDING}"))))?
    }

    pub fn write(&self, own: &Own) -> bool {
        let (Some(folder), Some(path)) = (&self.0, self.path(&own.name)) else { return false };
        let text: String = own.values.iter().map(|(id, v)| format!("{id}={v}\n")).collect();
        let draft = path.with_extension("part");
        std::fs::create_dir_all(folder).is_ok()
            && std::fs::write(&draft, text).is_ok()
            && std::fs::rename(&draft, &path).is_ok()
    }

    pub fn remove(&self, name: &str) {
        if let Some(path) = self.path(name) {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub fn unused(own: &[Own]) -> String {
    (1..)
        .map(|i| format!("My preset {i}"))
        .find(|name| own.iter().all(|o| o.name != *name))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_and_drops_presets() {
        let folder = std::env::temp_dir().join(format!("zestkeys-shelf-{}", std::process::id()));
        let shelf = Shelf(Some(folder.clone()));
        assert!(shelf.read().is_empty());
        let first = Own { name: "Bright & big".into(), values: vec![("gain".into(), 0.5), ("room".into(), -1.25)] };
        let second = Own { name: "another".into(), values: vec![("gain".into(), 1.0)] };
        assert!(shelf.write(&first) && shelf.write(&second));
        assert_eq!(shelf.read(), vec![second.clone(), first.clone()]);
        let changed = Own { values: vec![("gain".into(), 0.1)], ..first };
        assert!(shelf.write(&changed));
        assert_eq!(shelf.read(), vec![second.clone(), changed.clone()]);
        shelf.remove(&changed.name);
        assert_eq!(shelf.read(), vec![second]);
        assert!(!shelf.write(&Own { name: "../escape".into(), values: Vec::new() }));
        assert!(!shelf.write(&Own { name: "  ".into(), values: Vec::new() }));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn offers_a_free_name() {
        let taken = |n: &str| Own { name: n.into(), values: Vec::new() };
        assert_eq!(unused(&[]), "My preset 1");
        assert_eq!(unused(&[taken("My preset 1"), taken("My preset 3")]), "My preset 2");
    }
}
