//! Opt-in reversible 7.1 check. Close other headset readers before running.
use std::{
    io::Write,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use zerokey::headset::{HardwareChange, Service, Snapshot};
fn mode(s: &Snapshot) -> Option<bool> {
    s.status.surround.as_ref().map(|r| r.value)
}
fn main() -> Result<(), String> {
    if std::env::var("ZEROKEY_ALLOW_HEADSET_WRITE").as_deref() != Ok("1") {
        return Err(
            "Set ZEROKEY_ALLOW_HEADSET_WRITE=1 to permit a temporary 7.1 change and restoration"
                .into(),
        );
    }
    let devices = zerokey::headset::discover()?;
    if devices.len() != 1 || !devices[0].access_ok {
        return Err("Exactly one accessible Cloud Flight S is required".into());
    }
    let service = Service::default();
    let token = service.start(devices[0].id.clone())?;
    let deadline = Instant::now() + Duration::from_secs(8);
    let before = loop {
        let s = service.snapshot(token, false)?;
        if s.connection == "connected"
            && s.status.powered.as_ref().is_some_and(|r| r.value)
            && mode(&s).is_some()
        {
            break s;
        }
        if Instant::now() > deadline {
            return Err("Headset did not report power and 7.1".into());
        }
        thread::sleep(Duration::from_millis(100));
    };
    let original = mode(&before).unwrap();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("zerokey-headset-baseline-{stamp}.json"));
    let mut options = std::fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(&before).unwrap())
        .map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    println!(
        "Baseline 7.1={original}; private recovery record: {}",
        path.display()
    );
    let changed = service.apply(token, HardwareChange::Surround { enabled: !original });
    // Always attempt the explicit original mode, including after a failed change.
    if let Err(e) = &changed {
        eprintln!("Temporary change: {}: {}", e.code, e.detail);
    }
    let restored = service.apply(token, HardwareChange::Surround { enabled: original });
    service.stop(token)?;
    let restored = restored.map_err(|e| format!("Restoration failed: {}: {}", e.code, e.detail))?;
    if mode(&restored) != Some(original) {
        return Err("Original 7.1 mode not restored".into());
    }
    println!("Original 7.1 mode restored and confirmed: {original}");
    let changed = changed.map_err(|e| {
        format!(
            "Change failed (original mode restored): {}: {}",
            e.code, e.detail
        )
    })?;
    if mode(&changed) != Some(!original) {
        return Err("Temporary mode was not confirmed".into());
    }
    if before.status.muted.as_ref().map(|r| r.value)
        != restored.status.muted.as_ref().map(|r| r.value)
        || before.status.monitoring.as_ref().map(|r| r.value)
            != restored.status.monitoring.as_ref().map(|r| r.value)
        || before.status.game_attenuation.as_ref().map(|r| r.value)
            != restored.status.game_attenuation.as_ref().map(|r| r.value)
        || before.status.chat_attenuation.as_ref().map(|r| r.value)
            != restored.status.chat_attenuation.as_ref().map(|r| r.value)
    {
        return Err("7.1 restored, but another audio state differs from the baseline".into());
    }
    println!(
        "Confirmed 7.1 {original} -> {} -> {original}; microphone, monitoring and mix preserved.",
        !original
    );
    Ok(())
}
