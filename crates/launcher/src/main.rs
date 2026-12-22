use iced_baseview::{
    Background, Border, Center, Color, Element, Fill, IcedWindowSettings, PollSubNotifier, Theme,
    application,
    baseview::{self, dpi::LogicalSize},
    widget::{Space, button, column, container, row, text},
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, io};

const INSTRUMENTS: [(&str, &str, [f32; 3]); 10] = [
    ("Piano", "Concert grand", [0.93, 0.68, 0.32]),
    ("Organ", "Pipes and drawbars", [0.40, 0.74, 0.70]),
    ("Guitar", "Steel, nylon, electric", [0.86, 0.47, 0.28]),
    ("Bass", "Finger, pick, slap", [0.45, 0.70, 0.50]),
    ("Strings", "Violin to double bass", [0.80, 0.40, 0.38]),
    ("Drums", "Full kit", [0.42, 0.72, 0.86]),
    ("Pad", "Slow evolving layers", [0.72, 0.56, 0.95]),
    ("Scat", "Doo bah dat!", [0.98, 0.78, 0.30]),
    ("Synth", "Analogue polysynth", [0.95, 0.42, 0.62]),
    ("C64", "SID sound chip", [0.60, 0.54, 0.92]),
];

#[derive(Debug, Clone, Copy)]
enum Message {
    Open(usize),
    Install,
}

struct Launcher {
    portable: bool,
    status: String,
}

fn folder() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

fn program(name: &str) -> PathBuf {
    let id = format!("zestkeys-{}", name.to_lowercase());
    let installed = folder().join(&id);
    if installed.is_file() { installed } else { folder().join(id + "-standalone") }
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    let mut fresh = to.as_os_str().to_owned();
    fresh.push(".new");
    fs::copy(from, &fresh)?;
    fs::rename(&fresh, to)
}

fn install() -> io::Result<usize> {
    let home = PathBuf::from(env::var_os("HOME").ok_or(io::ErrorKind::NotFound)?);
    let lib = folder().join("../lib");
    let mut count = 0;
    for (kind, target) in [("clap", ".clap"), ("vst3", ".vst3")] {
        let target = home.join(target);
        fs::create_dir_all(&target)?;
        for entry in fs::read_dir(lib.join(kind))? {
            let entry = entry?;
            copy(&entry.path(), &target.join(entry.file_name()))?;
            count += 1;
        }
    }
    Ok(count)
}

fn report(result: io::Result<usize>) -> String {
    match result {
        Ok(count) => format!("Installed {count} plugins in ~/.clap and ~/.vst3"),
        Err(e) => format!("Could not install the plugins: {e}"),
    }
}

impl Launcher {
    fn new() -> Self {
        Self {
            portable: env::var_os("APPDIR").is_some(),
            status: String::new(),
        }
    }

    fn theme(&self) -> Option<Theme> {
        Some(Theme::Dark)
    }

    fn update(&mut self, message: Message) {
        self.status = match message {
            Message::Open(i) => {
                let name = INSTRUMENTS[i].0;
                match Command::new(program(name)).spawn() {
                    Ok(mut child) => {
                        std::thread::spawn(move || child.wait());
                        format!("Opened ZestKeys {name}")
                    }
                    Err(e) => format!("Could not open ZestKeys {name}: {e}"),
                }
            }
            Message::Install => report(install()),
        };
    }

    fn view(&self) -> Element<'_, Message> {
        let mut grid = column![].spacing(14);
        for line in 0..2 {
            let mut tiles = row![].spacing(14);
            for i in line * 5..line * 5 + 5 {
                tiles = tiles.push(tile(i));
            }
            grid = grid.push(tiles);
        }
        let mut foot = row![text(&self.status).size(14).color(grey(0.62)), Space::new().width(Fill)]
            .align_y(Center)
            .height(36);
        if self.portable {
            foot = foot.push(
                button(text("Install plugins for my DAW").size(14))
                    .padding([8, 14])
                    .on_press(Message::Install),
            );
        }
        container(column![text("ZestKeys").size(30), grid, foot].spacing(18))
            .padding(24)
            .width(Fill)
            .height(Fill)
            .style(|_: &Theme| container::Style {
                background: Some(Background::Color(Color::from_rgb(0.055, 0.058, 0.07))),
                text_color: Some(grey(0.94)),
                ..container::Style::default()
            })
            .into()
    }
}

fn grey(level: f32) -> Color {
    Color::from_rgb(level, level, level)
}

fn tile(i: usize) -> Element<'static, Message> {
    let (name, about, [r, g, b]) = INSTRUMENTS[i];
    let accent = Color::from_rgb(r, g, b);
    button(
        column![
            text(name).size(22).color(accent),
            text(about).size(13).color(grey(0.66)),
        ]
        .spacing(6),
    )
    .padding(18)
    .width(Fill)
    .height(112)
    .on_press(Message::Open(i))
    .style(move |_: &Theme, status| {
        let lit = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(grey(if lit { 0.155 } else { 0.105 }))),
            border: Border {
                color: if lit { accent } else { grey(0.18) },
                width: 1.0,
                radius: 10.0.into(),
            },
            ..button::Style::default()
        }
    })
    .into()
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {}
        Some("--install") => return println!("{}", report(install())),
        Some("--version") => return println!("zestkeys {}", env!("CARGO_PKG_VERSION")),
        Some(name) => {
            let found = INSTRUMENTS.iter().find(|i| i.0.eq_ignore_ascii_case(name));
            let Some((name, _, _)) = found else {
                eprintln!("usage: zestkeys [piano|organ|guitar|bass|strings|drums|pad|scat|synth|c64|--install|--version]");
                std::process::exit(2);
            };
            let status = Command::new(program(name)).args(&args[1..]).status();
            std::process::exit(status.ok().and_then(|s| s.code()).unwrap_or(1));
        }
    }
    unsafe { baseview::assume_standalone_in_process() };
    let opened = iced_baseview::create_window(
        IcedWindowSettings::new()
            .with_title("ZestKeys")
            .with_size(LogicalSize::new(1060.0, 400.0)),
        PollSubNotifier::new(),
        |_| {
            Ok(application(Launcher::new, Launcher::update, Launcher::view)
                .theme(Launcher::theme)
                .run())
        },
        None,
    );
    match opened {
        Ok((window, _)) => {
            let _ = window.run_until_closed();
        }
        Err(e) => {
            eprintln!("Could not open the window: {e:?}");
            std::process::exit(1);
        }
    }
}
