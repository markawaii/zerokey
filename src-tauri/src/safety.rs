//! Device selection, feature gates and identity-bound recovery records.
use crate::{advanced::matrix_packets, Lighting, Protocol, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceCapabilities {
    pub key_remapping: bool,
    pub macros: bool,
    pub lighting_readback: bool,
}

impl Protocol {
    pub const fn capabilities(self) -> DeviceCapabilities {
        match self {
            Self::Yc3121 => DeviceCapabilities {
                key_remapping: true,
                macros: true,
                lighting_readback: true,
            },
            Self::SemitekGk6x | Self::LogitechG513 => DeviceCapabilities {
                key_remapping: false,
                macros: false,
                lighting_readback: false,
            },
        }
    }

    pub fn require_key_remapping(self) -> Result<()> {
        if self.capabilities().key_remapping {
            Ok(())
        } else {
            Err(
                "El remapeo de este teclado todavía no está implementado. No se guardó ningún cambio."
                    .into(),
            )
        }
    }

    pub fn require_macros(self) -> Result<()> {
        if self.capabilities().macros {
            Ok(())
        } else {
            Err(
                "Las macros de este teclado todavía no están implementadas. No se guardó ningún cambio."
                    .into(),
            )
        }
    }

    pub fn require_readback(self) -> Result<()> {
        if self.capabilities().lighting_readback {
            Ok(())
        } else {
            Err("Este controlador no permite leer su configuración con este controlador. Las copias y la restauración no están disponibles.".into())
        }
    }
}

/// An explicit target never falls back to another device. Diagnostics may use
/// the only available device, but must reject an ambiguous selection.
pub fn target_index(available: &[&str], requested: Option<&str>) -> Result<usize> {
    match requested {
        Some(uid) => available
            .iter()
            .position(|candidate| *candidate == uid)
            .ok_or_else(|| {
                "El teclado seleccionado se desconectó. Selecciónalo de nuevo en Mis dispositivos."
                    .into()
            }),
        None if available.len() == 1 => Ok(0),
        None if available.is_empty() => Err("Conecta un teclado compatible por cable USB.".into()),
        None => Err(
            "Hay varios teclados conectados. Selecciona explícitamente uno en Mis dispositivos."
                .into(),
        ),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceIdentity {
    pub model_id: String,
    pub usb_id: String,
    pub device_id: u32,
    pub protocol: Protocol,
    pub serial_number: Option<String>,
    // A hidraw path is not a persistent hardware identity. Without a serial,
    // records additionally require the creating application session below.
    pub connection_uid: Option<String>,
}

impl DeviceIdentity {
    pub fn new(
        model_id: &str,
        usb_id: String,
        device_id: u32,
        protocol: Protocol,
        uid: &str,
        serial: Option<&str>,
    ) -> Self {
        let serial_number = serial
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let connection_uid = if serial_number.is_some() {
            None
        } else {
            Some(uid.to_owned())
        };
        Self {
            model_id: model_id.into(),
            usb_id,
            device_id,
            protocol,
            serial_number,
            connection_uid,
        }
    }

    pub fn storage_key(&self) -> Result<String> {
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        Ok(format!("{:x}", Sha256::digest(data)))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Undo {
    Lighting {
        lighting: Lighting,
    },
    Matrix {
        profile: u8,
        fn_layer: bool,
        data: Vec<u8>,
    },
    Colors {
        data: Vec<u8>,
        lighting: Lighting,
    },
    Macro {
        index: u8,
        data: Vec<u8>,
    },
    Profile {
        profile: u8,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UndoRecord {
    pub version: u8,
    pub device: DeviceIdentity,
    pub session_id: Option<String>,
    pub undo: Undo,
}

impl UndoRecord {
    pub fn new(device: DeviceIdentity, session_id: &str, undo: Undo) -> Self {
        let session_id = if device.serial_number.is_none() {
            Some(session_id.to_owned())
        } else {
            None
        };
        Self {
            version: 1,
            device,
            session_id,
            undo,
        }
    }

    pub fn validate(&self, expected: &DeviceIdentity, session_id: &str) -> Result<()> {
        if self.version != 1 || self.device != *expected {
            return Err(
                "La copia no pertenece al teclado seleccionado o tiene un formato incompatible."
                    .into(),
            );
        }
        if expected.serial_number.is_none() && self.session_id.as_deref() != Some(session_id) {
            return Err("Este teclado no informa un número de serie. Por seguridad, solo se restauran cambios de esta ejecución; las copias antiguas se conservan en disco.".into());
        }
        match &self.undo {
            Undo::Lighting { lighting } => {
                expected.protocol.require_readback()?;
                crate::lighting_packet(lighting)?;
            }
            Undo::Matrix {
                profile,
                fn_layer,
                data,
            } => {
                expected.protocol.require_key_remapping()?;
                matrix_packets(*profile, *fn_layer, data)?;
            }
            Undo::Macro { index, data } => {
                expected.protocol.require_macros()?;
                if *index >= 50 || data.len() != 256 {
                    return Err("Copia de macro inválida.".into());
                }
            }
            Undo::Colors { data, lighting } => {
                expected.protocol.require_readback()?;
                if data.len() != 384 {
                    return Err("Copia de colores inválida.".into());
                }
                crate::lighting_packet(lighting)?;
            }
            Undo::Profile { profile } => {
                expected.protocol.require_readback()?;
                if *profile > 2 {
                    return Err("Copia de perfil inválida.".into());
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct StoredUndo {
    pub record: UndoRecord,
    pub path: PathBuf,
}

pub fn store_undo(
    root: &Path,
    device: DeviceIdentity,
    session_id: &str,
    undo: Undo,
) -> Result<StoredUndo> {
    let record = UndoRecord::new(device, session_id, undo);
    record.validate(&record.device, session_id)?;
    let dir = root.join(record.device.storage_key()?);
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).map_err(|e| e.to_string())?;
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let path = dir.join(format!(
        "revertir-{timestamp:020}-{:020}.json",
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(&record).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    Ok(StoredUndo { record, path })
}

pub fn load_undo(root: &Path, device: &DeviceIdentity, session_id: &str) -> Result<StoredUndo> {
    let dir = root.join(device.storage_key()?);
    let path = fs::read_dir(dir).map_err(|_| "No hay una copia identificada para este teclado. Las copias antiguas sin identidad no se restauran automáticamente.")?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json") && p.file_name().is_some_and(|s| s.to_string_lossy().starts_with("revertir-")))
        .max().ok_or("No hay cambios pendientes de restaurar para este teclado.")?;
    let record: UndoRecord = serde_json::from_slice(&fs::read(&path).map_err(|e| e.to_string())?)
        .map_err(|e| format!("La copia no tiene identidad válida: {e}"))?;
    record.validate(device, session_id)?;
    Ok(StoredUndo { record, path })
}

pub fn finish_undo(stored: &StoredUndo) -> Result<()> {
    fs::rename(&stored.path, stored.path.with_extension("restored")).map_err(|e| {
        format!("El cambio se restauró, pero no se pudo marcar la copia como utilizada: {e}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    struct TestDir(PathBuf);
    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "zerokey-recovery-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn device(serial: Option<&str>) -> DeviceIdentity {
        DeviceIdentity::new(
            "x85-pro",
            "3151:4015".into(),
            1724,
            Protocol::Yc3121,
            "/dev/hidraw7",
            serial,
        )
    }
    #[test]
    fn missing_selected_device_never_chooses_another() {
        assert!(target_index(&["keyboard-b"], Some("keyboard-a")).is_err());
        assert_eq!(
            target_index(&["keyboard-b", "keyboard-a"], Some("keyboard-a")).unwrap(),
            1
        );
        assert!(target_index(&["a", "b"], None).is_err());
        assert_eq!(target_index(&["a"], None).unwrap(), 0);
        assert!(target_index(&[], Some("a")).is_err());
    }
    #[test]
    fn gk61x_rejects_unimplemented_hardware_features() {
        let protocol = Protocol::SemitekGk6x;
        assert!(protocol.require_key_remapping().is_err());
        assert!(protocol.require_macros().is_err());
        assert!(protocol.require_readback().is_err());
        assert!(Protocol::Yc3121.require_key_remapping().is_ok());
    }
    #[test]
    fn histories_are_isolated_even_for_two_units_of_the_same_model() {
        let root = TestDir::new();
        let a = device(Some("serial-a"));
        let b = device(Some("serial-b"));
        store_undo(&root.0, a.clone(), "run", Undo::Profile { profile: 0 }).unwrap();
        store_undo(&root.0, b.clone(), "run", Undo::Profile { profile: 2 }).unwrap();
        assert!(matches!(
            load_undo(&root.0, &a, "new-run").unwrap().record.undo,
            Undo::Profile { profile: 0 }
        ));
        assert!(matches!(
            load_undo(&root.0, &b, "new-run").unwrap().record.undo,
            Undo::Profile { profile: 2 }
        ));
        let mut replaced = load_undo(&root.0, &a, "run").unwrap();
        replaced.record.device = b;
        fs::write(
            &replaced.path,
            serde_json::to_vec(&replaced.record).unwrap(),
        )
        .unwrap();
        assert!(load_undo(&root.0, &a, "run").is_err());
    }
    #[test]
    fn anonymous_paths_cannot_authorize_recovery_after_restart() {
        let root = TestDir::new();
        let a = device(None);
        let stored =
            store_undo(&root.0, a.clone(), "old-run", Undo::Profile { profile: 1 }).unwrap();
        assert!(load_undo(&root.0, &a, "old-run").is_ok());
        assert!(load_undo(&root.0, &a, "new-run").is_err());
        let mut another_port = a.clone();
        another_port.connection_uid = Some("/dev/hidraw8".into());
        assert!(stored.record.validate(&another_port, "old-run").is_err());
    }
    #[test]
    fn legacy_records_are_preserved_but_never_guessed() {
        let root = TestDir::new();
        let a = device(Some("serial"));
        fs::write(
            root.0.join("revertir-old.json"),
            br#"{"Profile":{"profile":2}}"#,
        )
        .unwrap();
        assert!(load_undo(&root.0, &a, "run").is_err());
        assert!(root.0.join("revertir-old.json").exists());
        let stored = store_undo(&root.0, a.clone(), "run", Undo::Profile { profile: 1 }).unwrap();
        fs::write(&stored.path, br#"{"Profile":{"profile":2}}"#).unwrap();
        assert!(load_undo(&root.0, &a, "run").is_err());
    }
    #[test]
    fn only_successfully_restored_records_are_consumed() {
        let root = TestDir::new();
        let a = device(Some("serial"));
        let first = store_undo(&root.0, a.clone(), "run", Undo::Profile { profile: 0 }).unwrap();
        let last = store_undo(&root.0, a.clone(), "run", Undo::Profile { profile: 1 }).unwrap();
        assert_eq!(load_undo(&root.0, &a, "run").unwrap().path, last.path);
        finish_undo(&last).unwrap();
        assert_eq!(load_undo(&root.0, &a, "run").unwrap().path, first.path);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&first.path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
    }
}
