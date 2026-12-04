//! Logitech mice: ratbagd API 2 on Linux and native HID++ on Windows.
use crate::Result;
#[cfg(any(target_os="windows",test))]
#[path="mouse_native.rs"]
mod native;
#[cfg(target_os="windows")]
pub use native::{discovery,read,status,apply,diagnose};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};

/// Diagnostic metadata only: never raw profile bytes, macros or USB serials.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProtocolStep {
    pub device_index: u8,
    pub feature_id: Option<u16>,
    pub feature_index: u8,
    pub function: u8,
    pub elapsed_ms: u64,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MouseReadDiagnostics {
    pub stage: String,
    pub error: Option<String>,
    pub profile_count: Option<usize>,
    pub onboard_mode: Option<bool>,
    pub onboard_description: Option<serde_json::Value>,
    pub steps: Vec<ProtocolStep>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MouseIdentity {
    pub path: String,
    pub model: String,
    pub service_owner: String,
    pub connection: String,
}
impl MouseIdentity {
    pub fn key(&self) -> Result<String> {
        Ok(format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(self).map_err(|e| e.to_string())?)
        ))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseDevice {
    pub identity: MouseIdentity,
    pub name: String,
    pub model_id: String,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub transport: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseDiscovery {
    pub available: bool,
    pub present: bool,
    pub devices: Vec<MouseDevice>,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MouseMapping {
    pub action_type: u32,
    pub value: u32,
    pub events: Vec<[u32; 2]>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseButton {
    pub index: u32,
    pub action_types: Vec<u32>,
    pub mapping: MouseMapping,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseResolution {
    pub index: u32,
    pub dpi: [u32; 2],
    pub separate_axes: bool,
    pub allowed: Vec<u32>,
    pub active: bool,
    pub disabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseProfile {
    pub index: u32,
    pub name: String,
    pub active: bool,
    pub disabled: bool,
    pub dirty: bool,
    pub capabilities: Vec<u32>,
    pub report_rate: u32,
    pub report_rates: Vec<u32>,
    pub resolutions: Vec<MouseResolution>,
    pub buttons: Vec<MouseButton>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseState {
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub onboard_mode: Option<bool>,
    pub device: MouseDevice,
    pub profiles: Vec<MouseProfile>,
    #[serde(default)]
    pub battery: Option<MouseBattery>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MouseBattery {
    pub percentage: Option<u8>,
    pub status: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseStatus {
    pub device: MouseDevice,
    pub battery: Option<MouseBattery>,
}
#[cfg(any(target_os = "linux", test))]
fn normalized_serial(value: &str) -> Option<String> {
    let serial: String = value
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    (serial.len() >= 8 && serial.chars().any(|c| c != '0')).then_some(serial)
}
#[cfg(any(target_os = "linux", test))]
fn hid_serial(connection: &Path) -> Option<String> {
    fs::read_to_string(connection.join("uevent"))
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("HID_UNIQ=").and_then(normalized_serial))
}
#[cfg(any(target_os = "linux", test))]
fn battery_at(root: &Path, serial: Option<&str>) -> Option<MouseBattery> {
    let serial = serial.and_then(normalized_serial)?;
    let mut matches = Vec::new();
    for entry in fs::read_dir(root).ok()?.flatten() {
        if !entry
            .file_name()
            .to_string_lossy()
            .starts_with("hidpp_battery_")
        {
            continue;
        }
        let path = entry.path();
        if fs::read_to_string(path.join("online"))
            .ok()
            .is_some_and(|v| v.trim() == "0")
        {
            continue;
        }
        let candidate = fs::read_to_string(path.join("serial_number"))
            .ok()
            .and_then(|v| normalized_serial(&v))
            .or_else(|| hid_serial(&path.join("device")));
        if candidate.as_ref() != Some(&serial) {
            continue;
        }
        let percentage = fs::read_to_string(path.join("capacity"))
            .ok()
            .and_then(|v| v.trim().parse::<u8>().ok())
            .filter(|v| *v <= 100);
        let status = match fs::read_to_string(path.join("status"))
            .unwrap_or_default()
            .trim()
        {
            "Charging" => "charging",
            "Discharging" => "discharging",
            "Full" => "full",
            "Not charging" => "not_charging",
            _ => "unknown",
        }
        .to_string();
        matches.push(MouseBattery { percentage, status });
    }
    // Never borrow a different mouse's battery or choose between duplicate serials.
    if matches.len() == 1 {
        matches.pop()
    } else {
        None
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MouseChange {
    OnboardMode { enabled:bool },
    Dpi {
        profile: u32,
        resolution: u32,
        dpi: [u32; 2],
    },
    Rate {
        profile: u32,
        rate: u32,
    },
    Button {
        profile: u32,
        button: u32,
        mapping: MouseMapping,
    },
    ActiveProfile {
        profile: u32,
    },
    ActiveResolution {
        profile: u32,
        resolution: u32,
    },
    Enabled {
        profile: u32,
        enabled: bool,
    },
}
impl MouseChange {
    pub fn profile(&self) -> u32 {
        match self {
            Self::OnboardMode{..}=>0,
            Self::Dpi { profile, .. }
            | Self::Rate { profile, .. }
            | Self::Button { profile, .. }
            | Self::ActiveProfile { profile }
            | Self::ActiveResolution { profile, .. }
            | Self::Enabled { profile, .. } => *profile,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseRecovery {
    pub version: u8,
    pub before: MouseState,
    pub change: MouseChange,
    pub inverse: MouseChange,
}
pub struct MouseApplied {
    pub state: MouseState,
    pub inverse: MouseChange,
    pub backup: String,
}

// Exact identities from libratbag data/devices; capabilities come from D-Bus.
fn model_spec(model: &str) -> Option<(&'static str, &'static str)> {
    Some(match model {
        "usb:046d:c094:0" => ("logitech-superlight", "usb"),
        "usb:046d:4093:0" => ("logitech-superlight", "wireless"),
        "usb:046d:c086:0" => ("logitech-g903", "usb"),
        "usb:046d:4067:0" => ("logitech-g903", "wireless"),
        "usb:046d:c091:0" => ("logitech-g903-hero", "usb"),
        "usb:046d:4087:0" => ("logitech-g903-hero", "wireless"),
        _ => return None,
    })
}
fn inverse(state: &MouseState, change: &MouseChange, restoring: bool) -> Result<MouseChange> {
    if state.profiles.iter().any(|p| p.dirty) {
        return Err(
            "Mouse has pending changes from another client. Reload before continuing.".into(),
        );
    }
    if let MouseChange::OnboardMode{..}=change {
        return Ok(MouseChange::OnboardMode{enabled:state.onboard_mode.ok_or("Onboard mode is only available with the native HID++ backend")?});
    }
    let p = state
        .profiles
        .iter()
        .find(|p| p.index == change.profile())
        .ok_or("Mouse profile is unavailable.")?;
    if p.disabled
        && !matches!(change, MouseChange::Enabled { .. })
        && !(restoring && matches!(change, MouseChange::ActiveProfile { .. }))
    {
        return Err("Enable this mouse profile before changing its settings.".into());
    }
    Ok(match change {
        MouseChange::OnboardMode{..}=>unreachable!(),
        MouseChange::Dpi {
            resolution, dpi, ..
        } => {
            let r = p
                .resolutions
                .iter()
                .find(|r| r.index == *resolution)
                .ok_or("DPI level is unavailable.")?;
            if r.allowed.is_empty()
                || !dpi.iter().all(|v| r.allowed.contains(v))
                || (!r.separate_axes && dpi[0] != dpi[1])
            {
                return Err("Unsupported DPI value.".into());
            }
            MouseChange::Dpi {
                profile: p.index,
                resolution: *resolution,
                dpi: r.dpi,
            }
        }
        MouseChange::Rate { rate, .. } => {
            if !p.report_rates.contains(rate) {
                return Err("Unsupported polling rate.".into());
            }
            MouseChange::Rate {
                profile: p.index,
                rate: p.report_rate,
            }
        }
        MouseChange::Button {
            button, mapping, ..
        } => {
            let b = p
                .buttons
                .iter()
                .find(|b| b.index == *button)
                .ok_or("Mouse button is unavailable.")?;
            if *button == 0 {
                return Err("The primary mouse button is protected.".into());
            }
            if !b.action_types.contains(&mapping.action_type) && !(restoring&&mapping.action_type==99&&state.onboard_mode.is_some()) {
                return Err("This button does not support the selected action.".into());
            }
            let keeps_primary = p.buttons.iter().any(|candidate| {
                let next = if candidate.index == *button {
                    mapping
                } else {
                    &candidate.mapping
                };
                next.action_type == 1 && next.value == 1
            });
            if !keeps_primary {
                return Err("At least one primary click must remain available.".into());
            }
            match mapping.action_type {
                99 if restoring&&state.onboard_mode.is_some()&&mapping.events.is_empty()=>{},
                0 if mapping.value == 0 && mapping.events.is_empty() => {}
                1 if (1..=8).contains(&mapping.value) && mapping.events.is_empty() => {}
                2 if (0x40000001..=0x40000012).contains(&mapping.value)
                    && mapping.events.is_empty() => {}
                3 if (1..=767).contains(&mapping.value) && mapping.events.is_empty() => {}
                4 if mapping.value == 0
                    && !mapping.events.is_empty()
                    && mapping.events.len() <= 128 =>
                {
                    let mut held = std::collections::BTreeSet::new();
                    for [kind, value] in &mapping.events {
                        match kind {
                            1 if (1..=767).contains(value) => {
                                if !held.insert(*value) && !restoring {
                                    return Err("A macro key is already held.".into());
                                }
                            }
                            2 if (1..=767).contains(value) => {
                                if !held.remove(value) && !restoring {
                                    return Err(
                                        "A macro key was released without being held.".into()
                                    );
                                }
                            }
                            3 if *value <= 60000 => {}
                            _ => return Err("Invalid mouse macro event.".into()),
                        }
                    }
                    if !held.is_empty() && !restoring {
                        return Err("Every macro key must be released.".into());
                    }
                }
                _ => return Err("Unsupported mouse button action.".into()),
            }
            MouseChange::Button {
                profile: p.index,
                button: *button,
                mapping: b.mapping.clone(),
            }
        }
        MouseChange::ActiveProfile { .. } => MouseChange::ActiveProfile {
            profile: state
                .profiles
                .iter()
                .find(|p| p.active)
                .ok_or("No active mouse profile was reported.")?
                .index,
        },
        MouseChange::ActiveResolution { resolution, .. } => {
            let r = p
                .resolutions
                .iter()
                .find(|r| r.index == *resolution)
                .ok_or("DPI level is unavailable.")?;
            if r.disabled {
                return Err("This DPI level is disabled.".into());
            }
            MouseChange::ActiveResolution {
                profile: p.index,
                resolution: p
                    .resolutions
                    .iter()
                    .find(|r| r.active)
                    .ok_or("No active DPI level was reported.")?
                    .index,
            }
        }
        MouseChange::Enabled { enabled, .. } => {
            if !p.capabilities.contains(&102) {
                return Err("This mouse profile cannot be enabled or disabled.".into());
            }
            if !enabled
                && !restoring
                && (p.active || state.profiles.iter().filter(|p| !p.disabled).count() <= 1)
            {
                return Err("The active or last enabled mouse profile cannot be disabled.".into());
            }
            MouseChange::Enabled {
                profile: p.index,
                enabled: !p.disabled,
            }
        }
    })
}
// A clean Commit alone does not prove the service retained the requested value.
fn confirms_change(state: &MouseState, change: &MouseChange) -> bool {
    if let MouseChange::OnboardMode{enabled}=change {return state.onboard_mode==Some(*enabled);}
    let Some(p) = state.profiles.iter().find(|p| p.index == change.profile()) else {
        return false;
    };
    match change {
        MouseChange::OnboardMode{..}=>unreachable!(),
        MouseChange::Dpi {
            resolution, dpi, ..
        } => p
            .resolutions
            .iter()
            .any(|r| r.index == *resolution && r.dpi == *dpi),
        MouseChange::Rate { rate, .. } => p.report_rate == *rate,
        MouseChange::Button {
            button, mapping, ..
        } => p
            .buttons
            .iter()
            .any(|b| b.index == *button && b.mapping == *mapping),
        MouseChange::ActiveProfile { .. } => {
            p.active && state.profiles.iter().filter(|p| p.active).count() == 1
        }
        MouseChange::ActiveResolution { resolution, .. } => {
            p.resolutions
                .iter()
                .any(|r| r.index == *resolution && r.active)
                && p.resolutions.iter().filter(|r| r.active).count() == 1
        }
        MouseChange::Enabled { enabled, .. } => p.disabled != *enabled,
    }
}
fn backup(root: &Path, recovery: &MouseRecovery) -> Result<String> {
    let dir = root.join(recovery.before.device.identity.key()?);
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).map_err(|e| e.to_string())?;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let path = dir.join(format!("before-{timestamp}.json"));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut file, recovery).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use dbus::{
        arg::{RefArg, Variant},
        blocking::{stdintf::org_freedesktop_dbus::Properties, Connection, Proxy},
        Path as DPath,
    };
    use std::{
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        },
        time::{Duration, Instant},
    };
    const SERVICE: &str = "org.freedesktop.ratbag1";
    const MANAGER: &str = "org.freedesktop.ratbag1.Manager";
    const DEVICE: &str = "org.freedesktop.ratbag1.Device";
    const PROFILE: &str = "org.freedesktop.ratbag1.Profile";
    const RESOLUTION: &str = "org.freedesktop.ratbag1.Resolution";
    const BUTTON: &str = "org.freedesktop.ratbag1.Button";
    struct Client {
        conn: Connection,
        owner: String,
        hidraw_root: std::path::PathBuf,
        power_supply_root: std::path::PathBuf,
    }
    fn err(e: impl std::fmt::Display) -> String {
        format!("ratbagd: {e}")
    }
    fn get<T: for<'b> dbus::arg::Get<'b> + 'static>(
        proxy: &Proxy<'_, &Connection>,
        iface: &str,
        key: &str,
    ) -> Result<T> {
        proxy.get(iface, key).map_err(err)
    }
    impl Client {
        fn connect() -> Result<Self> {
            Self::with_connection(
                Connection::new_system().map_err(err)?,
                "/sys/class/hidraw".into(),
                "/sys/class/power_supply".into(),
            )
        }
        fn with_connection(
            conn: Connection,
            hidraw_root: std::path::PathBuf,
            power_supply_root: std::path::PathBuf,
        ) -> Result<Self> {
            // Manager access activates the local D-Bus service if necessary.
            let manager =
                conn.with_proxy(SERVICE, "/org/freedesktop/ratbag1", Duration::from_secs(5));
            let version: i32 = get(&manager, MANAGER, "APIVersion")?;
            if version != 2 {
                return Err(format!(
                    "Unsupported ratbagd API version {version}; ZeroKey supports version 2."
                ));
            }
            let (owner,): (String,) = conn
                .with_proxy(
                    "org.freedesktop.DBus",
                    "/org/freedesktop/DBus",
                    Duration::from_secs(5),
                )
                .method_call("org.freedesktop.DBus", "GetNameOwner", (SERVICE,))
                .map_err(err)?;
            Ok(Self {
                conn,
                owner,
                hidraw_root,
                power_supply_root,
            })
        }
        fn status(&self, identity: &MouseIdentity) -> Result<MouseStatus> {
            let device = self.validate(identity)?;
            let battery = battery_at(&self.power_supply_root, device.serial.as_deref());
            Ok(MouseStatus { device, battery })
        }
        fn apply(
            &self,
            identity: &MouseIdentity,
            change: MouseChange,
            root: &Path,
            restoring: bool,
        ) -> Result<MouseApplied> {
            let before = self.read(identity)?;
            let inverse = inverse(&before, &change, restoring)?;
            let backup = backup(
                root,
                &MouseRecovery {
                    version: 1,
                    before,
                    change: change.clone(),
                    inverse: inverse.clone(),
                },
            )?;
            self.stage(identity, &change)?;
            let state = self.commit(identity)?;
            if !confirms_change(&state, &change) {
                return Err(format!("ratbagd did not confirm the requested mouse setting. Reload before continuing. Recovery copy: {backup}"));
            }
            Ok(MouseApplied {
                state,
                inverse,
                backup,
            })
        }
        fn proxy<'a>(&'a self, path: &'a str) -> Proxy<'a, &'a Connection> {
            self.conn
                .with_proxy(self.owner.as_str(), path, Duration::from_secs(5))
        }
        fn devices(&self) -> Result<Vec<MouseDevice>> {
            let paths: Vec<DPath<'static>> =
                get(&self.proxy("/org/freedesktop/ratbag1"), MANAGER, "Devices")?;
            let mut devices = Vec::new();
            for path in paths {
                let proxy = self.proxy(&path);
                let model: String = get(&proxy, DEVICE, "Model")?;
                let Some((model_id, transport)) = model_spec(&model) else { continue; };
                let name: String = get(&proxy, DEVICE, "Name")?;
                // The kernel HID generation path changes when a device is replaced, even
                // when Linux reuses hidrawN. It is an additional connection guard.
                let node = path.rsplit('/').next().unwrap_or("");
                if !node.starts_with("hidraw") || !node[6..].chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                let connection = fs::canonicalize(self.hidraw_root.join(node).join("device"))
                    .map_err(err)?
                    .to_string_lossy()
                    .into_owned();
                let serial = hid_serial(Path::new(&connection));
                let transport = transport.to_string();
                devices.push(MouseDevice {
                    serial,
                    transport,
                    identity: MouseIdentity {
                        path: path.to_string(),
                        model,
                        service_owner: self.owner.clone(),
                        connection,
                    },
                    name,
                    model_id: model_id.into(),
                });
            }
            Ok(devices)
        }
        fn validate(&self, identity: &MouseIdentity) -> Result<MouseDevice> {
            self.devices()?
                .into_iter()
                .find(|d| d.identity == *identity)
                .ok_or_else(|| {
                    "The selected mouse disconnected or changed. Select it again in My devices."
                        .into()
                })
        }
        fn read(&self, identity: &MouseIdentity) -> Result<MouseState> {
            let device = self.validate(identity)?;
            let paths: Vec<DPath<'static>> = get(&self.proxy(&identity.path), DEVICE, "Profiles")?;
            let mut profiles = Vec::new();
            for path in paths {
                let proxy = self.proxy(&path);
                let rp: Vec<DPath<'static>> = get(&proxy, PROFILE, "Resolutions")?;
                let bp: Vec<DPath<'static>> = get(&proxy, PROFILE, "Buttons")?;
                let mut resolutions = Vec::new();
                for r in rp {
                    let rproxy = self.proxy(&r);
                    let value: Variant<Box<dyn RefArg>> = get(&rproxy, RESOLUTION, "Resolution")?;
                    let separate_axes = value.0.as_u64().is_none();
                    let dpi = if let Some(v) = value.0.as_u64() {
                        [v as u32; 2]
                    } else {
                        let values: Vec<u32> = value
                            .0
                            .as_iter()
                            .ok_or("Invalid DPI representation.")?
                            .filter_map(|v| v.as_u64().map(|v| v as u32))
                            .collect();
                        if values.len() != 2 {
                            return Err("Invalid DPI representation.".into());
                        }
                        [values[0], values[1]]
                    };
                    resolutions.push(MouseResolution {
                        index: get(&rproxy, RESOLUTION, "Index")?,
                        dpi,
                        separate_axes,
                        allowed: get(&rproxy, RESOLUTION, "Resolutions")?,
                        active: get(&rproxy, RESOLUTION, "IsActive")?,
                        disabled: get(&rproxy, RESOLUTION, "IsDisabled")?,
                    });
                }
                let mut buttons = Vec::new();
                for b in bp {
                    let bproxy = self.proxy(&b);
                    let (action_type, value): (u32, Variant<Box<dyn RefArg>>) =
                        get(&bproxy, BUTTON, "Mapping")?;
                    let mut mapping = MouseMapping {
                        action_type,
                        value: value.0.as_u64().unwrap_or(0) as u32,
                        events: Vec::new(),
                    };
                    if action_type == 4 {
                        for event in value
                            .0
                            .as_iter()
                            .ok_or("Invalid mouse macro representation.")?
                        {
                            let pair: Vec<u32> = event
                                .as_iter()
                                .ok_or("Invalid mouse macro event.")?
                                .filter_map(|v| v.as_u64().map(|v| v as u32))
                                .collect();
                            if pair.len() != 2 {
                                return Err("Invalid mouse macro event.".into());
                            }
                            mapping.events.push([pair[0], pair[1]]);
                        }
                    }
                    buttons.push(MouseButton {
                        index: get(&bproxy, BUTTON, "Index")?,
                        action_types: get(&bproxy, BUTTON, "ActionTypes")?,
                        mapping,
                    });
                }
                profiles.push(MouseProfile {
                    index: get(&proxy, PROFILE, "Index")?,
                    name: get(&proxy, PROFILE, "Name")?,
                    active: get(&proxy, PROFILE, "IsActive")?,
                    disabled: get(&proxy, PROFILE, "Disabled")?,
                    dirty: get(&proxy, PROFILE, "IsDirty")?,
                    capabilities: get(&proxy, PROFILE, "Capabilities")?,
                    report_rate: get(&proxy, PROFILE, "ReportRate")?,
                    report_rates: get(&proxy, PROFILE, "ReportRates")?,
                    resolutions,
                    buttons,
                });
            }
            let battery = battery_at(&self.power_supply_root, device.serial.as_deref());
            Ok(MouseState {
                onboard_mode:None,
                device,
                profiles,
                battery,
            })
        }
        fn profile_path(&self, identity: &MouseIdentity, index: u32) -> Result<String> {
            let paths: Vec<DPath<'static>> = get(&self.proxy(&identity.path), DEVICE, "Profiles")?;
            for path in paths {
                let n: u32 = get(&self.proxy(&path), PROFILE, "Index")?;
                if n == index {
                    return Ok(path.to_string());
                }
            }
            Err("Mouse profile is unavailable.".into())
        }
        fn child_path(&self, profile: &str, list: &str, iface: &str, index: u32) -> Result<String> {
            let paths: Vec<DPath<'static>> = get(&self.proxy(profile), PROFILE, list)?;
            for path in paths {
                let n: u32 = get(&self.proxy(&path), iface, "Index")?;
                if n == index {
                    return Ok(path.to_string());
                }
            }
            Err("Mouse setting is unavailable.".into())
        }
        fn stage(&self, identity: &MouseIdentity, change: &MouseChange) -> Result<()> {
            self.validate(identity)?;
            let path = self.profile_path(identity, change.profile())?;
            let proxy = self.proxy(&path);
            match change {
                MouseChange::OnboardMode{..}=>return Err("Use the native backend to change onboard mode".into()),
                MouseChange::Dpi {
                    resolution, dpi, ..
                } => {
                    let child = self.child_path(&path, "Resolutions", RESOLUTION, *resolution)?;
                    let rproxy = self.proxy(&child);
                    let current: Variant<Box<dyn RefArg>> = get(&rproxy, RESOLUTION, "Resolution")?;
                    if current.0.as_u64().is_some() {
                        rproxy
                            .set(RESOLUTION, "Resolution", Variant(dpi[0]))
                            .map_err(err)?;
                    } else {
                        rproxy
                            .set(RESOLUTION, "Resolution", Variant((dpi[0], dpi[1])))
                            .map_err(err)?;
                    }
                }
                MouseChange::Rate { rate, .. } => {
                    proxy.set(PROFILE, "ReportRate", *rate).map_err(err)?
                }
                MouseChange::Enabled { enabled, .. } => {
                    proxy.set(PROFILE, "Disabled", !enabled).map_err(err)?
                }
                MouseChange::ActiveProfile { .. } => {
                    let (code,): (u32,) =
                        proxy.method_call(PROFILE, "SetActive", ()).map_err(err)?;
                    if code != 0 {
                        return Err(format!("ratbagd rejected profile activation ({code})."));
                    }
                }
                MouseChange::ActiveResolution { resolution, .. } => {
                    let child = self.child_path(&path, "Resolutions", RESOLUTION, *resolution)?;
                    let (code,): (u32,) = self
                        .proxy(&child)
                        .method_call(RESOLUTION, "SetActive", ())
                        .map_err(err)?;
                    if code != 0 {
                        return Err(format!("ratbagd rejected DPI activation ({code})."));
                    }
                }
                MouseChange::Button {
                    button, mapping, ..
                } => {
                    let child = self.child_path(&path, "Buttons", BUTTON, *button)?;
                    let bproxy = self.proxy(&child);
                    if mapping.action_type == 4 {
                        let events: Vec<(u32, u32)> =
                            mapping.events.iter().map(|v| (v[0], v[1])).collect();
                        bproxy
                            .set(BUTTON, "Mapping", (4u32, Variant(events)))
                            .map_err(err)?;
                    } else {
                        bproxy
                            .set(
                                BUTTON,
                                "Mapping",
                                (mapping.action_type, Variant(mapping.value)),
                            )
                            .map_err(err)?;
                    }
                }
            }
            Ok(())
        }
        fn commit(&self, identity: &MouseIdentity) -> Result<MouseState> {
            let failure = Arc::new(AtomicBool::new(false));
            let flag = failure.clone();
            let rule = dbus::message::MatchRule::new_signal(DEVICE, "Resync")
                .with_sender(self.owner.clone())
                .with_path(identity.path.clone());
            self.conn
                .add_match::<(), _>(rule, move |_, _, _| {
                    flag.store(true, Ordering::SeqCst);
                    true
                })
                .map_err(err)?;
            let (code,): (u32,) = self
                .proxy(&identity.path)
                .method_call(DEVICE, "Commit", ())
                .map_err(err)?;
            if code != 0 {
                return Err(format!(
                    "ratbagd rejected the write ({code}); a recovery copy was saved."
                ));
            }
            let started = Instant::now();
            loop {
                self.conn.process(Duration::from_millis(100)).map_err(err)?;
                if failure.load(Ordering::SeqCst) {
                    return Err("ratbagd could not write the settings and resynchronized the mouse. A recovery copy was saved.".into());
                }
                if started.elapsed() >= Duration::from_secs(3) {
                    let state = self.read(identity)?;
                    if !state.profiles.iter().any(|p| p.dirty) {
                        return Ok(state);
                    }
                }
                if started.elapsed() > Duration::from_secs(15) {
                    return Err("Mouse write timed out. Reload settings before trying again; a recovery copy was saved.".into());
                }
            }
        }
    }
    pub fn discovery() -> MouseDiscovery {
        let present = hidapi::HidApi::new()
            .map(|api| {
                api.device_list().any(|d| {
                    d.vendor_id() == 0x046d && matches!(d.product_id(), 0xc094 | 0x4093 | 0xc547 | 0xc086 | 0x4067 | 0xc091 | 0x4087)
                })
            })
            .unwrap_or(false);
        match Client::connect().and_then(|c| c.devices()) {
            Ok(devices) => MouseDiscovery {
                available: true,
                present,
                devices,
                error: None,
            },
            Err(error) => MouseDiscovery {
                available: false,
                present,
                devices: Vec::new(),
                error: Some(error),
            },
        }
    }
    pub fn read(identity: &MouseIdentity) -> Result<MouseState> {
        Client::connect()?.read(identity)
    }
    pub fn status(identity: &MouseIdentity) -> Result<MouseStatus> {
        Client::connect()?.status(identity)
    }
    pub fn apply(
        identity: &MouseIdentity,
        change: MouseChange,
        root: &Path,
        restoring: bool,
    ) -> Result<MouseApplied> {
        Client::connect()?.apply(identity, change, root, restoring)
    }
    #[cfg(test)]
    mod integration {
        include!("mouse_integration_test.rs");
    }
}
#[cfg(target_os = "linux")]
pub use platform::{apply, discovery, read, status};
#[cfg(not(any(target_os = "linux",target_os="windows")))]
pub fn discovery() -> MouseDiscovery {
    MouseDiscovery {
        available: false,
        present: false,
        devices: Vec::new(),
        error: Some("Mouse configuration is currently supported on Linux only.".into()),
    }
}
#[cfg(not(any(target_os = "linux",target_os="windows")))]
pub fn status(_: &MouseIdentity) -> Result<MouseStatus> {
    Err("Mouse configuration is currently supported on Linux only.".into())
}
#[cfg(not(any(target_os = "linux",target_os="windows")))]
pub fn read(_: &MouseIdentity) -> Result<MouseState> {
    Err("Mouse configuration is currently supported on Linux only.".into())
}
#[cfg(not(any(target_os = "linux",target_os="windows")))]
pub fn apply(_: &MouseIdentity, _: MouseChange, _: &Path, _: bool) -> Result<MouseApplied> {
    Err("Mouse configuration is currently supported on Linux only.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> MouseState {
        MouseState {
            onboard_mode:None,
            battery: None,
            device: MouseDevice {
                serial: Some("6F1EFD01".into()),
                transport: "usb".into(),
                identity: MouseIdentity {
                    path: "/test".into(),
                    model: "usb:046d:c094:0".into(),
                    service_owner: ":1.1".into(),
                    connection: "/usb/1".into(),
                },
                name: "Superlight".into(),
                model_id: "logitech-superlight".into(),
            },
            profiles: vec![MouseProfile {
                index: 0,
                name: String::new(),
                active: true,
                disabled: false,
                dirty: false,
                capabilities: vec![102],
                report_rate: 1000,
                report_rates: vec![125, 250, 500, 1000],
                resolutions: vec![MouseResolution {
                    index: 0,
                    dpi: [800, 800],
                    separate_axes: false,
                    allowed: vec![400, 800, 1600],
                    active: true,
                    disabled: false,
                }],
                buttons: (0..5)
                    .map(|index| MouseButton {
                        index,
                        action_types: vec![0, 1, 2, 3, 4],
                        mapping: MouseMapping {
                            action_type: 1,
                            value: index + 1,
                            events: vec![],
                        },
                    })
                    .collect(),
            }],
        }
    }
    #[test]
    fn battery_is_matched_to_exact_serial_and_unknown_is_not_zero() {
        let root = std::env::temp_dir().join(format!(
            "zerokey-battery-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = root.join("hidpp_battery_0");
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("serial_number"), "6f-1e-fd-01").unwrap();
        fs::write(path.join("capacity"), "50").unwrap();
        fs::write(path.join("status"), "Charging").unwrap();
        assert_eq!(
            battery_at(&root, Some("6F1EFD01")).unwrap(),
            MouseBattery {
                percentage: Some(50),
                status: "charging".into()
            }
        );
        assert!(battery_at(&root, Some("11111111")).is_none());
        assert!(battery_at(&root, None).is_none());
        assert!(normalized_serial("00000000").is_none());
        fs::write(path.join("capacity"), "101").unwrap();
        assert_eq!(
            battery_at(&root, Some("6F1EFD01")).unwrap().percentage,
            None
        );
        fs::write(path.join("capacity"), "0").unwrap();
        assert_eq!(
            battery_at(&root, Some("6F1EFD01")).unwrap().percentage,
            Some(0)
        );
        let duplicate = root.join("hidpp_battery_1");
        fs::create_dir_all(&duplicate).unwrap();
        fs::write(duplicate.join("serial_number"), "6f-1e-fd-01").unwrap();
        assert!(battery_at(&root, Some("6F1EFD01")).is_none());
        fs::write(duplicate.join("online"), "0").unwrap();
        assert!(battery_at(&root, Some("6F1EFD01")).is_some());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn readback_must_confirm_each_requested_change() {
        let s = state();
        let matching = [
            MouseChange::Dpi {
                profile: 0,
                resolution: 0,
                dpi: [800, 800],
            },
            MouseChange::Rate {
                profile: 0,
                rate: 1000,
            },
            MouseChange::Button {
                profile: 0,
                button: 3,
                mapping: s.profiles[0].buttons[3].mapping.clone(),
            },
            MouseChange::ActiveProfile { profile: 0 },
            MouseChange::ActiveResolution {
                profile: 0,
                resolution: 0,
            },
            MouseChange::Enabled {
                profile: 0,
                enabled: true,
            },
        ];
        for change in matching {
            assert!(confirms_change(&s, &change));
        }
        let ignored = [
            MouseChange::Dpi {
                profile: 0,
                resolution: 0,
                dpi: [1600, 1600],
            },
            MouseChange::Rate {
                profile: 0,
                rate: 500,
            },
            MouseChange::Button {
                profile: 0,
                button: 3,
                mapping: MouseMapping {
                    action_type: 0,
                    value: 0,
                    events: vec![],
                },
            },
            MouseChange::ActiveProfile { profile: 1 },
            MouseChange::ActiveResolution {
                profile: 0,
                resolution: 1,
            },
            MouseChange::Enabled {
                profile: 0,
                enabled: false,
            },
        ];
        for change in ignored {
            assert!(!confirms_change(&s, &change));
        }
        let mut ambiguous = s.clone();
        let mut duplicate = ambiguous.profiles[0].clone();
        duplicate.index = 1;
        ambiguous.profiles.push(duplicate);
        assert!(!confirms_change(
            &ambiguous,
            &MouseChange::ActiveProfile { profile: 0 }
        ));
        let mut duplicate = ambiguous.profiles[0].resolutions[0].clone();
        duplicate.index = 1;
        ambiguous.profiles[0].resolutions.push(duplicate);
        assert!(!confirms_change(
            &ambiguous,
            &MouseChange::ActiveResolution {
                profile: 0,
                resolution: 0
            }
        ));
    }
    #[test]
    fn validates_real_capabilities_and_preserves_inverse() {
        let s = state();
        assert!(inverse(
            &s,
            &MouseChange::Rate {
                profile: 0,
                rate: 8000
            },
            false
        )
        .is_err());
        assert!(inverse(
            &s,
            &MouseChange::Dpi {
                profile: 0,
                resolution: 0,
                dpi: [1000, 1000]
            },
            false
        )
        .is_err());
        assert!(matches!(
            inverse(
                &s,
                &MouseChange::Dpi {
                    profile: 0,
                    resolution: 0,
                    dpi: [1600, 1600]
                },
                false
            )
            .unwrap(),
            MouseChange::Dpi {
                dpi: [800, 800],
                ..
            }
        ));
    }
    #[test]
    fn protects_primary_click_disabled_profiles_and_other_clients() {
        let mut s = state();
        assert!(inverse(
            &s,
            &MouseChange::Button {
                profile: 0,
                button: 0,
                mapping: MouseMapping {
                    action_type: 0,
                    value: 0,
                    events: vec![]
                }
            },
            false
        )
        .is_err());
        s.profiles[0].disabled = true;
        assert!(inverse(
            &s,
            &MouseChange::Rate {
                profile: 0,
                rate: 500
            },
            false
        )
        .is_err());
        s.profiles[0].dirty = true;
        assert!(inverse(
            &s,
            &MouseChange::Enabled {
                profile: 0,
                enabled: true
            },
            false
        )
        .is_err());
    }
    #[test]
    fn rejects_stuck_macro_keys_but_can_restore_an_existing_legacy_macro() {
        let s = state();
        let change = MouseChange::Button {
            profile: 0,
            button: 3,
            mapping: MouseMapping {
                action_type: 4,
                value: 0,
                events: vec![[1, 42]],
            },
        };
        assert!(inverse(&s, &change, false).is_err());
        assert!(inverse(&s, &change, true).is_ok());
        assert!(inverse(
            &s,
            &MouseChange::Button {
                profile: 0,
                button: 3,
                mapping: MouseMapping {
                    action_type: 4,
                    value: 0,
                    events: vec![[1, 42], [2, 42]]
                }
            },
            false
        )
        .is_ok());
    }
    #[test]
    fn protects_primary_click_in_a_left_handed_configuration() {
        let mut s = state();
        s.profiles[0].buttons[0].mapping.value = 2;
        s.profiles[0].buttons[1].mapping.value = 1;
        assert!(inverse(
            &s,
            &MouseChange::Button {
                profile: 0,
                button: 1,
                mapping: MouseMapping {
                    action_type: 0,
                    value: 0,
                    events: vec![]
                }
            },
            false
        )
        .is_err());
    }

    #[test]
    fn mouse_identity_includes_connection_and_service_generation() {
        let a = state().device.identity;
        let mut b = a.clone();
        b.connection = "/usb/2".into();
        assert_ne!(a.key().unwrap(), b.key().unwrap());
        b = a.clone();
        b.service_owner = ":1.2".into();
        assert_ne!(a.key().unwrap(), b.key().unwrap());
        assert!(model_spec("usb:046d:c099:0").is_none());
    }
}
