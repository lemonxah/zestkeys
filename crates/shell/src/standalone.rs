use jack::{Client, ClientOptions, PortFlags};
use nice_plug::prelude::*;
use std::time::Duration;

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

pub fn run<P: Plugin>() {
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
    nice_export_standalone::<P>();
}
