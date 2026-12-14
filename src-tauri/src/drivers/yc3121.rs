//! YC3121 controller (Attack Shark X85 Pro, GamaKay LK67): feature reports
//! with full readback of lighting, key maps, colors and macros.
use super::{base_settings, KeyboardDriver};
use crate::{
    advanced::{macro_decode, matrix_packets, MacroData},
    hid_error, lighting_matches, lighting_packet, normalize_rgb,
    safety::DeviceCapabilities,
    Keyboard, Lighting, Result, Settings, Snapshot,
};
use std::{thread, time::Duration};

pub struct Yc3121;

impl KeyboardDriver for Yc3121 {
    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities { key_remapping: true, macros: true, lighting_readback: true }
    }

    fn read_hw_id(&self, kb: &Keyboard) -> Result<u32> {
        let data = kb.query(0x8f, &[])?;
        let bytes: [u8; 4] = data.get(1..5).and_then(|b| b.try_into().ok())
            .ok_or("Respuesta HID incompleta")?;
        let id = u32::from_le_bytes(bytes);
        if id != kb.spec.device_id {
            return Err(format!("Revisión sin soporte: ID {id} (esperado {}).", kb.spec.device_id));
        }
        Ok(id)
    }

    fn lighting(&self, kb: &Keyboard) -> Result<Lighting> {
        let r = kb.query(0x87, &[])?;
        Ok(Lighting {
            mode: r[1].min(24),
            speed: 5u8.saturating_sub(r[2].min(5)).min(4),
            brightness: r[3].min(4),
            option: r[4],
            rgb: normalize_rgb([r[5], r[6], r[7]]),
        })
    }

    fn settings(&self, kb: &Keyboard) -> Result<Settings> {
        let fw = kb.query(0x80, &[])?;
        let profile = kb.query(0x85, &[])?[1];
        let debounce = kb.query(0x91, &[])?[2];
        let sleep = kb.query(0x92, &[])?;
        Ok(Settings {
            firmware: format!("{}.{:02x}", fw[2], fw[1]),
            profile,
            debounce,
            sleep_seconds: std::array::from_fn(|i| u16::from_le_bytes([sleep[1 + i * 2], sleep[2 + i * 2]])),
            ..base_settings(kb, self.lighting(kb)?)
        })
    }

    fn set_lighting(&self, kb: &Keyboard, light: &Lighting, _iso: bool) -> Result<Lighting> {
        let packet = lighting_packet(light)?;
        kb.check_id()?;
        kb.device.send_feature_report(&packet).map_err(hid_error)?;
        thread::sleep(Duration::from_millis(1200));
        let actual = self.lighting(kb)?;
        if !lighting_matches(&actual, light) {
            return Err("El teclado no devolvió el ajuste esperado. Usa Restaurar iluminación para volver a la copia inicial.".into());
        }
        Ok(actual)
    }

    fn read_colors(&self, kb: &Keyboard) -> Result<Vec<u8>> {
        let mut data = Vec::new();
        for page in 0..6 { data.extend(kb.query(0x8c, &[0, page])?); }
        Ok(data)
    }

    fn write_colors(&self, kb: &Keyboard, colors: &[u8], _iso: bool) -> Result<Vec<u8>> {
        let original = self.lighting(kb)?;
        self.set_lighting(kb, &Lighting { mode: 13, option: 0, rgb: [0, 200, 200], ..original }, false)?;
        for page in 0..7 {
            let start = page * 56;
            let end = (start + 56).min(colors.len());
            kb.send_advanced(&[0x0c, 0, 0x80, 1, page as u8], &colors[start..end])?;
            thread::sleep(Duration::from_millis(20));
        }
        thread::sleep(Duration::from_secs(3));
        let actual = self.read_colors(kb)?;
        if actual != colors { return Err("Los colores leídos no coinciden. La copia previa está guardada".into()); }
        Ok(actual)
    }

    fn set_profile(&self, kb: &Keyboard, profile: u8) -> Result<Settings> {
        kb.send_advanced(&[5, profile], &[])?;
        thread::sleep(Duration::from_secs(3));
        let settings = self.settings(kb)?;
        if settings.profile != profile { return Err("El teclado no confirmó el perfil".into()); }
        Ok(settings)
    }

    fn snapshot(&self, kb: &Keyboard, settings: Settings) -> Result<Snapshot> {
        let mut keys = Vec::new();
        let mut function_keys = Vec::new();
        let mut indices = std::collections::BTreeSet::new();
        for (opcode, matrices) in [(0x89, &mut keys), (0x90, &mut function_keys)] {
            for profile in 0..3 {
                let mut data = Vec::new();
                for page in 0..8 { data.extend(kb.query(opcode, &[profile, page])?); }
                for action in data.chunks_exact(4) {
                    if action[0] == 9 && action[2] < 50 { indices.insert(action[2]); }
                }
                matrices.push(data);
            }
        }
        let custom_rgb = self.read_colors(kb)?;
        let mut macros = std::collections::BTreeMap::new();
        for index in indices {
            let mut data = Vec::new();
            for page in 0..4 { data.extend(kb.query(0x8b, &[index, page])?); }
            macros.insert(index, data);
        }
        Ok(Snapshot { format: "zerokey-snapshot-v1".into(), settings, keys, function_keys,
            custom_rgb, referenced_macros: macros,
            omissions: vec!["Imágenes de pantalla".into(), "Firmware".into(), "Macros sin asignar".into()] })
    }

    fn read_matrix(&self, kb: &Keyboard, profile: u8, fn_layer: bool) -> Result<Vec<u8>> {
        let mut data = Vec::new();
        for page in 0..8 { data.extend(kb.query(if fn_layer { 0x90 } else { 0x89 }, &[profile, page])?); }
        Ok(data)
    }

    fn write_matrix(&self, kb: &Keyboard, profile: u8, fn_layer: bool, data: &[u8]) -> Result<Vec<u8>> {
        let packets = matrix_packets(profile, fn_layer, data)?;
        kb.check_id()?;
        for p in packets {
            kb.device.send_feature_report(&p).map_err(hid_error)?;
            thread::sleep(Duration::from_millis(20));
        }
        thread::sleep(Duration::from_secs(3));
        let actual = self.read_matrix(kb, profile, fn_layer)?;
        if actual != data { return Err("El mapa leído no coincide con el escrito; la copia previa está guardada".into()); }
        Ok(actual)
    }

    fn read_macro(&self, kb: &Keyboard, index: u8) -> Result<MacroData> {
        let mut data = Vec::new();
        for page in 0..4 { data.extend(kb.query(0x8b, &[index, page])?); }
        Ok(macro_decode(data))
    }

    fn write_macro(&self, kb: &Keyboard, index: u8, data: &[u8]) -> Result<MacroData> {
        for page in 0..5 {
            let start = page * 56;
            let end = (start + 56).min(data.len());
            kb.send_advanced(&[0x16, index, page as u8, 56, u8::from(page == 4)], &data[start..end])?;
            thread::sleep(Duration::from_millis(20));
        }
        thread::sleep(Duration::from_secs(3));
        let actual = self.read_macro(kb, index)?;
        if actual.raw != data { return Err("La macro leída no coincide con la escrita; se guardó la copia anterior".into()); }
        Ok(actual)
    }
}
