//! System audio for the selected Cloud Flight S USB port. No default-device writes.
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize)]
pub struct AudioError {
    pub code: &'static str,
    pub detail: String,
}
impl AudioError {
    pub(crate) fn new(code: &'static str, detail: impl ToString) -> Self {
        Self {
            code,
            detail: detail.to_string(),
        }
    }
}
pub(crate) type Result<T> = std::result::Result<T, AudioError>;
#[derive(Clone, Debug, Serialize)]
pub struct Endpoint {
    pub id: String,
    pub name: String,
    pub direction: &'static str,
    pub volume: u16,
    pub muted: bool,
    pub writable: bool,
    #[cfg(any(target_os = "linux", test))]
    #[serde(skip)]
    pub(crate) index: u64,
    #[cfg(target_os = "linux")]
    #[serde(skip)]
    pub(crate) serial: Option<String>,
    pub channels: Vec<String>,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct AudioState {
    pub outputs: Vec<Endpoint>,
    pub inputs: Vec<Endpoint>,
    pub error: Option<AudioError>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Volume { percent: u16 },
    Mute { muted: bool },
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub endpoint: String,
    pub action: Action,
}
#[cfg(any(target_os = "linux", test))]
trait Runner {
    fn run(&mut self, args: &[&str]) -> Result<String>;
}
#[cfg(target_os = "linux")]
struct Pactl;
#[cfg(target_os = "linux")]
impl Runner for Pactl {
    fn run(&mut self, args: &[&str]) -> Result<String> {
        run_tool("pactl", args)
    }
}
#[cfg(target_os = "linux")]
pub(crate) fn run_tool(program: &str, args: &[&str]) -> Result<String> {
    use std::{
        io::Read,
        process::{Command, Stdio},
        thread,
        time::{Duration, Instant},
    };
    let mut child = Command::new(program)
        .args(args)
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            AudioError::new(
                if e.kind() == std::io::ErrorKind::NotFound {
                    if program == "pactl" {
                        "missing_pactl"
                    } else {
                        "missing_pipewire"
                    }
                } else {
                    "service"
                },
                e,
            )
        })?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| AudioError::new("service", "No stdout"))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| AudioError::new("service", "No stderr"))?;
    let output = thread::spawn(move || {
        let mut data = Vec::new();
        let result = stdout.read_to_end(&mut data);
        (result, data)
    });
    let errors = thread::spawn(move || {
        let mut data = Vec::new();
        let _ = stderr.read_to_end(&mut data);
        data
    });
    let end = Instant::now() + Duration::from_secs(3);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if Instant::now() < end => thread::sleep(Duration::from_millis(20)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(AudioError::new("service", "Audio server timed out"));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(AudioError::new("service", e));
            }
        }
    };
    let (read, data) = output
        .join()
        .map_err(|_| AudioError::new("service", "Audio reader stopped"))?;
    let detail = String::from_utf8_lossy(&errors.join().unwrap_or_default()).into_owned();
    if !status?.success() {
        return Err(AudioError::new("service", detail));
    }
    read.map_err(|e| AudioError::new("service", e))?;
    String::from_utf8(data).map_err(|e| AudioError::new("service", e))
}

#[cfg(any(target_os = "linux", test))]
fn endpoints(text: &str, id: &str, direction: &'static str) -> Result<Vec<Endpoint>> {
    let interface = id
        .strip_prefix("cloud-flight-s:/sys/devices/")
        .ok_or_else(|| AudioError::new("selection", "Select the USB receiver again"))?;
    let (port, _) = interface
        .rsplit_once('/')
        .ok_or_else(|| AudioError::new("selection", "Missing USB port"))?;
    let prefix = format!("/devices/{port}/");
    let data: Vec<serde_json::Value> =
        serde_json::from_str(text).map_err(|e| AudioError::new("service", e))?;
    Ok(data
        .iter()
        .filter_map(|node| {
            let p = &node["properties"];
            if p["device.vendor.id"].as_str() != Some("0x0951")
                || p["device.product.id"].as_str() != Some("0x16ea")
                || !p["sysfs.path"].as_str()?.starts_with(&prefix)
            {
                return None;
            }
            let name = node["name"].as_str()?;
            // Playback monitors are not microphones, even though they share the USB properties.
            if direction == "input"
                && (!name.starts_with("alsa_input.") || name.ends_with(".monitor"))
            {
                return None;
            }
            let index = node["index"].as_u64()?;
            let serial = p["object.serial"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| p["object.serial"].as_u64().map(|s| s.to_string()));
            let values: Vec<_> = node["volume"]
                .as_object()?
                .values()
                .filter_map(|v| v["value"].as_f64())
                .collect();
            if values.is_empty() {
                return None;
            }
            let volume = (values.iter().sum::<f64>() / values.len() as f64 / 65536.0 * 100.0)
                .round()
                .clamp(0.0, 65535.0) as u16;
            Some(Endpoint {
                id: format!("{index}:{}:{name}", serial.as_deref().unwrap_or("unknown")),
                name: name.into(),
                direction,
                volume,
                muted: node["mute"].as_bool()?,
                writable: serial.is_some(),
                #[cfg(target_os = "linux")]
                serial,
                channels: node["channel_map"]
                    .as_str()
                    .unwrap_or("")
                    .split(',')
                    .filter(|v| !v.is_empty())
                    .map(str::to_owned)
                    .collect(),
                index,
            })
        })
        .collect())
}
#[cfg(any(target_os = "linux", test))]
fn read_with(runner: &mut impl Runner, id: &str) -> Result<AudioState> {
    let outputs = endpoints(&runner.run(&["-f", "json", "list", "sinks"])?, id, "output")?;
    let inputs = endpoints(
        &runner.run(&["-f", "json", "list", "sources"])?,
        id,
        "input",
    )?;
    if outputs.is_empty() && inputs.is_empty() {
        return Err(AudioError::new(
            "disconnected",
            "No audio endpoints for the selected receiver",
        ));
    }
    Ok(AudioState {
        outputs,
        inputs,
        error: None,
    })
}
#[cfg(any(target_os = "linux", test))]
fn apply_with(runner: &mut impl Runner, id: &str, change: &Change) -> Result<AudioState> {
    if matches!(change.action,Action::Volume{percent} if percent>100) {
        return Err(AudioError::new("range", "Volume must be between 0 and 100"));
    }
    let before = read_with(runner, id)?;
    let target = before
        .outputs
        .iter()
        .chain(&before.inputs)
        .find(|e| e.id == change.endpoint && e.writable)
        .ok_or_else(|| {
            AudioError::new(
                "selection",
                "Audio endpoint changed; reload before applying",
            )
        })?;
    let command = match (&change.action, target.direction) {
        (Action::Volume { .. }, "output") => "set-sink-volume",
        (Action::Volume { .. }, _) => "set-source-volume",
        (Action::Mute { .. }, "output") => "set-sink-mute",
        (Action::Mute { .. }, _) => "set-source-mute",
    };
    let value = match change.action {
        Action::Volume { percent } => format!("{percent}%"),
        Action::Mute { muted } => {
            if muted {
                "1".into()
            } else {
                "0".into()
            }
        }
    };
    // Numeric server IDs are obtained from a fresh, USB-matched inventory. Never pass
    // default targets, arbitrary commands or frontend-supplied names to pactl.
    runner.run(&[command, &target.index.to_string(), &value])?;
    for _ in 0..3 {
        let state = read_with(runner, id)?;
        if state.outputs.iter().chain(&state.inputs).any(|e| {
            e.id == target.id
                && match change.action {
                    Action::Volume { percent } => e.volume.abs_diff(percent) <= 1,
                    Action::Mute { muted } => e.muted == muted,
                }
        }) {
            return Ok(state);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Err(AudioError::new(
        "unconfirmed",
        "The audio server did not confirm the requested change",
    ))
}
pub fn read(id: &str) -> AudioState {
    #[cfg(not(target_os = "linux"))]
    let _ = id;
    #[cfg(target_os = "linux")]
    let result = read_with(&mut Pactl, id);
    #[cfg(not(target_os = "linux"))]
    let result: Result<AudioState> = Err(AudioError::new(
        "unsupported",
        "System audio controls are currently available on Linux",
    ));
    result.unwrap_or_else(|error| AudioState {
        error: Some(error),
        ..Default::default()
    })
}
pub fn apply(id: &str, change: Change) -> Result<AudioState> {
    #[cfg(target_os = "linux")]
    return apply_with(&mut Pactl, id, &change);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (id, change);
        Err(AudioError::new(
            "unsupported",
            "System audio controls are currently available on Linux",
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "cloud-flight-s:/sys/devices/pci/usb3/3-2/3-2:1.5";
    fn node(name: &str, path: &str, serial: &str) -> serde_json::Value {
        serde_json::json!({"index":53,"name":name,"mute":false,"volume":{"mono":{"value":65536}},"properties":{"device.vendor.id":"0x0951","device.product.id":"0x16ea","sysfs.path":path,"object.serial":serial}})
    }
    #[test]
    fn excludes_other_ports_and_playback_monitors() {
        let source = node(
            "alsa_input.hyperx",
            "/devices/pci/usb3/3-2/3-2:1.0/sound/card2",
            "99",
        );
        let mut other = source.clone();
        other["properties"]["sysfs.path"] = "/devices/pci/usb3/3-20/3-20:1.0/sound/card3".into();
        let mut monitor = source.clone();
        monitor["name"] = "alsa_output.hyperx.monitor".into();
        let list = serde_json::to_string(&vec![source, other, monitor]).unwrap();
        let selected = endpoints(&list, ID, "input").unwrap();
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].volume, 100);
    }
    struct Fake {
        node: serde_json::Value,
        calls: Vec<Vec<String>>,
        confirm: bool,
    }
    impl Runner for Fake {
        fn run(&mut self, args: &[&str]) -> Result<String> {
            self.calls
                .push(args.iter().map(|s| s.to_string()).collect());
            if args[0] == "-f" {
                return Ok(if args[3] == "sinks" {
                    format!("[{}]", self.node)
                } else {
                    "[]".into()
                });
            }
            if self.confirm {
                self.node["mute"] = true.into();
            }
            Ok(String::new())
        }
    }
    fn fake() -> Fake {
        Fake {
            node: node(
                "alsa_output.hyperx",
                "/devices/pci/usb3/3-2/3-2:1.0/sound/card2",
                "99",
            ),
            calls: vec![],
            confirm: true,
        }
    }
    #[test]
    fn applies_only_to_selected_generation_and_confirms_readback() {
        let mut f = fake();
        let endpoint = read_with(&mut f, ID).unwrap().outputs[0].id.clone();
        let state = apply_with(
            &mut f,
            ID,
            &Change {
                endpoint,
                action: Action::Mute { muted: true },
            },
        )
        .unwrap();
        assert!(state.outputs[0].muted);
        assert!(f.calls.iter().any(|a| a == &["set-sink-mute", "53", "1"]));
    }
    #[test]
    fn rejects_reused_endpoint_ids_and_volume_above_100() {
        let mut f = fake();
        let endpoint = read_with(&mut f, ID).unwrap().outputs[0].id.clone();
        f.node["properties"]["object.serial"] = "100".into();
        assert!(apply_with(
            &mut f,
            ID,
            &Change {
                endpoint,
                action: Action::Mute { muted: true }
            }
        )
        .is_err());
        assert!(apply_with(
            &mut f,
            ID,
            &Change {
                endpoint: String::new(),
                action: Action::Volume { percent: 101 }
            }
        )
        .is_err());
        assert!(f.calls.iter().all(|a| a[0] == "-f"));
    }
    #[test]
    fn a_successful_command_without_readback_is_not_success() {
        let mut f = fake();
        f.confirm = false;
        let endpoint = read_with(&mut f, ID).unwrap().outputs[0].id.clone();
        assert_eq!(
            apply_with(
                &mut f,
                ID,
                &Change {
                    endpoint,
                    action: Action::Mute { muted: true }
                }
            )
            .unwrap_err()
            .code,
            "unconfirmed"
        );
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn selected_output(id: &str, endpoint: &str) -> Result<Endpoint> {
    read_with(&mut Pactl, id)?
        .outputs
        .into_iter()
        .find(|e| e.id == endpoint && e.writable)
        .ok_or_else(|| AudioError::new("selection", "Output changed; select the headset again"))
}
