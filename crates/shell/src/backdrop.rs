use crate::stage::{Backdrop, Options, Tint};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const LARGEST: u32 = 3840;

#[derive(Debug)]
pub struct Photo {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Photo {
    fn open(path: &Path) -> Option<Self> {
        let image = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?;
        let image = if image.width().max(image.height()) > LARGEST {
            image.resize(LARGEST, LARGEST, image::imageops::FilterType::Triangle)
        } else {
            image
        };
        let pixels = image.to_rgba8();
        Some(Self {
            path: path.to_path_buf(),
            width: pixels.width(),
            height: pixels.height(),
            pixels: pixels.into_raw(),
        })
    }
}

#[derive(Default)]
struct Desk {
    ready: Option<(Arc<Photo>, bool)>,
    busy: bool,
}

#[derive(Clone, Default)]
pub struct Picker(Arc<Mutex<Desk>>);

impl Picker {
    fn work(&self, chosen: bool, path: impl FnOnce() -> Option<PathBuf> + Send + 'static) {
        let Ok(mut desk) = self.0.lock() else { return };
        if desk.busy {
            return;
        }
        desk.busy = true;
        let shared = self.0.clone();
        std::thread::spawn(move || {
            let photo = path().and_then(|p| Photo::open(&p)).map(Arc::new);
            if let Ok(mut desk) = shared.lock() {
                desk.busy = false;
                if let Some(photo) = photo {
                    desk.ready = Some((photo, chosen));
                }
            }
        });
    }

    pub fn ask(&self) {
        self.work(true, || {
            rfd::FileDialog::new()
                .set_title("Choose a stage background")
                .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
                .pick_file()
        });
    }

    pub fn load(&self, path: PathBuf) {
        self.work(false, move || Some(path));
    }

    pub fn take(&self) -> Option<(Arc<Photo>, bool)> {
        self.0.try_lock().ok()?.ready.take()
    }
}

pub fn folder() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    Some(base.join("zestkeys"))
}

fn file() -> Option<PathBuf> {
    Some(folder()?.join("stage.conf"))
}

pub fn save(options: &Options, photo: Option<&Path>) {
    let Some(path) = file() else { return };
    let mut text = format!(
        "tint={}\nbackdrop={}\nkeys={}\nspeed={}\n",
        options.tint as u8, options.backdrop as u8, options.keys, options.speed
    );
    if let Some(photo) = photo {
        text += &format!("image={}\n", photo.display());
    }
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(path, text);
}

pub fn restore(options: &mut Options) -> Option<PathBuf> {
    let text = std::fs::read_to_string(file()?).ok()?;
    let mut photo = None;
    for (name, value) in text.lines().filter_map(|l| l.split_once('=')) {
        match name {
            "tint" => {
                let found = Tint::ALL.into_iter().find(|t| (*t as u8).to_string() == value);
                options.tint = found.unwrap_or(options.tint);
            }
            "backdrop" => {
                let all = [Backdrop::Stars, Backdrop::Black, Backdrop::Image];
                let found = all.into_iter().find(|b| (*b as u8).to_string() == value);
                options.backdrop = found.unwrap_or(options.backdrop);
            }
            "keys" => options.keys = value != "false",
            "speed" => {
                let speed = value.parse().unwrap_or(options.speed);
                options.speed = f32::clamp(speed, 60.0, 500.0);
            }
            "image" => photo = Some(PathBuf::from(value)),
            _ => {}
        }
    }
    photo
}
