use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::{Mutex, OnceLock}, thread, time::Duration};
pub mod advanced;
pub mod logitech;
pub mod preferences;
pub mod updates;
pub mod diagnostics;
#[cfg(target_os = "linux")]
pub mod autostart;
pub mod mouse;
pub mod headset;
pub mod headset_audio;
pub mod headset_dsp;
pub mod safety;
pub mod screen;
pub mod screen_archive;
use safety::{DeviceCapabilities, DeviceIdentity, target_index};

pub const DEVICE_ID: u32 = 1724;
pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Protocol {
    Yc3121,
    SemitekGk6x,
    LogitechG513,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct DeviceSpec {
    pub model_id: &'static str,
    pub name: &'static str,
    pub vendor: &'static str,
    pub vid: u16,
    pub pid: u16,
    pub protocol: Protocol,
    pub interface: i32,
    pub usage_page: u16,
    pub usage: u16,
    pub device_id: u32,
    pub fn_slot: u8,
    pub max_slot: u8,
    pub has_screen: bool,
    pub has_knob: bool,
}

pub const SUPPORTED_DEVICES: &[DeviceSpec] = &[
    DeviceSpec {model_id:"logitech-g513",name:"G513",vendor:"Logitech",vid:0x046d,pid:0xc33c,
        protocol:Protocol::LogitechG513,interface:1,usage_page:0xff43,usage:0x0602,
        device_id:0,fn_slot:255,max_slot:104,has_screen:false,has_knob:false},
    DeviceSpec {
        model_id: "x85-pro",
        name: "X85 Pro",
        vendor: "Attack Shark",
        vid: 0x3151,
        pid: 0x4015,
        protocol: Protocol::Yc3121,
        interface: 2,
        usage_page: 0xffff,
        usage: 0x0002,
        device_id: 1724,
        fn_slot: 65,
        max_slot: 91,
        has_screen: true,
        has_knob: true,
    },
    DeviceSpec {
        model_id: "gk61x",
        name: "GK61X Wired",
        vendor: "Skyloong / Semitek",
        vid: 0x1ea7,
        pid: 0x0907,
        protocol: Protocol::SemitekGk6x,
        interface: 1,
        usage_page: 0xff00,
        usage: 0x0050,
        device_id: 0,
        fn_slot: 58,
        max_slot: 60,
        has_screen: false,
        has_knob: false,
    },
    DeviceSpec {
        model_id: "gamakay-lk67",
        name: "GamaKay LK67",
        vendor: "GamaKay / ROYUAN",
        vid: 0x0461,
        pid: 0x4002,
        protocol: Protocol::Yc3121,
        interface: 0,
        usage_page: 0x0001,
        usage: 0x0006,
        device_id: 149,
        fn_slot: 71,
        max_slot: 89,
        has_screen: false,
        has_knob: true,
    },
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConnectedDevice {
    pub id: String,
    pub model_id: String,
    pub name: String,
    pub vendor: String,
    pub usb_id: String,
    pub device_id: u32,
    pub fn_slot: u8,
    pub max_slot: u8,
    pub has_screen: bool,
    pub has_knob: bool,
    pub access_ok: bool,
    #[serde(default)]
    pub can_grant_usb_access: bool,
    pub capabilities: DeviceCapabilities,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Lighting {
    pub mode: u8,
    pub speed: u8,
    pub brightness: u8,
    pub option: u8,
    pub rgb: [u8; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub device_uid: String,
    pub model_id: String,
    pub model_name: String,
    pub vendor: String,
    pub device_id: u32,
    pub usb_id: String,
    pub firmware: String,
    pub profile: u8,
    pub debounce: u8,
    pub fn_slot: u8,
    pub has_screen: bool,
    pub has_knob: bool,
    pub sleep_seconds: [u16; 4],
    pub capabilities: DeviceCapabilities,
    pub lighting: Lighting,
}

#[derive(Serialize)]
pub struct Snapshot {
    pub format: String,
    pub settings: Settings,
    pub keys: Vec<Vec<u8>>,
    pub function_keys: Vec<Vec<u8>>,
    pub custom_rgb: Vec<u8>,
    pub referenced_macros: std::collections::BTreeMap<u8, Vec<u8>>,
    pub omissions: Vec<String>,
}

#[derive(Clone)]
pub struct Gk6xSoftState {
    pub profile: u8,
    pub lighting: Lighting,
    pub colors: Vec<u8>,
}

impl Default for Gk6xSoftState {
    fn default() -> Self {
        Self {
            profile: 0,
            lighting: Lighting { mode: 15, speed: 2, brightness: 3, option: 8, rgb: [0, 184, 252] },
            colors: (0..384).map(|i| [0, 184, 252][i % 3]).collect(),
        }
    }
}

fn gk6x_states() -> &'static Mutex<HashMap<String, Gk6xSoftState>> {
    static STATES: OnceLock<Mutex<HashMap<String, Gk6xSoftState>>> = OnceLock::new();
    STATES.get_or_init(|| Mutex::new(HashMap::new()))
}

fn gk6x_state_entry<'a>(states: &'a mut HashMap<String, Gk6xSoftState>, uid: &str) -> &'a mut Gk6xSoftState {
    states.entry(uid.to_owned()).or_default()
}

pub struct Keyboard {
    pub device: HidDevice,
    #[cfg(target_os = "windows")]
    pub long_device: Option<HidDevice>,
    pub spec: &'static DeviceSpec,
    pub uid: String,
    pub serial_number: Option<String>,
}

fn hid_error(e: impl std::fmt::Display) -> String {
    #[cfg(target_os = "linux")]
    return format!("No se pudo acceder al teclado. Comprueba el cable, el modo USB y la regla udev de Linux. Detalle: {e}");
    #[cfg(not(target_os = "linux"))]
    return format!("No se pudo acceder al teclado. Comprueba el cable, el modo USB y que ningún otro software del teclado esté abierto. Detalle: {e}");
}

pub fn gk6x_crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

pub fn gk6x_packet(op1: u8, op2: u8, payload: &[u8]) -> [u8; 65] {
    let mut pkt = [0u8; 65];
    pkt[1] = op1;
    pkt[2] = op2;
    let len = payload.len().min(56);
    pkt[9..9 + len].copy_from_slice(&payload[..len]);
    let crc = gk6x_crc16(&pkt[1..65]);
    pkt[7] = crc as u8;
    pkt[8] = (crc >> 8) as u8;
    pkt
}

pub fn read_packet(op: u8, args: &[u8]) -> Result<[u8; 65]> {
    let valid = match op {
        0x8f | 0x80 | 0x85 | 0x86 | 0x87 | 0x91 | 0x92 => args.is_empty(),
        0x89 | 0x90 => args.len() == 2 && args[0] < 3 && args[1] < 8,
        0x8c => args.len() == 2 && args[0] == 0 && args[1] < 6,
        0x8b => args.len() == 2 && args[0] < 50 && args[1] < 4,
        _ => false,
    };
    if !valid { return Err("Consulta no permitida".into()); }
    let mut packet = [0u8; 65];
    packet[1] = op;
    packet[2..2 + args.len()].copy_from_slice(args);
    packet[8] = 255u8.wrapping_sub(packet[1..8].iter().fold(0u8, |a, b| a.wrapping_add(*b)));
    Ok(packet)
}

pub fn lighting_packet(light: &Lighting) -> Result<[u8; 65]> {
    if light.mode > 24 || light.speed > 4 || light.brightness > 4 || light.option >> 4 > 3 {
        return Err("Ajuste de iluminación fuera de rango".into());
    }
    if !matches!(light.option & 15, 0..=8) { return Err("Modo de color no permitido".into()); }
    let mut rgb = light.rgb;
    if rgb == [255, 255, 255] { rgb = [250, 255, 250]; }
    let mut packet = [0u8; 65];
    packet[1..9].copy_from_slice(&[7, light.mode, 5 - light.speed, light.brightness,
        light.option, rgb[0], rgb[1], rgb[2]]);
    packet[9] = 255u8.wrapping_sub(packet[1..9].iter().fold(0u8, |a, b| a.wrapping_add(*b)));
    Ok(packet)
}

fn normalize_rgb(rgb: [u8; 3]) -> [u8; 3] {
    if rgb == [250, 255, 250] { [255, 255, 255] } else { rgb }
}

pub fn lighting_matches(a: &Lighting, b: &Lighting) -> bool {
    a.mode == b.mode && a.speed == b.speed && a.brightness == b.brightness
        && a.option == b.option && ((b.option & 15) == 8 || normalize_rgb(a.rgb) == normalize_rgb(b.rgb))
}

fn candidate_interfaces(api: &HidApi) -> Vec<(hidapi::DeviceInfo, &'static DeviceSpec)> {
    let mut candidates = Vec::new();
    for spec in SUPPORTED_DEVICES {
        let mut matched: Vec<_> = api.device_list().filter(|d|
            if spec.protocol==Protocol::LogitechG513 {
                logitech::g513_short_endpoint(d.vendor_id(),d.product_id(),d.usage_page(),d.usage(),d.interface_number(),cfg!(target_os="windows"))
            }else{
                d.vendor_id() == spec.vid && d.product_id() == spec.pid
                && d.usage_page() == spec.usage_page && d.usage() == spec.usage
                && d.interface_number() == spec.interface
            }
        ).cloned().map(|d| (d, spec)).collect();
        if matched.is_empty() && spec.protocol != Protocol::LogitechG513 {
            matched = api.device_list().filter(|d|
                d.vendor_id() == spec.vid && d.product_id() == spec.pid
                && ((d.usage_page() == spec.usage_page && d.usage() == spec.usage) || d.interface_number() == spec.interface)
            ).cloned().map(|d| (d, spec)).collect();
        }
        candidates.extend(matched);
    }
    candidates
}

impl Keyboard {
    pub fn list() -> Result<Vec<ConnectedDevice>> {
        let api = HidApi::new().map_err(hid_error)?;
        let mut result = Vec::new();
        let mut seen_paths = std::collections::BTreeSet::new();
        for (info, spec) in candidate_interfaces(&api) {
            let uid = info.path().to_string_lossy().into_owned();
            // Avoid duplicate entries if fallback matched multiple endpoints of the same device
            if !seen_paths.insert(uid.clone()) {
                continue;
            }
            let mut hw_id = spec.device_id;
            let mut access_ok = false;
            if let Ok(device) = info.open_device(&api) {
                access_ok = true;
                let kb = Self { device, #[cfg(target_os = "windows")] long_device:None, spec, uid: uid.clone(), serial_number: info.serial_number().map(str::to_owned) };
                if let Ok(read_id) = kb.read_hw_id() {
                    hw_id = read_id;
                } else if spec.protocol == Protocol::SemitekGk6x {
                    hw_id = 656801922;
                }
            }
            result.push(ConnectedDevice {
                id: uid,
                model_id: spec.model_id.into(),
                name: spec.name.into(),
                vendor: spec.vendor.into(),
                usb_id: format!("{:04x}:{:04x}", spec.vid, spec.pid),
                device_id: hw_id,
                fn_slot: spec.fn_slot,
                max_slot: spec.max_slot,
                has_screen: spec.has_screen,
                has_knob: spec.has_knob,
                access_ok,
                can_grant_usb_access: cfg!(target_os="linux"),
                capabilities: spec.protocol.capabilities(),
            });
        }
        Ok(result)
    }

    pub fn open() -> Result<Self> {
        Self::open_target(None)
    }

    pub fn open_target(target_uid: Option<&str>) -> Result<Self> {
        let api = HidApi::new().map_err(hid_error)?;
        let candidates = candidate_interfaces(&api);
        let available: Vec<_> = candidates.iter().map(|(info, _)| info.path().to_string_lossy().into_owned()).collect();
        let uids: Vec<_> = available.iter().map(String::as_str).collect();
        let index = target_index(&uids, target_uid)?;
        let chosen = candidates.into_iter().nth(index).ok_or("No se encontró el teclado seleccionado.")?;

        let (info, spec) = chosen;
        let uid = info.path().to_string_lossy().into_owned();
        #[allow(unused_mut)]
        let mut keyboard = Self {
            device: info.open_device(&api).map_err(hid_error)?,
            #[cfg(target_os = "windows")]
            long_device: None,
            spec,
            uid,
            serial_number: info.serial_number().map(str::to_owned),
        };
        #[cfg(target_os = "windows")]
        if spec.protocol == Protocol::LogitechG513 {
            keyboard.long_device = Some(logitech::open_long_collection(&api,&keyboard.device)?);
        }
        keyboard.check_id()?;
        Ok(keyboard)
    }

    pub fn identity(&self) -> DeviceIdentity {
        DeviceIdentity::new(self.spec.model_id, format!("{:04x}:{:04x}", self.spec.vid, self.spec.pid),
            self.spec.device_id, self.spec.protocol, &self.uid, self.serial_number.as_deref())
    }

    fn with_gk6x_state<T>(&self, work: impl FnOnce(&mut Gk6xSoftState) -> T) -> Result<T> {
        let mut states = gk6x_states().lock().map_err(|e| e.to_string())?;
        if self.spec.protocol == Protocol::LogitechG513 {
            let st = states.entry(self.uid.clone()).or_insert_with(|| Gk6xSoftState {
                profile:0,lighting:Lighting {mode:0,speed:0,brightness:4,option:7,rgb:[0;3]},colors:vec![0;384],
            });
            return Ok(work(st));
        }
        Ok(work(gk6x_state_entry(&mut states, &self.uid)))
    }

    pub fn gk6x_exchange(&self, op1: u8, op2: u8, payload: &[u8]) -> Result<[u8; 64]> {
        let pkt = gk6x_packet(op1, op2, payload);
        self.device.write(&pkt).map_err(hid_error)?;
        let mut raw = [0u8; 65];
        for _ in 0..6 {
            let n = self.device.read_timeout(&mut raw, 400).map_err(hid_error)?;
            if n == 0 {
                return Err("Tiempo de espera agotado al comunicar con el GK61X".into());
            }
            let slice: &[u8] = if n == 65 && raw[0] == 0 { &raw[1..65] } else { &raw[0..64] };
            let mut buf = [0u8; 64];
            buf.copy_from_slice(slice);
            if buf[0] == op1 {
                let expected = u16::from_le_bytes([buf[6], buf[7]]);
                let mut verify = buf;
                verify[6] = 0;
                verify[7] = 0;
                if gk6x_crc16(&verify) != expected {
                    return Err("Error de CRC16 en respuesta del GK61X".into());
                }
                return Ok(buf);
            }
        }
        Err("Respuesta inesperada del controlador Semitek GK61X".into())
    }

    fn read_hw_id(&self) -> Result<u32> {
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let data = self.query(0x8f, &[])?;
                let id = u32::from_le_bytes(data[1..5].try_into().unwrap());
                if id != self.spec.device_id {
                    return Err(format!("Revisión sin soporte: ID {id} (esperado {}).", self.spec.device_id));
                }
                Ok(id)
            }
            Protocol::LogitechG513 => Ok(0), // Identity comes from the exact VID/PID and vendor endpoint.
            Protocol::SemitekGk6x => {
                let _ = self.gk6x_exchange(0x01, 0x09, &[]);
                if let Ok(resp) = self.gk6x_exchange(0x01, 0x08, &[]) {
                    let model_id = u32::from_le_bytes(resp[8..12].try_into().unwrap());
                    if model_id != 0 {
                        return Ok(model_id);
                    }
                }
                Ok(656801922)
            }
        }
    }

    fn check_id(&self) -> Result<()> {
        self.read_hw_id().map(|_| ())
    }

    fn query(&self, op: u8, args: &[u8]) -> Result<Vec<u8>> {
        if self.spec.protocol != Protocol::Yc3121 { return Err("Consulta incompatible con este protocolo".into()); }
        let packet = read_packet(op, args)?;
        thread::sleep(Duration::from_millis(20));
        self.device.send_feature_report(&packet).map_err(hid_error)?;
        thread::sleep(Duration::from_millis(20));
        let mut response = [0u8; 65];
        let len = self.device.get_feature_report(&mut response).map_err(hid_error)?;
        if len < 64 || response[0] != 0 { return Err("Respuesta HID incompleta".into()); }
        if !matches!(op, 0x89 | 0x90 | 0x8c | 0x8b) && response[1] != op {
            return Err("La respuesta del teclado no corresponde a la consulta".into());
        }
        Ok(response[1..].to_vec())
    }

    pub fn lighting(&self) -> Result<Lighting> {
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let r = self.query(0x87, &[])?;
                Ok(Lighting {
                    mode: r[1].min(24),
                    speed: 5u8.saturating_sub(r[2].min(5)).min(4),
                    brightness: r[3].min(4),
                    option: r[4],
                    rgb: normalize_rgb([r[5], r[6], r[7]]),
                })
            }
            Protocol::LogitechG513 => self.with_gk6x_state(|st| st.lighting.clone()),
            Protocol::SemitekGk6x => {
                self.with_gk6x_state(|st| st.lighting.clone())
            }
        }
    }

    pub fn settings(&self) -> Result<Settings> {
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let fw = self.query(0x80, &[])?;
                let profile = self.query(0x85, &[])?[1];
                let debounce = self.query(0x91, &[])?[2];
                let sleep = self.query(0x92, &[])?;
                Ok(Settings {
                    device_uid: self.uid.clone(),
                    model_id: self.spec.model_id.into(),
                    model_name: self.spec.name.into(),
                    vendor: self.spec.vendor.into(),
                    device_id: self.spec.device_id,
                    usb_id: format!("{:04x}:{:04x}", self.spec.vid, self.spec.pid),
                    firmware: format!("{}.{:02x}", fw[2], fw[1]),
                    profile,
                    debounce,
                    fn_slot: self.spec.fn_slot,
                    has_screen: self.spec.has_screen,
                    has_knob: self.spec.has_knob,
                    capabilities: self.spec.protocol.capabilities(),
                    sleep_seconds: std::array::from_fn(|i| u16::from_le_bytes([sleep[1+i*2],sleep[2+i*2]])),
                    lighting: self.lighting()?,
                })
            }
            Protocol::LogitechG513 => {
                let light = self.lighting()?;
                Ok(Settings {device_uid:self.uid.clone(),model_id:self.spec.model_id.into(),
                    model_name:self.spec.name.into(),vendor:self.spec.vendor.into(),device_id:0,
                    usb_id:"046d:c33c".into(),firmware:"unknown".into(),profile:0,debounce:0,
                    fn_slot:255,has_screen:false,has_knob:false,sleep_seconds:[0;4],
                    capabilities:self.spec.protocol.capabilities(),lighting:light})
            }
            Protocol::SemitekGk6x => {
                let mut hw_id = 656801922;
                let mut fw_major = 4u8;
                let mut fw_minor = 3u8;
                if let Ok(id) = self.read_hw_id() {
                    hw_id = id;
                    if let Ok(fw_resp) = self.gk6x_exchange(0x01, 0x01, &[]) {
                        fw_minor = fw_resp[12];
                        fw_major = fw_resp[13];
                    }
                    let _ = self.gk6x_exchange(0x01, 0x02, &[]);
                }
                let st = self.with_gk6x_state(|st| st.clone())?;
                Ok(Settings {
                    device_uid: self.uid.clone(),
                    model_id: self.spec.model_id.into(),
                    model_name: self.spec.name.into(),
                    vendor: self.spec.vendor.into(),
                    device_id: hw_id,
                    usb_id: format!("{:04x}:{:04x}", self.spec.vid, self.spec.pid),
                    firmware: format!("{}.{:02}", fw_major, fw_minor),
                    profile: st.profile,
                    debounce: 1,
                    fn_slot: self.spec.fn_slot,
                    has_screen: false,
                    has_knob: false,
                    sleep_seconds: [0, 0, 0, 0],
                    capabilities: self.spec.protocol.capabilities(),
                    lighting: st.lighting.clone(),
                })
            }
        }
    }

    pub fn set_lighting(&self, light: &Lighting) -> Result<Lighting> {
        self.set_lighting_for_layout(light, false)
    }
    pub fn set_lighting_for_layout(&self, light: &Lighting, iso: bool) -> Result<Lighting> {
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let packet = lighting_packet(light)?;
                self.check_id()?;
                self.device.send_feature_report(&packet).map_err(hid_error)?;
                thread::sleep(Duration::from_millis(1200));
                let actual = self.lighting()?;
                if !lighting_matches(&actual, light) {
                    return Err("El teclado no devolvió el ajuste esperado. Usa Restaurar iluminación para volver a la copia inicial.".into());
                }
                Ok(actual)
            }
            Protocol::LogitechG513 => {
                if !matches!(light.mode,0|1|13) || light.brightness>4 || (light.mode==13 && light.option!=0) {
                    return Err("Ajuste G513 no compatible".into());
                }
                let colors = if light.mode == 13 {
                    self.with_gk6x_state(|st| st.colors.clone())?
                } else { logitech::effect_colors(light)? };
                logitech::send_colors_for_layout(self, &colors, iso)?;
                self.with_gk6x_state(|st| st.lighting = light.clone())?;
                Ok(light.clone()) // Delivery only, not hardware readback.
            }
            Protocol::SemitekGk6x => {
                let _ = lighting_packet(light)?;
                self.check_id()?;
                let (layer, saved_colors) = self.with_gk6x_state(|st| (st.profile + 1, st.colors.clone()))?;
                if light.mode == 13 {
                    self.gk6x_write_static_lighting(layer, &saved_colors)?;
                } else {
                    self.gk6x_write_dynamic_lighting(layer, light)?;
                }
                self.with_gk6x_state(|st| st.lighting = light.clone())?;
                Ok(light.clone())
            }
        }
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        self.spec.protocol.require_readback()?;
        let settings = self.settings()?;
        match self.spec.protocol {
            Protocol::Yc3121 => {
                let mut keys = Vec::new();
                let mut function_keys = Vec::new();
                let mut indices = std::collections::BTreeSet::new();
                for (opcode, matrices) in [(0x89, &mut keys), (0x90, &mut function_keys)] {
                    for profile in 0..3 {
                        let mut data = Vec::new();
                        for page in 0..8 { data.extend(self.query(opcode, &[profile, page])?); }
                        for action in data.chunks_exact(4) {
                            if action[0] == 9 && action[2] < 50 { indices.insert(action[2]); }
                        }
                        matrices.push(data);
                    }
                }
                let mut custom_rgb = Vec::new();
                for page in 0..6 { custom_rgb.extend(self.query(0x8c, &[0, page])?); }
                let mut macros = std::collections::BTreeMap::new();
                for index in indices {
                    let mut data = Vec::new();
                    for page in 0..4 { data.extend(self.query(0x8b, &[index, page])?); }
                    macros.insert(index, data);
                }
                Ok(Snapshot {format:"zerokey-snapshot-v1".into(), settings, keys, function_keys,
                    custom_rgb, referenced_macros:macros,
                    omissions:vec!["Imágenes de pantalla".into(),"Firmware".into(),"Macros sin asignar".into()]})
            }
            Protocol::LogitechG513 | Protocol::SemitekGk6x => Err("Este teclado no dispone de una copia leída del hardware.".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gk6x_session_cache_is_per_device() {
        let mut states = HashMap::new();
        gk6x_state_entry(&mut states, "gk-a").profile = 2;
        gk6x_state_entry(&mut states, "gk-a").colors[0] = 99;
        assert_eq!(gk6x_state_entry(&mut states, "gk-b").profile, 0);
        assert_eq!(gk6x_state_entry(&mut states, "gk-b").colors[0], 0);
        assert_eq!(gk6x_state_entry(&mut states, "gk-a").colors[0], 99);
    }
    #[test]
    fn read_commands_reject_mutations_and_invalid_pages() {
        for op in [2,7,0x28,0x30,0xac] { assert!(read_packet(op, &[]).is_err()); }
        assert!(read_packet(0x89, &[3,0]).is_err());
        assert!(read_packet(0x8b, &[50,0]).is_err());
        assert!(read_packet(0x89, &[2,7]).is_ok());
    }
    #[test]
    fn checksums_and_white_encoding_match_vendor() {
        let light = Lighting {mode:15,speed:2,brightness:2,option:8,rgb:[255;3]};
        let p = lighting_packet(&light).unwrap();
        assert_eq!(&p[1..10], &[7,15,3,2,8,250,255,250,233]);
        let r = read_packet(0x8f,&[]).unwrap();
        assert_eq!(r[8],0x70);
    }
    #[test]
    fn gk6x_crc16_and_packet_framing_are_consistent() {
        let pkt = gk6x_packet(0x01, 0x08, &[]);
        assert_eq!(pkt[0], 0);
        assert_eq!(pkt[1], 0x01);
        assert_eq!(pkt[2], 0x08);
        let crc = u16::from_le_bytes([pkt[7], pkt[8]]);
        let mut verify = [0u8; 64];
        verify.copy_from_slice(&pkt[1..65]);
        verify[6] = 0;
        verify[7] = 0;
        assert_eq!(gk6x_crc16(&verify), crc);
    }
    #[test]
    fn comparison_ignores_only_inactive_rainbow_color() {
        let a = Lighting {mode:15,speed:2,brightness:2,option:8,rgb:[255;3]};
        let mut b = a.clone(); b.rgb=[180;3];
        assert!(lighting_matches(&a,&b));
        b.brightness=3; assert!(!lighting_matches(&a,&b));
        let mut c=a.clone(); c.option=7; let mut d=c.clone(); d.rgb=[180;3];
        assert!(!lighting_matches(&c,&d));
    }
}
