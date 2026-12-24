use std::path::{Path, PathBuf};
use std::{env, fs, io};
use zestkeys_shell::rack::{self, Lineup, Seat, Suite, seat};

const NAMES: [&str; 11] =
    ["piano", "organ", "guitar", "bass", "strings", "winds", "drums", "pad", "scat", "synth", "c64"];

struct All;

impl Lineup for All {
    const NAME: &'static str = "ZestKeys";

    fn seats() -> Vec<Seat> {
        vec![
            seat::<zestkeys_piano::Piano>(),
            seat::<zestkeys_organ::Organ>(),
            seat::<zestkeys_guitar::Guitar>(),
            seat::<zestkeys_bass::Bass>(),
            seat::<zestkeys_strings::Strings>(),
            seat::<zestkeys_winds::Winds>(),
            seat::<zestkeys_drums::Drums>(),
            seat::<zestkeys_pad::Pad>(),
            seat::<zestkeys_scat::Scat>(),
            seat::<zestkeys_synth::Synth>(),
            seat::<zestkeys_c64::C64>(),
        ]
    }

    fn install() -> Option<fn() -> String> {
        env::var_os("APPDIR").map(|_| (|| report(install())) as fn() -> String)
    }
}

fn folder() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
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

fn main() {
    let mut args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--install") => return println!("{}", report(install())),
        Some("--version") => return println!("zestkeys {}", env!("CARGO_PKG_VERSION")),
        Some(name) if !name.starts_with('-') && !zestkeys_shell::is_song(name) => {
            let Some(at) = NAMES.iter().position(|n| n.eq_ignore_ascii_case(name)) else {
                eprintln!("usage: zestkeys [{}] [song.mid] | --install | --version", NAMES.join("|"));
                std::process::exit(2);
            };
            rack::open_on(at);
            args.remove(1);
        }
        _ => {
            let last = rack::last().and_then(|name| NAMES.iter().position(|n| *n == name));
            rack::open_on(last.unwrap_or(0));
        }
    }
    zestkeys_shell::run_with::<Suite<All>>(args);
}
