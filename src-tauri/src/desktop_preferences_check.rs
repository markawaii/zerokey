//! Opt-in Linux native smoke check, enabled only in debug builds and a private
//! D-Bus session with temporary XDG directories (tests/run_desktop_integration.py).
use super::desktop_preferences::{read_desktop_preferences, save_desktop_preferences, show_main};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use tauri::Manager;

fn wait_until(mut ready: impl FnMut() -> bool) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if ready() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    Err("Native window transition timed out".into())
}

pub fn start(app: &tauri::App) {
    let Some(report) = std::env::var_os("ZEROKEY_CHECK_DESKTOP_PREFERENCES") else {
        return;
    };
    let Some(root) = std::env::var_os("ZEROKEY_DESKTOP_TEST_ROOT").map(PathBuf::from) else {
        return;
    };
    // Refuse to modify preferences unless all autostart and config writes are
    // confined to the temporary directory prepared by the test runner.
    if !root.starts_with(std::env::temp_dir())
        || std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) != Some(root.join("config"))
    {
        eprintln!("Desktop smoke check requires isolated XDG directories");
        app.handle().exit(1);
        return;
    }
    let app = app.handle().clone();
    std::thread::spawn(move || {
        if std::env::var("ZEROKEY_DESKTOP_TEST_PHASE").as_deref() == Ok("ordinary-close") {
            let result = (|| -> Result<(), String> {
                let preferences =
                    serde_json::to_value(read_desktop_preferences(app.clone())?).unwrap();
                if preferences["close_to_tray"] != false
                    || preferences["onboarding_completed"] != true
                {
                    return Err("Saved preferences were not restored after restart".into());
                }
                std::fs::write(&report, br#"{"passed":true,"checks":["restart-restores-preferences","ordinary-close-exits"]}"#).map_err(|e| e.to_string())?;
                app.get_webview_window("main")
                    .ok_or("Missing main window")?
                    .close()
                    .map_err(|e| e.to_string())?;
                Ok(())
            })();
            if let Err(error) = result {
                eprintln!("Ordinary close check failed: {error}");
                app.exit(1);
            }
            return;
        }
        let mut checks = Vec::<&str>::new();
        let outcome = (|| -> Result<(), String> {
            let initial = serde_json::to_value(read_desktop_preferences(app.clone())?).unwrap();
            if initial["autostart"] != false
                || initial["close_to_tray"] != false
                || initial["onboarding_completed"] != false
            {
                return Err(format!(
                    "First launch did not default to opt-out: {initial}"
                ));
            }
            checks.push("first-launch-opt-out");
            let enabled =
                serde_json::to_value(save_desktop_preferences(app.clone(), true, true)?).unwrap();
            if enabled["autostart"] != true || enabled["close_to_tray"] != true {
                return Err("Preferences were not enabled".into());
            }
            let desktop_file = root.join("config/autostart/io.zerokey.app.desktop");
            if !desktop_file.is_file() {
                return Err("No autostart desktop entry was created".into());
            }
            checks.push("autostart-registration");
            let config = app
                .path()
                .app_config_dir()
                .map_err(|e| e.to_string())?
                .join("preferences.json");
            let saved = zerokey::preferences::Preferences::load(&config)?;
            if !saved.onboarding_completed || !saved.close_to_tray {
                return Err("Preferences did not persist".into());
            }
            checks.push("preferences-persisted");
            let window = app
                .get_webview_window("main")
                .ok_or("Missing main window")?;
            window.close().map_err(|e| e.to_string())?;
            wait_until(|| window.is_visible().ok() == Some(false))?;
            checks.push("close-hides-native-window");
            show_main(&app);
            wait_until(|| window.is_visible().ok() == Some(true))?;
            checks.push("restore-native-window");
            window.close().map_err(|e| e.to_string())?;
            wait_until(|| window.is_visible().ok() == Some(false))?;
            let mut second =
                std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
                    .env_remove("ZEROKEY_CHECK_DESKTOP_PREFERENCES")
                    .spawn()
                    .map_err(|e| e.to_string())?;
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                if let Some(status) = second.try_wait().map_err(|e| e.to_string())? {
                    if !status.success() {
                        return Err("Second instance did not exit cleanly".into());
                    }
                    break;
                }
                if Instant::now() > deadline {
                    let _ = second.kill();
                    return Err("Second instance did not exit".into());
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            wait_until(|| window.is_visible().ok() == Some(true))?;
            checks.push("single-instance-restores-window");
            // A failed preference write must revert a newly requested OS change.
            save_desktop_preferences(app.clone(), true, false)?;
            std::fs::remove_file(&config).map_err(|e| e.to_string())?;
            std::fs::create_dir(&config).map_err(|e| e.to_string())?;
            if save_desktop_preferences(app.clone(), true, true).is_ok() {
                return Err("Invalid save unexpectedly succeeded".into());
            }
            let after = serde_json::to_value(read_desktop_preferences(app.clone())?).unwrap();
            if after["autostart"] != false {
                return Err("Autostart was not rolled back after a failed save".into());
            }
            checks.push("autostart-rollback-on-save-error");
            std::fs::remove_dir(&config).map_err(|e| e.to_string())?;
            let disabled =
                serde_json::to_value(save_desktop_preferences(app.clone(), false, false)?).unwrap();
            if disabled["autostart"] != false
                || disabled["close_to_tray"] != false
                || desktop_file.exists()
            {
                return Err("Preferences were not disabled".into());
            }
            checks.push("autostart-and-tray-disabled");
            Ok(())
        })();
        let passed = outcome.is_ok();
        let report_value =
            serde_json::json!({"passed":passed,"checks":checks,"error":outcome.err()});
        if let Err(error) =
            std::fs::write(&report, serde_json::to_vec_pretty(&report_value).unwrap())
        {
            eprintln!("Could not save desktop check: {error}");
        }
        // Same exit path used by the tray's Quit item, including DSP shutdown.
        app.exit(if passed { 0 } else { 1 });
    });
}
