use jack::{Client, ClientOptions, PortFlags};
use nice_plug::prelude::*;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn zestbay() -> bool {
    let folder = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    folder.is_some_and(|f| UnixStream::connect(f.join("zestbay/control.sock")).is_ok())
}

fn patch(name: &str) -> Option<()> {
    let (client, _) = Client::new("zestkeys_patcher", ClientOptions::NO_START_SERVER).ok()?;
    let own = format!("^{name}:");
    let find = |kind: &str, flags| client.ports(Some(&own), Some(kind), flags);
    let outputs = find("audio", PortFlags::IS_OUTPUT);
    if outputs.len() < 2 {
        return None;
    }
    let wired = |port: &str| {
        client
            .port_by_name(port)
            .is_some_and(|p| p.connected_count().unwrap_or(0) > 0)
    };
    if !outputs.iter().any(|p| wired(p)) {
        let speakers =
            client.ports(None, Some("audio"), PortFlags::IS_INPUT | PortFlags::IS_PHYSICAL);
        for (from, to) in outputs.iter().zip(speakers.iter().take(2)) {
            let _ = client.connect_ports_by_name(from, to);
        }
    }
    if zestbay() {
        return Some(());
    }
    let inputs = find("midi", PortFlags::IS_INPUT);
    let input = client.port_by_name(inputs.first()?)?;
    let devices = client.ports(None, Some("midi"), PortFlags::IS_OUTPUT | PortFlags::IS_PHYSICAL);
    for device in devices {
        let through = device.to_lowercase().contains("midi through");
        if !through && !input.is_connected_to(&device).unwrap_or(false) {
            let _ = client.connect_ports_by_name(&device, inputs.first()?);
        }
    }
    Some(())
}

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
    if std::env::var_os("ZESTKEYS_NO_CONNECT").is_none() {
        let name = P::NAME.to_lowercase().replace(' ', "_");
        std::thread::spawn(move || {
            for _ in 0..40 {
                std::thread::sleep(Duration::from_millis(250));
                if patch(&name).is_some() {
                    break;
                }
            }
        });
    }
    nice_export_standalone_with_args::<P, _>(args);
}
