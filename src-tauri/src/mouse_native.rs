//! Native HID++ 2.0 backend used by Windows; protocol/transport tests run on any OS.
//! Independent implementation of wire formats documented by Logitech and
//! libratbag's 0x8100 implementation. Existing profile bytes are always preserved.
use super::*;
use std::collections::BTreeMap;

pub trait ReportIo {
    fn send(&self, report: &[u8]) -> Result<()>;
    fn receive(&self, report: &mut [u8], timeout_ms: i32) -> Result<usize>;
}
struct Hidpp<T> {
    io: T,
    index: u8,
    software: u8,
    timeout_ms: u64,
    features: BTreeMap<u16, u8>,
    diagnostic: Option<MouseReadDiagnostics>,
}
impl<T: ReportIo> Hidpp<T> {
    fn new(io: T, index: u8) -> Self {
        Self {
            io,
            index,
            software: 0,
            timeout_ms: 1200,
            features: BTreeMap::new(),
            diagnostic: None,
        }
    }
    fn request(&mut self, feature: u8, function: u8, params: &[u8]) -> Result<Vec<u8>> {
        let started = std::time::Instant::now();
        let feature_id = if feature == 0 {
            Some(0)
        } else {
            self.features
                .iter()
                .find(|(_, index)| **index == feature)
                .map(|(id, _)| *id)
        };
        let result = self.exchange(feature, function, params);
        if let Some(diagnostic) = &mut self.diagnostic {
            if diagnostic.steps.len() < 256 {
                diagnostic.steps.push(ProtocolStep {
                    device_index: self.index,
                    feature_id,
                    feature_index: feature,
                    function,
                    elapsed_ms: started.elapsed().as_millis() as u64,
                    error: result.as_ref().err().cloned(),
                });
            }
        }
        result
    }
    fn exchange(&mut self, feature: u8, function: u8, params: &[u8]) -> Result<Vec<u8>> {
        if params.len() > 16 || function & 15 != 0 {
            return Err("Invalid HID++ request".into());
        }
        self.software = self.software % 15 + 1;
        let mut report = [0; 20];
        report[..4].copy_from_slice(&[0x11, self.index, feature, function | self.software]);
        report[4..4 + params.len()].copy_from_slice(params);
        self.io.send(&report)?;
        let start = std::time::Instant::now();
        for _ in 0..128 {
            if start.elapsed() > std::time::Duration::from_millis(self.timeout_ms) {
                break;
            }
            let mut reply = [0; 64];
            let n = self.io.receive(&mut reply, 30)?;
            if n < 7 || reply[1] != self.index || !matches!(reply[0], 0x10 | 0x11) {
                continue;
            }
            if matches!(reply[2], 0xff | 0x8f) && reply[3] == feature && reply[4] == report[3] {
                return Err(format!(
                    "HID++ rejected feature {feature:02x}, function {function:02x}: error {}",
                    reply[5]
                ));
            }
            if reply[2] == feature && reply[3] == report[3] {
                let len = if reply[0] == 0x10 { 7 } else { 20 };
                if n < len {
                    return Err("Incomplete HID++ response".into());
                }
                return Ok(reply[4..len].to_vec());
            }
        }
        Err("HID++ response timed out. Wake the mouse and close G HUB or other configuration programs.".into())
    }
    fn feature(&mut self, id: u16) -> Result<u8> {
        if let Some(value) = self.features.get(&id) {
            return Ok(*value);
        }
        let p = self.request(0, 0, &id.to_be_bytes())?;
        self.features.insert(id, p[0]);
        Ok(p[0])
    }
    fn call(&mut self, id: u16, function: u8, params: &[u8]) -> Result<Vec<u8>> {
        let feature = self.feature(id)?;
        if feature == 0 {
            return Err(format!("HID++ feature {id:04x} is unavailable"));
        }
        self.request(feature, function, params)
    }
    fn ping(&mut self) -> Result<()> {
        let nonce = 0x5a;
        let p = self.request(0, 0x10, &[0, 0, nonce])?;
        if p[0] < 2 || p[2] != nonce {
            return Err("Not a matching HID++ 2.0 device".into());
        }
        Ok(())
    }
    fn sector(&mut self, address: u16, size: usize) -> Result<Vec<u8>> {
        if !(254..=256).contains(&size) {
            return Err("Unsupported profile sector size".into());
        }
        let mut data = vec![0; size];
        let mut offset = 0;
        loop {
            let position = offset.min(size - 16);
            let p = self.call(
                0x8100,
                0x50,
                &[
                    (address >> 8) as u8,
                    address as u8,
                    (position >> 8) as u8,
                    position as u8,
                ],
            )?;
            if p.len() != 16 {
                return Err("Incomplete profile sector".into());
            }
            data[position..position + 16].copy_from_slice(&p);
            if position + 16 == size {
                break;
            }
            offset += 16;
        }
        Ok(data)
    }
    fn write_sector(&mut self, address: u16, expected: &[u8], mut desired: Vec<u8>) -> Result<()> {
        if address > 255 || desired.len() != expected.len() || !(254..=256).contains(&desired.len())
        {
            return Err("Invalid writable profile sector".into());
        }
        if self.sector(address, expected.len())? != expected {
            return Err("Mouse settings changed in another program. Reload before writing.".into());
        }
        set_crc(&mut desired);
        let size = desired.len();
        self.call(
            0x8100,
            0x60,
            &[
                (address >> 8) as u8,
                address as u8,
                0,
                0,
                (size >> 8) as u8,
                size as u8,
            ],
        )?;
        for bytes in desired.chunks(16) {
            self.call(0x8100, 0x70, bytes)?;
        }
        self.call(0x8100, 0x80, &[])?;
        if self.sector(address, size)? != desired {
            return Err(
                "The mouse did not confirm the written sector. The recovery copy was retained."
                    .into(),
            );
        }
        Ok(())
    }
    fn battery(&mut self) -> Option<MouseBattery> {
        if let Ok(p) = self.call(0x1004, 0x10, &[]) {
            return Some(MouseBattery {
                percentage: (p[0] <= 100).then_some(p[0]),
                status: charge_status(p[2]).into(),
            });
        }
        if let Ok(p) = self.call(0x1000, 0, &[]) {
            return Some(MouseBattery {
                percentage: (p[0] > 0 && p[0] <= 100).then_some(p[0]),
                status: charge_status(p[2]).into(),
            });
        }
        None
    }
}
fn charge_status(code: u8) -> &'static str {
    match code {
        0 => "discharging",
        1 | 2 | 4 => "charging",
        3 => "full",
        _ => "unknown",
    }
}
fn set_crc(bytes: &mut [u8]) {
    let end = bytes.len() - 2;
    let crc = crate::gk6x_crc16(&bytes[..end]);
    bytes[end..].copy_from_slice(&crc.to_be_bytes());
}
fn check_crc(bytes: &[u8]) -> Result<()> {
    let n = bytes.len();
    if n < 2
        || crate::gk6x_crc16(&bytes[..n - 2]) != u16::from_be_bytes([bytes[n - 2], bytes[n - 1]])
    {
        return Err("Mouse profile CRC does not match; no configuration was written.".into());
    }
    Ok(())
}
#[derive(Clone)]
struct RawProfile {
    address: u16,
    bytes: Vec<u8>,
}
struct Snapshot {
    state: MouseState,
    directory: Vec<u8>,
    profiles: Vec<RawProfile>,
}
fn dpi_values(bytes: &[u8]) -> Result<Vec<u32>> {
    if bytes.len() < 3 || bytes[0] != 0 {
        return Err("Invalid sensor DPI description".into());
    }
    let mut values = Vec::new();
    let mut step = None;
    for pair in bytes[1..].chunks_exact(2) {
        let n = u16::from_be_bytes([pair[0], pair[1]]);
        if n == 0 {
            break;
        }
        if n > 0xe000 {
            step = Some(n - 0xe000);
        } else {
            values.push(u32::from(n));
        }
    }
    if let Some(step) = step {
        if values.len() != 2 || values[0] > values[1] || step == 0 || values[1] > 65535 {
            return Err("Invalid DPI range".into());
        }
        return Ok((values[0]..=values[1]).step_by(step as usize).collect());
    }
    values.sort_unstable();
    values.dedup();
    Ok(values)
}
// USB HID to Linux input-event codes used by the existing UI contract.
const KEY_PAIRS: &[(u16, u16)] = &[
    (4, 30),
    (5, 48),
    (6, 46),
    (7, 32),
    (8, 18),
    (9, 33),
    (10, 34),
    (11, 35),
    (12, 23),
    (13, 36),
    (14, 37),
    (15, 38),
    (16, 50),
    (17, 49),
    (18, 24),
    (19, 25),
    (20, 16),
    (21, 19),
    (22, 31),
    (23, 20),
    (24, 22),
    (25, 47),
    (26, 17),
    (27, 45),
    (28, 21),
    (29, 44),
    (40, 28),
    (41, 1),
    (44, 57),
    (58, 59),
    (59, 60),
    (60, 61),
    (61, 62),
    (62, 63),
    (63, 64),
    (64, 65),
    (65, 66),
    (66, 67),
    (67, 68),
    (68, 87),
    (69, 88),
];
const MEDIA_PAIRS: &[(u16, u16)] = &[
    (0xcd, 164),
    (0xb5, 163),
    (0xb6, 165),
    (0xe9, 115),
    (0xea, 114),
    (0xe2, 113),
];
const MODIFIERS: [u32; 8] = [29, 42, 56, 125, 97, 54, 100, 126];
fn mapped_key(table: &[(u16, u16)], value: u32, to_hid: bool) -> Option<u16> {
    table.iter().find_map(|(hid, key)| {
        if value == u32::from(if to_hid { *key } else { *hid }) {
            Some(if to_hid { *hid } else { *key })
        } else {
            None
        }
    })
}
fn decode_mapping(bytes: [u8; 4]) -> MouseMapping {
    let raw = || MouseMapping {
        action_type: 99,
        value: u32::from_be_bytes(bytes),
        events: vec![],
    };
    let mapping = |action_type, value| MouseMapping {
        action_type,
        value,
        events: vec![],
    };
    match bytes {
        [0xff, _, _, _] | [0x80, 0, _, _] => mapping(0, 0),
        [0x80, 1, hi, lo] => {
            let mask = u16::from_be_bytes([hi, lo]);
            if mask.count_ones() == 1 && mask <= 128 {
                mapping(1, mask.trailing_zeros() + 1)
            } else {
                raw()
            }
        }
        [0x80, 2, mods, key] => {
            let Some(key) = mapped_key(KEY_PAIRS, u32::from(key), false) else {
                return raw();
            };
            if mods == 0 {
                return mapping(3, u32::from(key));
            }
            let mut held: Vec<u32> = MODIFIERS
                .iter()
                .enumerate()
                .filter(|(i, _)| mods & (1 << i) != 0)
                .map(|(_, c)| *c)
                .collect();
            held.push(u32::from(key));
            MouseMapping {
                action_type: 4,
                value: 0,
                events: held
                    .iter()
                    .map(|c| [1, *c])
                    .chain(std::iter::once([3, 50]))
                    .chain(held.iter().rev().map(|c| [2, *c]))
                    .collect(),
            }
        }
        [0x80, 3, hi, lo] => {
            mapped_key(MEDIA_PAIRS, u32::from(u16::from_be_bytes([hi, lo])), false)
                .map(|v| mapping(3, u32::from(v)))
                .unwrap_or_else(raw)
        }
        _ => raw(), // Preserve macros, special functions and unsupported keys byte-for-byte.
    }
}
fn encode_mapping(mapping: &MouseMapping, restoring: bool) -> Result<[u8; 4]> {
    match mapping.action_type {
        0 => Ok([0x80, 0, 0xff, 0xff]),
        1 if (1..=8).contains(&mapping.value) => {
            let b = (1u16 << (mapping.value - 1)).to_be_bytes();
            Ok([0x80, 1, b[0], b[1]])
        }
        3 => {
            if let Some(key) = mapped_key(KEY_PAIRS, mapping.value, true) {
                return Ok([0x80, 2, 0, key as u8]);
            }
            if let Some(key) = mapped_key(MEDIA_PAIRS, mapping.value, true) {
                let p = key.to_be_bytes();
                return Ok([0x80, 3, p[0], p[1]]);
            }
            Err("Unsupported native keyboard key".into())
        }
        4 => {
            let held: Vec<u32> = mapping
                .events
                .iter()
                .take_while(|e| e[0] == 1)
                .map(|e| e[1])
                .collect();
            if held.is_empty() {
                return Err(
                    "Only a key with optional modifiers is supported in an onboard shortcut".into(),
                );
            }
            let mut expected: Vec<[u32; 2]> = held.iter().map(|c| [1, *c]).collect();
            expected.push([3, 50]);
            expected.extend(held.iter().rev().map(|c| [2, *c]));
            if mapping.events != expected {
                return Err(
                    "Only balanced keyboard shortcuts are supported; native macros are preserved."
                        .into(),
                );
            }
            let mut mods = 0;
            let mut key = None;
            for code in held {
                if let Some(i) = MODIFIERS.iter().position(|v| *v == code) {
                    mods |= 1 << i;
                } else if key.is_none() {
                    key = mapped_key(KEY_PAIRS, code, true);
                } else {
                    return Err("Onboard shortcuts accept only one non-modifier key".into());
                }
            }
            Ok([
                0x80,
                2,
                mods,
                key.ok_or("Shortcut needs a supported key")? as u8,
            ])
        }
        99 if restoring && mapping.events.is_empty() => Ok(mapping.value.to_be_bytes()),
        _ => Err("Unsupported onboard button mapping".into()),
    }
}
impl<T: ReportIo> Hidpp<T> {
    fn read_diagnostics(&mut self, device: MouseDevice) -> MouseReadDiagnostics {
        self.diagnostic = Some(MouseReadDiagnostics {
            stage: "read".into(),
            ..Default::default()
        });
        let result = self.snapshot(device);
        let mut diagnostic = self.diagnostic.take().unwrap_or_default();
        match result {
            Ok(snapshot) => {
                diagnostic.stage = "complete".into();
                diagnostic.profile_count = Some(snapshot.state.profiles.len());
                diagnostic.onboard_mode = snapshot.state.onboard_mode;
            }
            Err(error) => diagnostic.error = Some(error),
        }
        diagnostic
    }
    fn snapshot(&mut self, device: MouseDevice) -> Result<Snapshot> {
        let description = self.call(0x8100, 0, &[])?;
        if let Some(diagnostic) = &mut self.diagnostic {
            diagnostic.stage = "profile_description".into();
            if description.len() >= 9 {
                diagnostic.onboard_description = Some(
                    serde_json::json!({"memory_model":description[0],"profile_format":description[1],"macro_format":description[2],"profile_count":description[3],"button_count":description[5],"sector_count":description[6],"sector_size":u16::from_be_bytes([description[7],description[8]])}),
                );
            }
        }
        if description.len() < 10
            || description[0] != 1
            || !matches!(description[1], 1 | 2 | 3 | 5)
            || description[2] != 1
            || !(1..=5).contains(&description[3])
            || !(1..=16).contains(&description[5])
        {
            return Err("Unsupported onboard memory layout; no configuration was changed.".into());
        }
        let size = u16::from_be_bytes([description[7], description[8]]) as usize;
        let sectors = description[6];
        let count = description[3] as usize;
        let mode = self.call(0x8100, 0x20, &[])?[0];
        if !matches!(mode, 1 | 2) {
            return Err("Unknown onboard memory mode".into());
        }
        let (active, current_dpi) = if mode == 1 {
            let current = self.call(0x8100, 0x40, &[])?;
            if current.len() < 2 {
                return Err("Invalid current profile".into());
            }
            (
                u16::from_be_bytes([current[0], current[1]]),
                self.call(0x8100, 0xb0, &[])?[0],
            )
        } else {
            (0, 0)
        };
        if mode == 1 && (active == 0 || active > count as u16 || current_dpi > 4) {
            return Err("Mouse reported an invalid active profile or DPI level. Reconnect it and close other configuration programs.".into());
        }
        if let Some(diagnostic) = &mut self.diagnostic {
            diagnostic.stage = "profile_directory".into();
            diagnostic.onboard_mode = Some(mode == 1);
        }
        let directory = self.sector(0, size)?;
        check_crc(&directory).map_err(|e|format!("{e} Onboard memory must contain initialized profiles; use G HUB to initialize onboard memory first."))?;
        if let Some(diagnostic) = &mut self.diagnostic {
            diagnostic.stage = "profile_capabilities".into();
        }
        let rates = if self.feature(0x8060)? != 0 {
            let mask = self.call(0x8060, 0, &[])?[0];
            (1u8..=8)
                .filter(|ms| mask & (1 << (*ms - 1)) != 0)
                .map(|ms| 1000 / u32::from(ms))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let allowed = if self.feature(0x2201)? != 0 {
            dpi_values(&self.call(0x2201, 0x10, &[0])?)?
        } else {
            Vec::new()
        };
        let mut profiles = Vec::new();
        let mut raw = Vec::new();
        let mut addresses = std::collections::BTreeSet::new();
        if let Some(diagnostic) = &mut self.diagnostic {
            diagnostic.stage = "profiles".into();
        }
        for i in 0..count {
            let entry = &directory[i * 4..i * 4 + 4];
            let address = u16::from_be_bytes([entry[0], entry[1]]);
            if address == 0xffff {
                break;
            }
            if address != (i + 1) as u16
                || address >= u16::from(sectors)
                || !addresses.insert(address)
                || entry[2] > 1
            {
                return Err("Invalid onboard profile directory".into());
            }
            let bytes = self.sector(address, size)?;
            check_crc(&bytes)?;
            if !(1..=8).contains(&bytes[0]) || bytes[1] > 4 {
                return Err("Invalid onboard profile settings".into());
            }
            let is_active = mode == 1 && active == address;
            let resolutions = (0..5)
                .map(|r| {
                    let dpi = u16::from_le_bytes([bytes[3 + r * 2], bytes[4 + r * 2]]) as u32;
                    MouseResolution {
                        index: r as u32,
                        dpi: [dpi, dpi],
                        separate_axes: false,
                        allowed: allowed.clone(),
                        active: if is_active {
                            current_dpi as usize == r
                        } else {
                            bytes[1] as usize == r
                        },
                        disabled: dpi == 0 || dpi == 65535,
                    }
                })
                .collect();
            let buttons = (0..description[5] as usize)
                .map(|j| MouseButton {
                    index: j as u32,
                    action_types: vec![0, 1, 3, 4],
                    mapping: decode_mapping(bytes[32 + j * 4..36 + j * 4].try_into().unwrap()),
                })
                .collect();
            let utf16: Vec<u16> = bytes[160..208]
                .chunks_exact(2)
                .map(|b| u16::from_le_bytes([b[0], b[1]]))
                .take_while(|c| *c != 0 && *c != 0xffff)
                .collect();
            profiles.push(MouseProfile {
                index: i as u32,
                name: String::from_utf16_lossy(&utf16),
                active: is_active,
                disabled: entry[2] == 0,
                dirty: false,
                capabilities: vec![102],
                report_rate: 1000 / u32::from(bytes[0]),
                report_rates: rates.clone(),
                resolutions,
                buttons,
            });
            raw.push(RawProfile { address, bytes });
        }
        if profiles.is_empty() {
            return Err("No readable onboard profiles were reported".into());
        }
        if mode == 1 && profiles.iter().filter(|p| p.active).count() != 1 {
            return Err("The active onboard profile is absent from the directory".into());
        }
        Ok(Snapshot {
            state: MouseState {
                device,
                profiles,
                battery: self.battery(),
                onboard_mode: Some(mode == 1),
            },
            directory,
            profiles: raw,
        })
    }
    fn apply(
        &mut self,
        device: MouseDevice,
        change: MouseChange,
        root: &Path,
        restoring: bool,
    ) -> Result<MouseApplied> {
        let before = self.snapshot(device.clone())?;
        if !matches!(change, MouseChange::OnboardMode { .. })
            && before.state.onboard_mode != Some(true)
        {
            return Err("Enable onboard memory before changing native mouse settings.".into());
        }
        let undo = inverse(&before.state, &change, restoring)?;
        let backup_path = backup(
            root,
            &MouseRecovery {
                version: 1,
                before: before.state.clone(),
                change: change.clone(),
                inverse: undo.clone(),
            },
        )?;
        // Exact sectors preserve unknown actions, G-shift, lighting and reserved bytes.
        let raw_path = std::path::PathBuf::from(&backup_path).with_extension("hidpp.json");
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&raw_path).map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut file,&serde_json::json!({"identity":device.identity,"directory":before.directory,"sectors":before.profiles.iter().map(|p|serde_json::json!({"address":p.address,"bytes":p.bytes})).collect::<Vec<_>>()})).map_err(|e|e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        if self.call(0x8100, 0x20, &[])?[0]
            != if before.state.onboard_mode == Some(true) {
                1
            } else {
                2
            }
        {
            return Err(
                "Mouse configuration mode changed in another program; reload before writing."
                    .into(),
            );
        }
        let index = change.profile() as usize;
        if let MouseChange::OnboardMode { enabled } = change {
            self.call(0x8100, 0x10, &[if enabled { 1 } else { 2 }])?;
        } else {
            let raw = before.profiles.get(index).ok_or("Profile disappeared")?;
            match &change {
                MouseChange::ActiveProfile { .. } => {
                    self.call(0x8100, 0x30, &raw.address.to_be_bytes())?;
                }
                MouseChange::ActiveResolution { resolution, .. }
                    if before.state.profiles[index].active =>
                {
                    self.call(0x8100, 0xc0, &[*resolution as u8])?;
                }
                MouseChange::Enabled { enabled, .. } => {
                    let mut bytes = before.directory.clone();
                    bytes[index * 4 + 2] = u8::from(*enabled);
                    self.write_sector(0, &before.directory, bytes)?;
                }
                _ => {
                    let mut bytes = raw.bytes.clone();
                    match &change {
                        MouseChange::Dpi {
                            resolution, dpi, ..
                        } => {
                            let off = 3 + *resolution as usize * 2;
                            bytes[off..off + 2].copy_from_slice(&(dpi[0] as u16).to_le_bytes());
                        }
                        MouseChange::Rate { rate, .. } => bytes[0] = (1000 / rate) as u8,
                        MouseChange::Button {
                            button, mapping, ..
                        } => {
                            let off = 32 + *button as usize * 4;
                            bytes[off..off + 4]
                                .copy_from_slice(&encode_mapping(mapping, restoring)?);
                        }
                        MouseChange::ActiveResolution { resolution, .. } => {
                            bytes[1] = *resolution as u8
                        }
                        _ => return Err("Unsupported native change".into()),
                    }
                    self.write_sector(raw.address, &raw.bytes, bytes)?;
                    if before.state.profiles[index].active {
                        // Reload the same profile so updated flash settings take effect.
                        let selected = before.state.profiles[index]
                            .resolutions
                            .iter()
                            .find(|r| r.active)
                            .map(|r| r.index)
                            .ok_or("No active DPI level")?;
                        self.call(0x8100, 0x30, &raw.address.to_be_bytes())?;
                        self.call(0x8100, 0xc0, &[selected as u8])?;
                    }
                }
            }
        }
        let state = self.snapshot(device)?.state;
        let confirmed = if let MouseChange::Button {
            profile,
            button,
            mapping,
        } = &change
        {
            state
                .profiles
                .iter()
                .find(|p| p.index == *profile)
                .and_then(|p| p.buttons.iter().find(|b| b.index == *button))
                .is_some_and(|b| {
                    encode_mapping(&b.mapping, true).ok() == encode_mapping(mapping, true).ok()
                })
        } else {
            confirms_change(&state, &change)
        };
        if !confirmed {
            return Err(format!(
                "Mouse readback did not confirm the change. Recovery: {backup_path}"
            ));
        }
        Ok(MouseApplied {
            state,
            inverse: undo,
            backup: backup_path,
        })
    }
}

fn native_endpoint(vid: u16, page: u16, usage: u16) -> bool {
    vid == 0x046d && page == 0xff00 && usage == 2
}
fn identify_unit(physical_pid: u16, index: u8, ids: &[u8]) -> Result<(String, String, String)> {
    if ids.len() < 13 {
        return Err("Incomplete HID++ unit identity".into());
    }
    let unit = ids[1..5]
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<String>();
    if unit == "00000000" || unit == "FFFFFFFF" {
        return Err("Mouse does not report an individual unit identity".into());
    }
    let candidates = if index == 0xff {
        vec![physical_pid]
    } else {
        ids[7..13]
            .chunks_exact(2)
            .map(|p| u16::from_be_bytes([p[0], p[1]]))
            .collect()
    };
    for pid in candidates {
        let model = format!("usb:046d:{pid:04x}:0");
        if let Some((model_id, _)) = model_spec(&model) {
            return Ok((model, model_id.into(), unit));
        }
    }
    Err("Receiver slot is not a supported Logitech mouse".into())
}

#[cfg(target_os = "windows")]
mod windows {
    use super::*;
    use hidapi::{DeviceInfo, HidApi, HidDevice};
    use std::sync::OnceLock;
    static IO_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[derive(Serialize, Deserialize)]
    struct ConnectionKey {
        container: String,
        index: u8,
        unit: String,
    }
    struct WindowsIo {
        long: HidDevice,
        short: Option<HidDevice>,
    }
    impl ReportIo for WindowsIo {
        fn send(&self, report: &[u8]) -> Result<()> {
            crate::logitech::windows_write(&self.long, report)
        }
        fn receive(&self, report: &mut [u8], timeout_ms: i32) -> Result<usize> {
            let n = self
                .long
                .read_timeout(report, timeout_ms / 2)
                .map_err(|e| e.to_string())?;
            if n > 0 {
                return Ok(n);
            }
            if let Some(short) = &self.short {
                return short
                    .read_timeout(report, timeout_ms / 2)
                    .map_err(|e| e.to_string());
            }
            Ok(0)
        }
    }
    fn session() -> &'static str {
        static ID: OnceLock<String> = OnceLock::new();
        ID.get_or_init(|| {
            format!(
                "hidpp-native-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            )
        })
    }
    fn endpoint(info: &DeviceInfo) -> bool {
        native_endpoint(info.vendor_id(), info.usage_page(), info.usage())
    }
    fn io(api: &HidApi, info: &DeviceInfo) -> Result<(WindowsIo, String)> {
        let long = info.open_device(api).map_err(|e| e.to_string())?;
        let container = crate::logitech::container_key(&long)?;
        let mut short = None;
        for other in api.device_list().filter(|d| {
            d.vendor_id() == info.vendor_id()
                && d.product_id() == info.product_id()
                && d.interface_number() == info.interface_number()
                && d.usage_page() == 0xff00
                && d.usage() == 1
        }) {
            if let Ok(device) = other.open_device(api) {
                if crate::logitech::container_key(&device)? == container {
                    if short.is_some() {
                        return Err("Ambiguous HID++ short-report collection".into());
                    }
                    short = Some(device);
                }
            }
        }
        Ok((WindowsIo { long, short }, container))
    }
    fn identity<T: ReportIo>(
        hid: &mut Hidpp<T>,
        physical_pid: u16,
    ) -> Result<(String, String, String)> {
        hid.ping()?;
        let ids = hid.call(3, 0, &[])?;
        identify_unit(physical_pid, hid.index, &ids)
    }
    fn model_name(id: &str) -> &'static str {
        match id {
            "logitech-g903" => "Logitech G903",
            "logitech-g903-hero" => "Logitech G903 HERO",
            _ => "Logitech G PRO X SUPERLIGHT",
        }
    }
    fn open(identity_value: &MouseIdentity) -> Result<(Hidpp<WindowsIo>, MouseDevice)> {
        if identity_value.service_owner != session() {
            return Err("Mouse belongs to a previous ZeroKey session; select it again.".into());
        }
        let key: ConnectionKey = serde_json::from_str(&identity_value.connection)
            .map_err(|_| "Invalid native mouse identity")?;
        let api = HidApi::new().map_err(|e| e.to_string())?;
        let info = api
            .device_list()
            .find(|d| endpoint(d) && d.path().to_string_lossy() == identity_value.path)
            .ok_or("The selected HID++ device disconnected")?;
        let (io, container) = io(&api, info)?;
        if container != key.container {
            return Err("The HID++ container changed; select the mouse again".into());
        }
        let mut hid = Hidpp::new(io, key.index);
        let (model, model_id, unit) = identity(&mut hid, info.product_id())?;
        if model != identity_value.model || unit != key.unit {
            return Err("The mouse in this USB connection was replaced".into());
        }
        let device = MouseDevice {
            identity: identity_value.clone(),
            name: model_name(&model_id).into(),
            model_id,
            serial: Some(unit),
            transport: if key.index == 0xff { "usb" } else { "wireless" }.into(),
        };
        Ok((hid, device))
    }
    pub fn discovery() -> MouseDiscovery {
        let _guard = match IO_LOCK.lock() {
            Ok(g) => g,
            Err(_) => {
                return MouseDiscovery {
                    available: false,
                    present: false,
                    devices: vec![],
                    error: Some("HID++ access lock failed".into()),
                }
            }
        };
        let api = match HidApi::new() {
            Ok(api) => api,
            Err(error) => {
                return MouseDiscovery {
                    available: false,
                    present: false,
                    devices: vec![],
                    error: Some(format!("HID++ Windows: {error}")),
                }
            }
        };
        let mut devices = Vec::new();
        let mut errors = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        let mut present = false;
        for info in api.device_list().filter(|d| endpoint(d)) {
            let direct = model_spec(&format!("usb:046d:{:04x}:0", info.product_id())).is_some();
            present |= direct;
            let (io, container) = match io(&api, info) {
                Ok(value) => value,
                Err(error) => {
                    if direct {
                        errors.push(error);
                    }
                    continue;
                }
            };
            if !seen.insert((container.clone(), info.interface_number())) {
                continue;
            }
            let indices = if direct {
                vec![0xff]
            } else {
                (1..=6).collect()
            };
            let mut hid = Hidpp::new(io, 0xff);
            for index in indices {
                hid.index = index;
                hid.features.clear();
                hid.timeout_ms = 120;
                match identity(&mut hid, info.product_id()) {
                    Ok((model, model_id, unit)) => {
                        let connection = serde_json::to_string(&ConnectionKey {
                            container: container.clone(),
                            index,
                            unit: unit.clone(),
                        })
                        .unwrap();
                        devices.push(MouseDevice {
                            identity: MouseIdentity {
                                path: info.path().to_string_lossy().into_owned(),
                                model,
                                service_owner: session().into(),
                                connection,
                            },
                            name: model_name(&model_id).into(),
                            model_id,
                            serial: Some(unit),
                            transport: if direct { "usb" } else { "wireless" }.into(),
                        });
                    }
                    Err(error) => {
                        if direct {
                            errors.push(error);
                        }
                    }
                }
            }
        }
        present |= !devices.is_empty();
        MouseDiscovery {
            available: true,
            present,
            devices,
            error: (!errors.is_empty()).then(|| errors.join("; ")),
        }
    }
    pub fn read(identity: &MouseIdentity) -> Result<MouseState> {
        let _guard = IO_LOCK.lock().map_err(|_| "HID++ access lock failed")?;
        let (mut hid, device) = open(identity)?;
        Ok(hid.snapshot(device)?.state)
    }
    pub fn diagnose(identity: &MouseIdentity) -> MouseReadDiagnostics {
        let _guard = match IO_LOCK.lock() {
            Ok(value) => value,
            Err(_) => {
                return MouseReadDiagnostics {
                    stage: "access_lock".into(),
                    error: Some("HID++ access lock failed".into()),
                    ..Default::default()
                }
            }
        };
        let (mut hid, device) = match open(identity) {
            Ok(value) => value,
            Err(error) => {
                return MouseReadDiagnostics {
                    stage: "open_and_identity".into(),
                    error: Some(error),
                    ..Default::default()
                }
            }
        };
        hid.read_diagnostics(device)
    }
    pub fn status(identity: &MouseIdentity) -> Result<MouseStatus> {
        let _guard = IO_LOCK.lock().map_err(|_| "HID++ access lock failed")?;
        let (mut hid, device) = open(identity)?;
        Ok(MouseStatus {
            device,
            battery: hid.battery(),
        })
    }
    pub fn apply(
        identity: &MouseIdentity,
        change: MouseChange,
        root: &Path,
        restoring: bool,
    ) -> Result<MouseApplied> {
        let _guard = IO_LOCK.lock().map_err(|_| "HID++ access lock failed")?;
        let (mut hid, device) = open(identity)?;
        hid.apply(device, change, root, restoring)
    }
}
#[cfg(target_os = "windows")]
pub use windows::{apply, diagnose, discovery, read, status};

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    struct Emulated {
        sectors: BTreeMap<u16, Vec<u8>>,
        mode: u8,
        active: u16,
        dpi: u8,
        pending: Option<(u16, usize, Vec<u8>)>,
        replies: VecDeque<Vec<u8>>,
        sent: Vec<Vec<u8>>,
        ignore: bool,
        fail: bool,
        truncated: bool,
        stale: bool,
    }
    struct Fixture(RefCell<Emulated>);
    impl Fixture {
        fn new(size: usize) -> Self {
            let mut directory = vec![0xff; size];
            directory[..12].copy_from_slice(&[0, 1, 1, 0, 0, 2, 1, 0, 0xff, 0xff, 0, 0]);
            set_crc(&mut directory);
            let mut sectors = BTreeMap::from([(0, directory)]);
            for address in [1, 2] {
                let mut p = vec![0xff; size];
                p[0] = 1;
                p[1] = 1;
                p[2] = 0;
                for (r, dpi) in [400u16, 800, 1600, 3200, 6400].iter().enumerate() {
                    p[3 + r * 2..5 + r * 2].copy_from_slice(&dpi.to_le_bytes());
                }
                for i in 0..11 {
                    p[32 + i * 4..36 + i * 4].copy_from_slice(&[0x80, 1, 0, 1u8 << (i % 5)]);
                }
                p[32 + 5 * 4..36 + 5 * 4].copy_from_slice(&[0, 3, 0, 17]); // Existing macro outside this profile, preserved.
                set_crc(&mut p);
                sectors.insert(address, p);
            }
            Self(RefCell::new(Emulated {
                sectors,
                mode: 1,
                active: 1,
                dpi: 1,
                pending: None,
                replies: VecDeque::new(),
                sent: vec![],
                ignore: false,
                fail: false,
                truncated: false,
                stale: false,
            }))
        }
    }
    impl ReportIo for &Fixture {
        fn send(&self, r: &[u8]) -> Result<()> {
            assert_eq!(r.len(), 20);
            assert_eq!(r[0], 0x11);
            let mut s = self.0.borrow_mut();
            s.sent.push(r.to_vec());
            let feature = r[2];
            let function = r[3] & 0xf0;
            let p = &r[4..];
            let mut reply = vec![0; 20];
            reply[..4].copy_from_slice(&r[..4]);
            let result = &mut reply[4..];
            match (feature, function) {
                (0, 0) => {
                    let id = u16::from_be_bytes([p[0], p[1]]);
                    result[0] = match id {
                        0x8100 => 5,
                        0x8060 => 6,
                        0x2201 => 7,
                        0x1004 => 8,
                        3 => 9,
                        _ => 0,
                    };
                }
                (0, 0x10) => {
                    result[..3].copy_from_slice(&[2, 0, p[2]]);
                }
                (5, 0) => {
                    result[..10].copy_from_slice(&[1, 3, 1, 2, 2, 11, 8, 0, 0, 2]);
                    let size = s.sectors[&0].len() as u16;
                    result[7..9].copy_from_slice(&size.to_be_bytes());
                }
                (5, 0x20) => result[0] = s.mode,
                (5, 0x10) => s.mode = p[0],
                (5, 0x40) => result[..2].copy_from_slice(&s.active.to_be_bytes()),
                (5, 0x30) => {
                    if !s.ignore {
                        s.active = u16::from_be_bytes([p[0], p[1]]);
                        s.dpi = s.sectors[&s.active][1];
                    }
                }
                (5, 0xb0) => result[0] = s.dpi,
                (5, 0xc0) => {
                    if !s.ignore {
                        s.dpi = p[0];
                    }
                }
                (5, 0x50) => {
                    let address = u16::from_be_bytes([p[0], p[1]]);
                    let offset = u16::from_be_bytes([p[2], p[3]]) as usize;
                    let bytes = s.sectors.get(&address).ok_or("Invalid read address")?;
                    if offset + 16 > bytes.len() {
                        return Err("Read past sector boundary".into());
                    }
                    result.copy_from_slice(&bytes[offset..offset + 16]);
                }
                (5, 0x60) => {
                    if s.fail {
                        return Err("Device disconnected".into());
                    }
                    let address = u16::from_be_bytes([p[0], p[1]]);
                    let size = u16::from_be_bytes([p[4], p[5]]) as usize;
                    if address >= 8 {
                        return Err("ROM writes forbidden".into());
                    }
                    s.pending = Some((address, size, vec![]));
                }
                (5, 0x70) => s
                    .pending
                    .as_mut()
                    .ok_or("Write was not started")?
                    .2
                    .extend_from_slice(p),
                (5, 0x80) => {
                    let (address, size, mut bytes) =
                        s.pending.take().ok_or("Write was not started")?;
                    if bytes.len() < size {
                        return Err("Write was short".into());
                    }
                    bytes.truncate(size);
                    check_crc(&bytes)?;
                    if !s.ignore {
                        s.sectors.insert(address, bytes);
                    }
                }
                (6, 0) => result[0] = 0x8b,
                (7, 0x10) => result[..9].copy_from_slice(&[0, 0, 100, 0xe0, 50, 0x32, 0, 0, 0]),
                (8, 0x10) => result[..4].copy_from_slice(&[37, 0, 0, 0]),
                (9, 0) => {
                    result[..13].copy_from_slice(&[1, 1, 2, 3, 4, 0, 8, 0xc0, 0x86, 0, 0, 0, 0])
                }
                _ => return Err(format!("Unexpected request {feature}:{function:x}")),
            }
            if s.truncated {
                reply.truncate(6);
            }
            if s.stale {
                let mut other = reply.clone();
                other[1] = 2;
                s.replies.push_back(other);
                let mut other = reply.clone();
                other[3] ^= 1;
                s.replies.push_back(other);
            }
            s.replies.push_back(reply);
            Ok(())
        }
        fn receive(&self, r: &mut [u8], _: i32) -> Result<usize> {
            let mut s = self.0.borrow_mut();
            let Some(reply) = s.replies.pop_front() else {
                return Ok(0);
            };
            r[..reply.len()].copy_from_slice(&reply);
            Ok(reply.len())
        }
    }
    fn device() -> MouseDevice {
        MouseDevice {
            identity: MouseIdentity {
                path: "fake-win-hid".into(),
                model: "usb:046d:c086:0".into(),
                service_owner: "fake-native".into(),
                connection: "unit-A".into(),
            },
            name: "G903 fixture".into(),
            model_id: "logitech-g903".into(),
            serial: Some("01020304".into()),
            transport: "usb".into(),
        }
    }
    #[test]
    fn native_round_trips_all_changes_and_undo_preserves_unrelated_bytes() {
        for size in [255, 256] {
            let f = Fixture::new(size);
            f.0.borrow_mut().stale = true;
            let mut h = Hidpp::new(&f, 0xff);
            h.ping().unwrap();
            let root = tempfile::tempdir().unwrap();
            let initial = f.0.borrow().sectors.clone();
            let baseline = h.snapshot(device()).unwrap();
            assert_eq!(baseline.state.profiles[0].buttons.len(), 11);
            assert_eq!(baseline.state.battery.unwrap().percentage, Some(37));
            let macro_before = f.0.borrow().sectors[&1][52..56].to_vec();
            for change in [
                MouseChange::Dpi {
                    profile: 0,
                    resolution: 1,
                    dpi: [1200, 1200],
                },
                MouseChange::Rate {
                    profile: 0,
                    rate: 500,
                },
                MouseChange::Button {
                    profile: 0,
                    button: 3,
                    mapping: MouseMapping {
                        action_type: 1,
                        value: 5,
                        events: vec![],
                    },
                },
                MouseChange::Button {
                    profile: 0,
                    button: 5,
                    mapping: MouseMapping {
                        action_type: 3,
                        value: 30,
                        events: vec![],
                    },
                },
                MouseChange::Button {
                    profile: 0,
                    button: 3,
                    mapping: MouseMapping {
                        action_type: 4,
                        value: 0,
                        events: vec![[1, 29], [1, 33], [3, 50], [2, 33], [2, 29]],
                    },
                },
                MouseChange::ActiveResolution {
                    profile: 0,
                    resolution: 0,
                },
                MouseChange::ActiveResolution {
                    profile: 1,
                    resolution: 3,
                },
                MouseChange::ActiveProfile { profile: 1 },
                MouseChange::Enabled {
                    profile: 1,
                    enabled: false,
                },
                MouseChange::OnboardMode { enabled: false },
            ] {
                let applied = h
                    .apply(device(), change.clone(), root.path(), false)
                    .unwrap_or_else(|e| panic!("{change:?}: {e}"));
                assert!(confirms_change(&applied.state, &change));
                assert!(Path::new(&applied.backup).is_file());
                assert!(Path::new(&applied.backup)
                    .with_extension("hidpp.json")
                    .is_file());
                h.apply(device(), applied.inverse, root.path(), true)
                    .unwrap();
            }
            assert_eq!(f.0.borrow().sectors, initial);
            assert_eq!(f.0.borrow().sectors[&1][52..56], macro_before);
        }
    }
    #[test]
    fn malformed_crc_layout_and_primary_click_reject_before_flash_writes() {
        let f = Fixture::new(255);
        let root = tempfile::tempdir().unwrap();
        let mut h = Hidpp::new(&f, 0xff);
        assert!(h
            .apply(
                device(),
                MouseChange::Button {
                    profile: 0,
                    button: 0,
                    mapping: MouseMapping {
                        action_type: 0,
                        value: 0,
                        events: vec![]
                    }
                },
                root.path(),
                false
            )
            .is_err());
        f.0.borrow_mut().sectors.get_mut(&1).unwrap()[200] ^= 1;
        assert!(h.snapshot(device()).is_err());
        assert!(!f
            .0
            .borrow()
            .sent
            .iter()
            .any(|r| r[2] == 5 && matches!(r[3] & 0xf0, 0x60 | 0x70 | 0x80)));
        let f = Fixture::new(255);
        f.0.borrow_mut().truncated = true;
        assert!(Hidpp::new(&f, 1).ping().is_err());
    }
    #[test]
    fn ignored_writes_disconnects_and_external_changes_keep_recovery() {
        for fail in [false, true] {
            let f = Fixture::new(255);
            {
                let mut s = f.0.borrow_mut();
                s.ignore = !fail;
                s.fail = fail;
            }
            let initial = f.0.borrow().sectors.clone();
            let root = tempfile::tempdir().unwrap();
            let mut h = Hidpp::new(&f, 0xff);
            assert!(h
                .apply(
                    device(),
                    MouseChange::Rate {
                        profile: 0,
                        rate: 500
                    },
                    root.path(),
                    false
                )
                .is_err());
            assert_eq!(f.0.borrow().sectors, initial);
            let folder = root.path().join(device().identity.key().unwrap());
            assert_eq!(std::fs::read_dir(folder).unwrap().count(), 2);
        }
        let f = Fixture::new(256);
        let mut h = Hidpp::new(&f, 0xff);
        let old = f.0.borrow().sectors[&1].clone();
        f.0.borrow_mut().sectors.get_mut(&1).unwrap()[100] = 0;
        assert!(h.write_sector(1, &old, old.clone()).is_err());
        assert!(!f
            .0
            .borrow()
            .sent
            .iter()
            .any(|r| r[2] == 5 && r[3] & 0xf0 == 0x60));
    }
    #[test]
    fn identifies_usb_and_receiver_slots_by_actual_model_and_individual_unit() {
        let mut ids = [0u8; 16];
        ids[1..5].copy_from_slice(&[1, 2, 3, 4]);
        for (pid, model) in [
            (0xc086, "logitech-g903"),
            (0xc091, "logitech-g903-hero"),
            (0xc094, "logitech-superlight"),
        ] {
            assert_eq!(identify_unit(pid, 0xff, &ids).unwrap().1, model);
        }
        for (wpid, model) in [
            (0x4067u16, "logitech-g903"),
            (0x4087, "logitech-g903-hero"),
            (0x4093, "logitech-superlight"),
        ] {
            ids[7..9].copy_from_slice(&wpid.to_be_bytes());
            assert_eq!(identify_unit(0xc539, 1, &ids).unwrap().1, model);
        }
        ids[7..13].fill(0);
        assert!(identify_unit(0xc539, 1, &ids).is_err());
        ids[1..5].fill(0);
        assert!(identify_unit(0xc086, 0xff, &ids).is_err());
        assert!(!native_endpoint(0x046d, 1, 2));
        assert!(!native_endpoint(0x046d, 0xff00, 1));
        assert!(native_endpoint(0x046d, 0xff00, 2));
    }
    #[test]
    fn diagnostics_locate_crc_failure_without_mode_or_flash_writes() {
        let fixture = Fixture::new(255);
        fixture.0.borrow_mut().sectors.get_mut(&0).unwrap()[20] ^= 1;
        let mut hid = Hidpp::new(&fixture, 1);
        let report = hid.read_diagnostics(device());
        assert_eq!(report.stage, "profile_directory");
        assert!(report.error.as_deref().unwrap().contains("CRC"));
        assert_eq!(
            report.onboard_description.as_ref().unwrap()["sector_size"],
            255
        );
        assert!(report
            .steps
            .iter()
            .any(|step| step.feature_id == Some(0x8100) && step.function == 0x50));
        assert!(!fixture
            .0
            .borrow()
            .sent
            .iter()
            .any(|packet| packet[2] == 5 && matches!(packet[3] & 0xf0, 0x10 | 0x60 | 0x70 | 0x80)));
        let encoded = serde_json::to_value(&report).unwrap();
        assert!(encoded.get("sectors").is_none());
        assert!(encoded.get("buttons").is_none());
    }
    #[test]
    fn profiles_and_limits_are_read_without_implicitly_switching_modes() {
        let f = Fixture::new(255);
        f.0.borrow_mut().mode = 2;
        let mut h = Hidpp::new(&f, 0xff);
        let state = h.snapshot(device()).unwrap().state;
        assert_eq!(state.onboard_mode, Some(false));
        assert!(!state.profiles.iter().any(|p| p.active));
        assert_eq!(state.profiles[0].report_rates, vec![1000, 500, 250, 125]);
        assert!(state.profiles[0].resolutions[0].allowed.contains(&1200));
        assert!(!f
            .0
            .borrow()
            .sent
            .iter()
            .any(|r| r[2] == 5 && r[3] & 0xf0 == 0x10));
        let root = tempfile::tempdir().unwrap();
        assert!(h
            .apply(
                device(),
                MouseChange::Rate {
                    profile: 0,
                    rate: 500
                },
                root.path(),
                false
            )
            .is_err());
        let enabled = h
            .apply(
                device(),
                MouseChange::OnboardMode { enabled: true },
                root.path(),
                false,
            )
            .unwrap();
        assert_eq!(enabled.state.onboard_mode, Some(true));
    }
}
