//! Semitek GK6x controller (Skyloong GK61X Wired). Writes only: the keyboard
//! does not report its lighting, so the last values sent are kept in memory.
use super::{base_settings, KeyboardDriver};
use crate::{lighting_packet, safety::DeviceCapabilities, Keyboard, Lighting, Result, Settings};

/// Model id reported by the GK61X revisions seen so far, used when it does not answer.
const DEFAULT_HW_ID: u32 = 656801922;

pub struct SemitekGk6x;

impl KeyboardDriver for SemitekGk6x {
    fn capabilities(&self) -> DeviceCapabilities {
        DeviceCapabilities { key_remapping: false, macros: false, lighting_readback: false }
    }

    fn read_hw_id(&self, kb: &Keyboard) -> Result<u32> {
        let _ = kb.gk6x_exchange(0x01, 0x09, &[]);
        if let Ok(resp) = kb.gk6x_exchange(0x01, 0x08, &[]) {
            let model_id = u32::from_le_bytes([resp[8], resp[9], resp[10], resp[11]]);
            if model_id != 0 { return Ok(model_id); }
        }
        Ok(DEFAULT_HW_ID)
    }

    fn lighting(&self, kb: &Keyboard) -> Result<Lighting> {
        kb.with_gk6x_state(|st| st.lighting.clone())
    }

    fn settings(&self, kb: &Keyboard) -> Result<Settings> {
        let mut hw_id = DEFAULT_HW_ID;
        let mut fw_major = 4u8;
        let mut fw_minor = 3u8;
        if let Ok(id) = self.read_hw_id(kb) {
            hw_id = id;
            if let Ok(fw_resp) = kb.gk6x_exchange(0x01, 0x01, &[]) {
                fw_minor = fw_resp[12];
                fw_major = fw_resp[13];
            }
            let _ = kb.gk6x_exchange(0x01, 0x02, &[]);
        }
        let st = kb.with_gk6x_state(|st| st.clone())?;
        Ok(Settings {
            device_id: hw_id,
            firmware: format!("{}.{:02}", fw_major, fw_minor),
            profile: st.profile,
            debounce: 1,
            has_screen: false,
            has_knob: false,
            ..base_settings(kb, st.lighting.clone())
        })
    }

    fn set_lighting(&self, kb: &Keyboard, light: &Lighting, _iso: bool) -> Result<Lighting> {
        let _ = lighting_packet(light)?;
        kb.check_id()?;
        let (layer, saved_colors) = kb.with_gk6x_state(|st| (st.profile + 1, st.colors.clone()))?;
        if light.mode == 13 {
            kb.gk6x_write_static_lighting(layer, &saved_colors)?;
        } else {
            kb.gk6x_write_dynamic_lighting(layer, light)?;
        }
        kb.with_gk6x_state(|st| st.lighting = light.clone())?;
        Ok(light.clone())
    }

    fn read_colors(&self, kb: &Keyboard) -> Result<Vec<u8>> {
        kb.with_gk6x_state(|st| st.colors.clone())
    }

    fn write_colors(&self, kb: &Keyboard, colors: &[u8], _iso: bool) -> Result<Vec<u8>> {
        let layer = kb.with_gk6x_state(|st| st.profile + 1)?;
        kb.gk6x_write_static_lighting(layer, colors)?;
        kb.with_gk6x_state(|st| { st.colors = colors.to_vec(); st.lighting.mode = 13; })?;
        Ok(colors.to_vec())
    }

    fn set_profile(&self, kb: &Keyboard, profile: u8) -> Result<Settings> {
        // GK6X layers: Profile 0 = Base (1), Profile 1 = Layer1 (2), Profile 2 = Layer2 (3)
        kb.gk6x_write_stream(0x0b, profile + 1, 0, &[], false)?;
        kb.with_gk6x_state(|st| st.profile = profile)?;
        self.settings(kb)
    }
}
