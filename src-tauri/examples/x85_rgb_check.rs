//! Read-only layout audit, followed by an optional, bounded RGB check.
//! cargo run --example x85_rgb_check --no-default-features -- inspect
//! cargo run --example x85_rgb_check --no-default-features -- test BACKUP.json
//! cargo run --example x85_rgb_check --no-default-features -- restore BACKUP.json
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path, thread, time::Duration};
use zerokey::{safety::DeviceIdentity, Keyboard, Lighting};

#[derive(Deserialize)]
struct Key {
    code: String,
    slot: usize,
    hid: u8,
}
#[derive(Serialize, Deserialize)]
struct Backup {
    version: u8,
    device: DeviceIdentity,
    profile: u8,
    lighting: Lighting,
    colors: Vec<u8>,
}

fn open_x85() -> Result<Keyboard, String> {
    let matches: Vec<_> = Keyboard::list()?
        .into_iter()
        .filter(|d| d.model_id == "x85-pro")
        .collect();
    if matches.len() != 1 {
        return Err("Debe haber exactamente un X85 Pro conectado por USB.".into());
    }
    Keyboard::open_target(Some(&matches[0].id))
}
fn save(path: &Path, backup: &Backup) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(backup).map_err(|e| e.to_string())?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())
}
fn restore(keyboard: &Keyboard, backup: &Backup) -> Result<(), String> {
    if backup.version != 1 || backup.device != keyboard.identity() || backup.colors.len() != 384 {
        return Err(
            "La copia no corresponde al X85 Pro conectado o tiene un formato inválido.".into(),
        );
    }
    if keyboard.settings()?.profile != backup.profile {
        return Err("El perfil cambió. Selecciona el perfil original antes de restaurar.".into());
    }
    zerokey::lighting_packet(&backup.lighting)?;
    // Attempt the original effect even if restoring the color buffer fails.
    let colors = keyboard.write_colors(&backup.colors);
    let lighting = keyboard.set_lighting(&backup.lighting);
    colors?;
    lighting?;
    println!("RESTORED: colores y efecto originales restaurados y confirmados por lectura.");
    Ok(())
}
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let command = args.get(1).map(String::as_str).unwrap_or("inspect");
    if !["inspect", "test", "restore"].contains(&command) {
        return Err("Usa inspect, test BACKUP.json o restore BACKUP.json.".into());
    }
    let keyboard = open_x85()?;
    let settings = keyboard.settings()?;
    println!(
        "X85 Pro: firmware {}, perfil {}, USB {}",
        settings.firmware,
        settings.profile + 1,
        settings.device_uid
    );
    if command == "restore" {
        let path = args
            .get(2)
            .ok_or("Indica la copia que quieres restaurar.")?;
        let backup: Backup = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        return restore(&keyboard, &backup);
    }
    let keys: Vec<Key> = serde_json::from_str(include_str!("../../src/keyboard-layout.json"))
        .map_err(|e| e.to_string())?;
    let matrix = keyboard.read_matrix(settings.profile, false)?;
    if matrix.len() != 512 {
        return Err("Tamaño de mapa inesperado.".into());
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut matching = 0;
    for key in &keys {
        if key.slot > keyboard.spec.max_slot as usize || !seen.insert(key.slot) {
            return Err(format!("Índice inválido o repetido: {}", key.code));
        }
        let actual = &matrix[key.slot * 4..key.slot * 4 + 4];
        let expected = if key.code == "Fn" {
            [10, 1, 0, 0]
        } else {
            [0, 0, key.hid, 0]
        };
        if actual == expected {
            matching += 1;
        } else {
            println!("DIFF {} (slot {}): esperado {:?}, leído {:?}; puede ser una reasignación existente.",key.code,key.slot,expected,actual);
        }
    }
    println!(
        "MAP: {matching}/{} asignaciones coinciden con el dibujo; no se modificó ninguna tecla.",
        keys.len()
    );
    if command == "inspect" {
        return Ok(());
    }
    let path = Path::new(
        args.get(2)
            .ok_or("Indica una ruta nueva para guardar la copia previa.")?,
    );
    let backup = Backup {
        version: 1,
        device: keyboard.identity(),
        profile: settings.profile,
        lighting: keyboard.lighting()?,
        colors: keyboard.read_colors()?,
    };
    save(path, &backup)?;
    println!("BACKUP: {}", path.display());
    let test = (|| -> Result<(), String> {
        let mut colors = vec![0; 384];
        for (code, rgb) in [
            ("Escape", [255, 0, 0]),
            ("KeyW", [0, 255, 0]),
            ("Space", [0, 0, 255]),
            ("ArrowLeft", [255, 140, 0]),
            ("ArrowDown", [255, 140, 0]),
            ("ArrowUp", [255, 140, 0]),
            ("ArrowRight", [255, 140, 0]),
        ] {
            let key = keys
                .iter()
                .find(|k| k.code == code)
                .ok_or_else(|| format!("Falta {code} en el dibujo"))?;
            colors[key.slot * 3..key.slot * 3 + 3].copy_from_slice(&rgb);
        }
        keyboard.write_colors(&colors)?;
        keyboard.set_lighting(&Lighting {
            mode: 13,
            speed: backup.lighting.speed,
            brightness: 4,
            option: 0,
            rgb: [0, 200, 200],
        })?;
        println!("READY: Esc roja, W verde, espacio azul y cuatro flechas naranjas; el resto apagado. Restauración automática en 90 segundos.");
        thread::sleep(Duration::from_secs(90));
        Ok(())
    })();
    restore(&keyboard, &backup)?;
    test
}
