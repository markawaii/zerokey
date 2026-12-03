//! Local desktop preferences. Autostart is read from the OS, never inferred here.
use serde::{Deserialize, Serialize};
use std::{io::Write, path::Path};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Preferences {
    pub onboarding_completed: bool,
    pub close_to_tray: bool,
}

impl Preferences {
    pub fn load(path: &Path) -> Result<Self, String> {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| format!("No se pudo leer la configuración: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("No se pudo leer la configuración: {e}")),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let directory = path.parent().ok_or("Ruta de configuración no válida")?;
        std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
        // Persist replaces the file atomically on Unix and Windows. A failed write
        // must not destroy the previous preference or mark onboarding complete.
        let mut file = tempfile::NamedTempFile::new_in(directory).map_err(|e| e.to_string())?;
        file.write_all(&serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        file.as_file().sync_all().map_err(|e| e.to_string())?;
        file.persist(path).map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_launch_opts_out_and_completion_survives_reopen() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("config/preferences.json");
        assert_eq!(Preferences::load(&path).unwrap(), Preferences::default());
        let saved = Preferences {
            onboarding_completed: true,
            close_to_tray: false,
        };
        saved.save(&path).unwrap();
        assert_eq!(Preferences::load(&path).unwrap(), saved);
        Preferences {
            close_to_tray: true,
            ..saved
        }
        .save(&path)
        .unwrap();
        assert!(Preferences::load(&path).unwrap().close_to_tray);
    }

    #[test]
    fn corrupt_preferences_are_reported_without_overwriting_them() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("preferences.json");
        std::fs::write(&path, "broken").unwrap();
        assert!(Preferences::load(&path).is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "broken");
    }

    #[test]
    fn failed_save_preserves_previous_configuration() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("preferences.json");
        std::fs::create_dir(&path).unwrap();
        assert!(Preferences {
            onboarding_completed: true,
            close_to_tray: true
        }
        .save(&path)
        .is_err());
        assert!(path.is_dir());
    }
}
