//! Keyboard driver contract.
//!
//! Each USB protocol implements [`KeyboardDriver`]. [`Keyboard`] keeps the
//! shared checks (feature gates, argument validation, device identity) and
//! delegates the protocol work to the driver returned by [`Protocol::driver`].
//!
//! To add a protocol: add a [`Protocol`] variant, implement this trait in a new
//! module, return it from [`Protocol::driver`] and list the device in
//! `SUPPORTED_DEVICES`. Optional features keep their default implementation,
//! which reports the feature as unavailable without touching the hardware.
use crate::{advanced::MacroData, safety::DeviceCapabilities, Keyboard, Lighting, Protocol, Result, Settings, Snapshot};

mod gk6x;
mod g513;
mod yc3121;

pub const REMAP_UNAVAILABLE: &str = "El remapeo de este teclado todavía no está implementado.";
pub const MACROS_UNAVAILABLE: &str = "Las macros de este teclado todavía no están implementadas.";
pub const SNAPSHOT_UNAVAILABLE: &str = "Este teclado no dispone de una copia leída del hardware.";

pub trait KeyboardDriver: Sync {
    /// Features this driver implements. They gate the interface and the commands.
    fn capabilities(&self) -> DeviceCapabilities;

    /// Read and validate the hardware revision.
    fn read_hw_id(&self, kb: &Keyboard) -> Result<u32>;

    /// Current global lighting, from hardware when the driver can read it.
    fn lighting(&self, kb: &Keyboard) -> Result<Lighting>;

    fn settings(&self, kb: &Keyboard) -> Result<Settings>;

    /// Apply a global effect. `iso` selects the ISO key map where it matters.
    fn set_lighting(&self, kb: &Keyboard, light: &Lighting, iso: bool) -> Result<Lighting>;

    /// 128 RGB triplets indexed by key slot.
    fn read_colors(&self, kb: &Keyboard) -> Result<Vec<u8>>;

    /// Write 128 RGB triplets. The identity check has already run.
    fn write_colors(&self, kb: &Keyboard, colors: &[u8], iso: bool) -> Result<Vec<u8>>;

    /// Activate profile 0–2. The identity check has already run.
    fn set_profile(&self, kb: &Keyboard, profile: u8) -> Result<Settings>;

    fn snapshot(&self, _kb: &Keyboard, _settings: Settings) -> Result<Snapshot> {
        Err(SNAPSHOT_UNAVAILABLE.into())
    }
    fn read_matrix(&self, _kb: &Keyboard, _profile: u8, _fn_layer: bool) -> Result<Vec<u8>> {
        Err(REMAP_UNAVAILABLE.into())
    }
    fn write_matrix(&self, _kb: &Keyboard, _profile: u8, _fn_layer: bool, _data: &[u8]) -> Result<Vec<u8>> {
        Err(REMAP_UNAVAILABLE.into())
    }
    fn read_macro(&self, _kb: &Keyboard, _index: u8) -> Result<MacroData> {
        Err(MACROS_UNAVAILABLE.into())
    }
    /// Write one 256-byte macro slot. The identity check has already run.
    fn write_macro(&self, _kb: &Keyboard, _index: u8, _data: &[u8]) -> Result<MacroData> {
        Err(MACROS_UNAVAILABLE.into())
    }
}

impl Protocol {
    pub fn driver(self) -> &'static dyn KeyboardDriver {
        match self {
            Self::Yc3121 => &yc3121::Yc3121,
            Self::SemitekGk6x => &gk6x::SemitekGk6x,
            Self::LogitechG513 => &g513::LogitechG513,
        }
    }
}

/// Settings fields that come straight from the device table.
pub(crate) fn base_settings(kb: &Keyboard, lighting: Lighting) -> Settings {
    Settings {
        device_uid: kb.uid.clone(),
        model_id: kb.spec.model_id.into(),
        model_name: kb.spec.name.into(),
        vendor: kb.spec.vendor.into(),
        device_id: kb.spec.device_id,
        usb_id: format!("{:04x}:{:04x}", kb.spec.vid, kb.spec.pid),
        firmware: "unknown".into(),
        profile: 0,
        debounce: 0,
        fn_slot: kb.spec.fn_slot,
        has_screen: kb.spec.has_screen,
        has_knob: kb.spec.has_knob,
        sleep_seconds: [0; 4],
        capabilities: kb.spec.protocol.capabilities(),
        lighting,
    }
}

#[cfg(test)]
mod tests {
    use crate::{Protocol, SUPPORTED_DEVICES};

    #[test]
    fn every_supported_device_has_a_driver_matching_its_capabilities() {
        for spec in SUPPORTED_DEVICES {
            let caps = spec.protocol.driver().capabilities();
            assert_eq!(caps, spec.protocol.capabilities(), "{}", spec.model_id);
        }
    }

    #[test]
    fn only_yc3121_implements_remapping_macros_and_readback() {
        for protocol in [Protocol::Yc3121, Protocol::SemitekGk6x, Protocol::LogitechG513] {
            let caps = protocol.driver().capabilities();
            let full = protocol == Protocol::Yc3121;
            assert_eq!((caps.key_remapping, caps.macros, caps.lighting_readback), (full, full, full));
        }
    }
}
