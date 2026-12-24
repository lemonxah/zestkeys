use crate::{inputs, player};
use nice_plug::prelude::*;
use std::os::unix::process::CommandExt;
use std::path::Path;

const PIPEWIRE_JACK: [&str; 3] = [
    "/usr/lib/x86_64-linux-gnu/pipewire-0.3/jack",
    "/usr/lib64/pipewire-0.3/jack",
    "/usr/lib/pipewire-0.3/jack",
];

fn prefer_pipewire() {
    let socket = std::env::var_os("XDG_RUNTIME_DIR").map(|d| Path::new(&d).join("pipewire-0"));
    if !socket.is_some_and(|s| s.exists()) {
        return;
    }
    let Some(folder) = PIPEWIRE_JACK.iter().find(|d| Path::new(d).join("libjack.so.0").exists())
    else {
        return;
    };
    let paths = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
    if paths.split(':').any(|p| p == *folder) {
        return;
    }
    let Ok(program) = std::env::current_exe() else { return };
    let paths = if paths.is_empty() { folder.to_string() } else { format!("{folder}:{paths}") };
    let error = std::process::Command::new(program)
        .args(std::env::args_os().skip(1))
        .env("LD_LIBRARY_PATH", paths)
        .exec();
    eprintln!("Could not restart with PipeWire's JACK library: {error}");
}

pub fn run<P: Plugin>() {
    run_with::<P>(std::env::args().collect());
}

pub fn run_with<P: Plugin>(args: Vec<String>) {
    prefer_pipewire();
    let name = P::NAME.to_lowercase().replace(' ', "_");
    inputs::start(name, std::env::var_os("ZESTKEYS_NO_CONNECT").is_none());
    nice_export_standalone_with_args::<P, _>(player::split_song(args));
}
