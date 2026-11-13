use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::{thread, time::Duration};
pub mod advanced;

pub const DEVICE_ID: u32 = 1724;
pub type Result<T> = std::result::Result<T, String>;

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
    pub device_id: u32,
    pub usb_id: String,
    pub firmware: String,
    pub profile: u8,
    pub debounce: u8,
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

pub struct Keyboard { device: HidDevice }

fn hid_error(e: impl std::fmt::Display) -> String {
    format!("No se pudo acceder al teclado. Comprueba el cable, el modo USB y la regla de acceso de Linux. Detalle: {e}")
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

impl Keyboard {
    pub fn open() -> Result<Self> {
        let api = HidApi::new().map_err(hid_error)?;
        let matches: Vec<_> = api.device_list().filter(|d|
            d.vendor_id() == 0x3151 && d.product_id() == 0x4015
            && d.usage_page() == 0xffff && d.usage() == 2
            && d.interface_number() == 2).collect();
        if matches.len() != 1 {
            return Err(format!("Conecta un X85 Pro YC3121 por cable y selecciona modo USB. Interfaces compatibles encontradas: {}.", matches.len()));
        }
        let keyboard = Self { device: matches[0].open_device(&api).map_err(hid_error)? };
        keyboard.check_id()?;
        Ok(keyboard)
    }

    fn check_id(&self) -> Result<()> {
        let data = self.query(0x8f, &[])?;
        let id = u32::from_le_bytes(data[1..5].try_into().unwrap());
        if id != DEVICE_ID { return Err(format!("Revisión sin soporte: ID {id}. No se modificó el dispositivo.")); }
        Ok(())
    }

    fn query(&self, op: u8, args: &[u8]) -> Result<Vec<u8>> {
        let packet = read_packet(op, args)?;
        thread::sleep(Duration::from_millis(20));
        self.device.send_feature_report(&packet).map_err(hid_error)?;
        thread::sleep(Duration::from_millis(20));
        let mut response = [0u8; 65];
        let len = self.device.get_feature_report(&mut response).map_err(hid_error)?;
        if len != 65 || response[0] != 0 { return Err("Respuesta HID incompleta".into()); }
        if !matches!(op, 0x89 | 0x90 | 0x8c | 0x8b) && response[1] != op {
            return Err("La respuesta del teclado no corresponde a la consulta".into());
        }
        Ok(response[1..].to_vec())
    }

    pub fn lighting(&self) -> Result<Lighting> {
        let r = self.query(0x87, &[])?;
        Ok(Lighting { mode:r[1], speed:5u8.saturating_sub(r[2]), brightness:r[3], option:r[4], rgb:normalize_rgb([r[5],r[6],r[7]]) })
    }

    pub fn settings(&self) -> Result<Settings> {
        let fw = self.query(0x80, &[])?;
        let profile = self.query(0x85, &[])?[1];
        let debounce = self.query(0x91, &[])?[2];
        let sleep = self.query(0x92, &[])?;
        Ok(Settings {device_id:DEVICE_ID, usb_id:"3151:4015".into(),
            firmware:format!("{}.{:02x}", fw[2], fw[1]), profile, debounce,
            sleep_seconds:std::array::from_fn(|i| u16::from_le_bytes([sleep[1+i*2],sleep[2+i*2]])),
            lighting:self.lighting()?})
    }

    pub fn set_lighting(&self, light: &Lighting) -> Result<Lighting> {
        let packet = lighting_packet(light)?;
        self.check_id()?;
        self.device.send_feature_report(&packet).map_err(hid_error)?;
        thread::sleep(Duration::from_secs(3));
        let actual = self.lighting()?;
        if !lighting_matches(&actual, light) {
            return Err("El teclado no devolvió el ajuste esperado. Usa Restaurar iluminación para volver a la copia inicial.".into());
        }
        Ok(actual)
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        let settings = self.settings()?;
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
    fn comparison_ignores_only_inactive_rainbow_color() {
        let a = Lighting {mode:15,speed:2,brightness:2,option:8,rgb:[255;3]};
        let mut b = a.clone(); b.rgb=[180;3];
        assert!(lighting_matches(&a,&b));
        b.brightness=3; assert!(!lighting_matches(&a,&b));
        let mut c=a.clone(); c.option=7; let mut d=c.clone(); d.rgb=[180;3];
        assert!(!lighting_matches(&c,&d));
    }
}
