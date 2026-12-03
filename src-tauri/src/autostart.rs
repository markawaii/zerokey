//! Linux XDG autostart entry owned by ZeroKey. No changes occur on app startup.
use std::{io::Write, path::Path};

pub fn is_enabled(path: &Path) -> Result<bool, String> {
    let contents = match std::fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.to_string()),
    };
    let mut in_entry = false;
    let mut hidden = false;
    let mut enabled = true;
    let mut executable = false;
    for line in contents.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            match key.trim() {
                "Hidden" => hidden = value.trim() == "true",
                "X-GNOME-Autostart-enabled" => enabled = value.trim() != "false",
                "Exec" => executable = !value.trim().is_empty(),
                _ => {}
            }
        }
    }
    Ok(executable && enabled && !hidden)
}

fn quoted_executable(executable: &Path) -> Result<String, String> {
    let value = executable
        .to_str()
        .ok_or("La ruta de ZeroKey no es UTF-8")?;
    if !executable.is_absolute() || value.chars().any(|c| c.is_control() || c == '=') {
        return Err("La ruta de ZeroKey no permite registrar el inicio automático".into());
    }
    // Exec has two escape layers: desktop-entry string escapes and argument
    // quoting. Percent signs are literal, never desktop-entry field codes.
    let mut quoted = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => quoted.push_str("\\\\\\\\"),
            '"' | '`' | '$' => {
                quoted.push_str("\\\\");
                quoted.push(character);
            }
            '%' => quoted.push_str("%%"),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    Ok(quoted)
}

pub fn set_enabled(path: &Path, executable: &Path, enabled: bool) -> Result<(), String> {
    if !enabled {
        return match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        };
    }
    let quoted = quoted_executable(executable)?;
    let directory = path.parent().ok_or("Ruta de inicio automático no válida")?;
    std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let contents = format!("[Desktop Entry]\nType=Application\nVersion=1.0\nName=ZeroKey\nExec={quoted}\nTerminal=false\nStartupNotify=false\nX-GNOME-Autostart-enabled=true\n");
    let mut file = tempfile::NamedTempFile::new_in(directory).map_err(|e| e.to_string())?;
    file.write_all(contents.as_bytes())
        .map_err(|e| e.to_string())?;
    file.as_file().sync_all().map_err(|e| e.to_string())?;
    file.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_is_reversible_and_external_disable_is_respected() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("autostart/io.zerokey.app.desktop");
        assert!(!is_enabled(&path).unwrap());
        set_enabled(&path, Path::new("/opt/ZeroKey/zerokey"), true).unwrap();
        assert!(is_enabled(&path).unwrap());
        let original = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, format!("{original}Hidden=true\n")).unwrap();
        assert!(!is_enabled(&path).unwrap());
        std::fs::write(&path, original.replace("enabled=true", "enabled=false")).unwrap();
        assert!(!is_enabled(&path).unwrap());
        set_enabled(&path, Path::new("/opt/ZeroKey/zerokey"), false).unwrap();
        assert!(!path.exists());
    }
    #[test]
    fn invalid_executable_cannot_create_a_new_desktop_entry() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("autostart/io.zerokey.app.desktop");
        assert!(set_enabled(&path, Path::new("/tmp/app\nHidden=false"), true).is_err());
        assert!(!path.exists());
    }
    #[test]
    fn quoted_path_preserves_spaces_and_escapes_field_codes() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("entry.desktop");
        set_enabled(&path, Path::new("/opt/my app %u/$user/zero\"key"), true).unwrap();
        let contents = std::fs::read_to_string(path).unwrap();
        assert!(contents.contains("Exec=\"/opt/my app %%u/\\\\$user/zero\\\\\"key\"\n"));
    }
}
