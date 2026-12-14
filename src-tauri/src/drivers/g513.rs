//! Logitech G513: per-key RGB over HID++ output reports. Delivery only, no
//! readback; the last values sent are kept in memory.
use super::{base_settings, KeyboardDriver};
use crate::{logitech, safety::DeviceCapabilities, Keyboard, Lighting, Result, Settings};

pub struct LogitechG513;

impl KeyboardDriver for LogitechG513 {
    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities { key_remapping: false, macros: false, lighting_readback: false }
    }

    /// Identity comes from the exact VID/PID and vendor endpoint.
    fn read_hw_id(&self, _kb: &Keyboard) -> Result<u32> { Ok(0) }

    fn lighting(&self, kb: &Keyboard) -> Result<Lighting> {
        kb.with_gk6x_state(|st| st.lighting.clone())
    }

    fn settings(&self, kb: &Keyboard) -> Result<Settings> {
        Ok(base_settings(kb, self.lighting(kb)?))
    }

    fn set_lighting(&self, kb: &Keyboard, light: &Lighting, iso: bool) -> Result<Lighting> {
        if !matches!(light.mode, 0 | 1 | 13) || light.brightness > 4 || (light.mode == 13 && light.option != 0) {
            return Err("Ajuste G513 no compatible".into());
        }
        let colors = if light.mode == 13 {
            kb.with_gk6x_state(|st| st.colors.clone())?
        } else { logitech::effect_colors(light)? };
        logitech::send_colors_for_layout(kb, &colors, iso)?;
        kb.with_gk6x_state(|st| st.lighting = light.clone())?;
        Ok(light.clone()) // Delivery only, not hardware readback.
    }

    fn read_colors(&self, kb: &Keyboard) -> Result<Vec<u8>> {
        kb.with_gk6x_state(|st| st.colors.clone())
    }

    fn write_colors(&self, kb: &Keyboard, colors: &[u8], iso: bool) -> Result<Vec<u8>> {
        logitech::send_colors_for_layout(kb, colors, iso)?;
        kb.with_gk6x_state(|st| { st.colors = colors.to_vec(); st.lighting.mode = 13; })?;
        Ok(colors.to_vec())
    }

    fn set_profile(&self, _kb: &Keyboard, _profile: u8) -> Result<Settings> {
        Err("El G513 no admite perfiles con este controlador.".into())
    }
}
