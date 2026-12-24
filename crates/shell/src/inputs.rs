use crate::backdrop;
use jack::{Client, ClientOptions, PortFlags};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

const LOOK: Duration = Duration::from_millis(1000);
const SETTLE: Duration = Duration::from_millis(250);

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub port: String,
    pub label: String,
    pub linked: bool,
}

struct Board {
    devices: Mutex<Vec<Device>>,
    orders: Mutex<Sender<(String, bool)>>,
}

static BOARD: OnceLock<Board> = OnceLock::new();

pub fn available() -> bool {
    BOARD.get().is_some()
}

pub fn devices() -> Vec<Device> {
    let list = BOARD.get().and_then(|b| b.devices.lock().ok());
    list.map(|d| d.clone()).unwrap_or_default()
}

pub fn link(port: &str, on: bool) {
    if let Some(orders) = BOARD.get().and_then(|b| b.orders.lock().ok()) {
        let _ = orders.send((port.to_string(), on));
    }
}

fn label(port: &str) -> String {
    let (client, name) = port.split_once(':').unwrap_or(("", port));
    if client == "bluez_midi.server" {
        return "Bluetooth MIDI".into();
    }
    if matches!(name, "out" | "output" | "midi_out") {
        return client.into();
    }
    let name = name.trim_end_matches("(capture)").trim();
    match name.split_once(':') {
        Some((device, rest)) if !rest.trim().is_empty() => format!("{} · {}", device.trim(), rest.trim()),
        _ => name.trim_end_matches(':').into(),
    }
}

struct Refused {
    path: Option<PathBuf>,
    ports: HashSet<String>,
}

impl Refused {
    fn read(path: Option<PathBuf>) -> Self {
        let text = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        Self { path, ports: text.lines().filter(|l| !l.is_empty()).map(String::from).collect() }
    }

    fn set(&mut self, port: &str, refused: bool) {
        let changed = if refused { self.ports.insert(port.into()) } else { self.ports.remove(port) };
        let Some(path) = self.path.as_ref().filter(|_| changed) else { return };
        let mut lines: Vec<&str> = self.ports.iter().map(String::as_str).collect();
        lines.sort_unstable();
        let _ = path.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(path, lines.iter().map(|l| format!("{l}\n")).collect::<String>());
    }
}

fn plan(known: &HashSet<String>, now: &[Device], refused: &HashSet<String>, auto: bool) -> Vec<(String, bool)> {
    now.iter()
        .filter_map(|d| {
            let wanted = !refused.contains(&d.port);
            let act = if wanted { auto && !d.linked && !known.contains(&d.port) } else { d.linked };
            act.then(|| (d.port.clone(), wanted))
        })
        .collect()
}

fn look(client: &Client, input: &str) -> Vec<Device> {
    let own = client.port_by_name(input);
    client
        .ports(None, Some("midi"), PortFlags::IS_OUTPUT | PortFlags::IS_PHYSICAL)
        .into_iter()
        .filter(|port| !port.to_lowercase().contains("midi through"))
        .map(|port| Device {
            label: label(&port),
            linked: own.as_ref().is_some_and(|i| i.is_connected_to(&port).unwrap_or(false)),
            port,
        })
        .collect()
}

fn speakers(client: &Client, own: &str) {
    let outputs = client.ports(Some(own), Some("audio"), PortFlags::IS_OUTPUT);
    let wired = |port: &String| {
        client.port_by_name(port).is_some_and(|p| p.connected_count().unwrap_or(0) > 0)
    };
    if outputs.iter().any(wired) {
        return;
    }
    let speakers = client.ports(None, Some("audio"), PortFlags::IS_INPUT | PortFlags::IS_PHYSICAL);
    for (from, to) in outputs.iter().zip(speakers.iter().take(2)) {
        let _ = client.connect_ports_by_name(from, to);
    }
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn tell_zestbay(port: &str, input: &str) -> Option<()> {
    let folder = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    let mut stream = UnixStream::connect(folder.join("zestbay/control.sock")).ok()?;
    stream.set_read_timeout(Some(LOOK)).ok()?;
    stream.set_write_timeout(Some(LOOK)).ok()?;
    let request = format!("{{\"cmd\":\"disconnect\",\"from\":{},\"to\":{}}}\n", quote(port), quote(input));
    stream.write_all(request.as_bytes()).ok()?;
    let _ = stream.read(&mut [0; 1024]);
    Some(())
}

fn apply(client: &Client, input: &str, port: &str, on: bool) {
    if on {
        let _ = client.connect_ports_by_name(port, input);
    } else {
        tell_zestbay(port, input);
        let _ = client.disconnect_ports_by_name(port, input);
    }
}

fn watch(name: &str, auto: bool, orders: Receiver<(String, bool)>, board: &Board) {
    let own = format!("^{name}:");
    let mut refused = Refused::read(backdrop::folder().map(|f| f.join("midi-off").join(name)));
    let (client, input) = loop {
        std::thread::sleep(SETTLE);
        let Ok((client, _)) = Client::new("zestkeys_patcher", ClientOptions::NO_START_SERVER) else {
            continue;
        };
        let outputs = client.ports(Some(&own), Some("audio"), PortFlags::IS_OUTPUT);
        let inputs = client.ports(Some(&own), Some("midi"), PortFlags::IS_INPUT);
        if let (true, Some(input)) = (outputs.len() >= 2, inputs.into_iter().next()) {
            break (client, input);
        }
    };
    if auto {
        speakers(&client, &own);
    }
    let mut known = HashSet::new();
    loop {
        let now = look(&client, &input);
        for (port, on) in plan(&known, &now, &refused.ports, auto) {
            apply(&client, &input, &port, on);
        }
        known = now.into_iter().map(|d| d.port).collect();
        if let Ok(mut devices) = board.devices.lock() {
            *devices = look(&client, &input);
        }
        match orders.recv_timeout(LOOK) {
            Ok((port, on)) => {
                refused.set(&port, !on);
                apply(&client, &input, &port, on);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

pub fn start(name: String, auto: bool) {
    let (orders, inbox) = channel();
    let board = Board { devices: Mutex::new(Vec::new()), orders: Mutex::new(orders) };
    if BOARD.set(board).is_err() {
        return;
    }
    std::thread::spawn(move || {
        if let Some(board) = BOARD.get() {
            watch(&name, auto, inbox, board);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(port: &str, linked: bool) -> Device {
        Device { port: port.into(), label: label(port), linked }
    }

    fn set(ports: &[&str]) -> HashSet<String> {
        ports.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn connects_every_new_device_once() {
        let now = [device("a:out", false), device("b:out", false), device("c:out", true)];
        let both = vec![("a:out".to_string(), true), ("b:out".to_string(), true)];
        assert_eq!(plan(&set(&[]), &now, &set(&[]), true), both);
        assert_eq!(plan(&set(&["a:out"]), &now, &set(&[]), true), both[1..]);
        assert!(plan(&set(&["a:out", "b:out", "c:out"]), &now, &set(&[]), true).is_empty());
        assert!(plan(&set(&[]), &now, &set(&[]), false).is_empty());
    }

    #[test]
    fn keeps_refused_devices_off() {
        let now = [device("a:out", true), device("b:out", false)];
        let known = set(&["a:out", "b:out"]);
        assert_eq!(plan(&known, &now, &set(&["a:out", "b:out"]), true), vec![("a:out".to_string(), false)]);
    }

    #[test]
    fn remembers_refused_devices() {
        let path = std::env::temp_dir().join(format!("zestkeys-midi-{}", std::process::id())).join("piano");
        let mut refused = Refused::read(Some(path.clone()));
        refused.set("Midi-Bridge:One: MIDI 1 (capture)", true);
        refused.set("two:out", true);
        refused.set("two:out", false);
        assert_eq!(Refused::read(Some(path.clone())).ports, set(&["Midi-Bridge:One: MIDI 1 (capture)"]));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn quotes_port_names() {
        assert_eq!(quote("a \"b\" \\ c\n"), "\"a \\\"b\\\" \\\\ c\"");
    }

    #[test]
    fn names_devices_plainly() {
        assert_eq!(label("Midi-Bridge:Roland Digital Piano: MIDI 1 (capture)"), "Roland Digital Piano · MIDI 1");
        assert_eq!(label("BLE MIDI 1:out"), "BLE MIDI 1");
        assert_eq!(label("bluez_midi.server:out"), "Bluetooth MIDI");
        assert_eq!(label("system:midi_capture_1"), "midi_capture_1");
    }
}
