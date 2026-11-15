use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::{sync::{Mutex, OnceLock}, thread, time::Duration};
pub mod advanced;

pub const DEVICE_ID: u32 = 1724;
pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Protocol {
    Yc3121,
    SemitekGk6x,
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
    pub keys: [Vec<u8>; 3],
    pub fn_keys: [Vec<u8>; 3],
    pub macros: Vec<Vec<u8>>,
}

impl Default for Gk6xSoftState {
    fn default() -> Self {
        let mut base = vec![0u8; 512];
        // Populate standard 61-key default HID codes in slots 0..=60
        const DEFAULT_HIDS: [u8; 61] = [
            41,30,31,32,33,34,35,36,37,38,39,45,46,42,
            43,20,26,8,21,23,28,24,12,18,19,47,48,49,
            57,4,22,7,9,10,11,13,14,15,51,52,40,
            225,29,27,6,25,5,17,16,54,55,56,229,
            224,227,226,44,230,0,101,228,
        ];
        for (slot, &hid) in DEFAULT_HIDS.iter().enumerate() {
            if slot == 58 {
                base[slot * 4..slot * 4 + 4].copy_from_slice(&[10, 1, 0, 0]);
            } else {
                base[slot * 4..slot * 4 + 4].copy_from_slice(&[0, 0, hid, 0]);
            }
        }
        let colors = (0..384).map(|i| if i % 3 == 0 { 0 } else if i % 3 == 1 { 184 } else { 252 }).collect();
        let mut default_macro = vec![0u8; 256];
        default_macro[0] = 1;
        Self {
            profile: 0,
            lighting: Lighting { mode: 15, speed: 2, brightness: 3, option: 8, rgb: [0, 184, 252] },
            colors,
            keys: [base.clone(), base.clone(), base.clone()],
            fn_keys: [base.clone(), base.clone(), base],
            macros: vec![default_macro; 50],
        }
    }
}

pub fn gk6x_state() -> &'static Mutex<Gk6xSoftState> {
    static STATE: OnceLock<Mutex<Gk6xSoftState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(Gk6xSoftState::default()))
}

pub struct Keyboard {
    pub device: HidDevice,
    pub spec: &'static DeviceSpec,
    pub uid: String,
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
            d.vendor_id() == spec.vid && d.product_id() == spec.pid
            && d.usage_page() == spec.usage_page && d.usage() == spec.usage
            && d.interface_number() == spec.interface
        ).cloned().map(|d| (d, spec)).collect();
        if matched.is_empty() {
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
        let mut seen_models = std::collections::BTreeSet::new();
        for (info, spec) in candidate_interfaces(&api) {
            let uid = info.path().to_string_lossy().into_owned();
            // Avoid duplicate entries if fallback matched multiple endpoints of the same device
            if !seen_models.insert((spec.vid, spec.pid, info.interface_number())) {
                continue;
            }
            let mut hw_id = spec.device_id;
            let mut access_ok = false;
            if let Ok(device) = info.open_device(&api) {
                access_ok = true;
                let kb = Self { device, spec, uid: uid.clone() };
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
        if candidates.is_empty() {
            return Err("Conecta un teclado compatible (Attack Shark X85 Pro o Semitek GK61X) por cable.".into());
        }
        let chosen = if let Some(uid) = target_uid {
            candidates.into_iter().find(|(info, _)| info.path().to_string_lossy() == uid)
                .or_else(|| candidate_interfaces(&api).into_iter().next())
        } else {
            candidates.into_iter().next()
        }.ok_or_else(|| "No se encontró el teclado seleccionado.".to_string())?;

        let (info, spec) = chosen;
        let uid = info.path().to_string_lossy().into_owned();
        let keyboard = Self {
            device: info.open_device(&api).map_err(hid_error)?,
            spec,
            uid,
        };
        keyboard.check_id()?;
        Ok(keyboard)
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
            Protocol::SemitekGk6x => {
                Ok(gk6x_state().lock().map_err(|e| e.to_string())?.lighting.clone())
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
                    sleep_seconds: std::array::from_fn(|i| u16::from_le_bytes([sleep[1+i*2],sleep[2+i*2]])),
                    lighting: self.lighting()?,
                })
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
                let st = gk6x_state().lock().map_err(|e| e.to_string())?;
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
                    lighting: st.lighting.clone(),
                })
            }
        }
    }

    pub fn set_lighting(&self, light: &Lighting) -> Result<Lighting> {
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
            Protocol::SemitekGk6x => {
                let _ = lighting_packet(light)?;
                self.check_id()?;
                let (layer, saved_colors) = {
                    let st = gk6x_state().lock().map_err(|e| e.to_string())?;
                    (st.profile + 1, st.colors.clone())
                };
                if light.mode == 13 {
                    self.gk6x_write_static_lighting(layer, &saved_colors)?;
                } else {
                    self.gk6x_write_dynamic_lighting(layer, light)?;
                }
                let mut st = gk6x_state().lock().map_err(|e| e.to_string())?;
                st.lighting = light.clone();
                Ok(light.clone())
            }
        }
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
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
            Protocol::SemitekGk6x => {
                let st = gk6x_state().lock().map_err(|e| e.to_string())?;
                Ok(Snapshot {
                    format: "zerokey-snapshot-v1".into(),
                    settings,
                    keys: st.keys.to_vec(),
                    function_keys: st.fn_keys.to_vec(),
                    custom_rgb: st.colors.clone(),
                    referenced_macros: std::collections::BTreeMap::new(),
                    omissions: vec!["Firmware".into()],
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
