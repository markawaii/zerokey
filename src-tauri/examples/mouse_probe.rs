//! Read-only mouse diagnostics. Optionally save a private baseline snapshot.
use std::io::Write;
fn main() -> Result<(), String> {
    let discovery = zerokey::mouse::discovery();
    if !discovery.available {
        return Err(discovery.error.unwrap_or("ratbagd is unavailable".into()));
    }
    println!("Supported mice: {}", discovery.devices.len());
    for device in discovery.devices {
        let state = zerokey::mouse::read(&device.identity)?;
        println!(
            "{}: {} profiles; connection={}; battery={:?}",
            device.name,
            state.profiles.len(),
            device.transport,
            state.battery
        );
        for profile in &state.profiles {
            println!(
                "Profile {}: active={}, disabled={}, rate={} Hz, DPI levels={}, buttons={}",
                profile.index + 1,
                profile.active,
                profile.disabled,
                profile.report_rate,
                profile.resolutions.len(),
                profile.buttons.len()
            );
            if let Some(res) = profile.resolutions.iter().find(|r| r.active) {
                println!(
                    "  Active DPI: {} × {}; {} supported values",
                    res.dpi[0],
                    res.dpi[1],
                    res.allowed.len()
                );
            }
        }
        if let Some(path) = std::env::args().nth(1) {
            let mut opts = std::fs::OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            let mut file = opts.open(path).map_err(|e| e.to_string())?;
            serde_json::to_writer_pretty(&mut file, &state).map_err(|e| e.to_string())?;
            file.flush().map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            println!("Private baseline saved. No mouse settings were changed.");
        }
    }
    Ok(())
}
