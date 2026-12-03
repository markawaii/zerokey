//! Tray lifecycle and OS autostart. No shell commands or startup changes at setup.
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};
#[cfg(target_os = "windows")]
use tauri_plugin_autostart::ManagerExt;
use zerokey::preferences::Preferences;

const TRAY_ID: &str = "zerokey-tray";
struct DesktopState {
    preferences: Preferences,
    warning: Option<String>,
}

#[derive(serde::Serialize)]
pub struct DesktopPreferences {
    #[serde(flatten)]
    preferences: Preferences,
    autostart: bool,
    warning: Option<String>,
}

pub fn show_main(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Err(error) = window
            .show()
            .and_then(|_| window.unminimize())
            .and_then(|_| window.set_focus())
        {
            eprintln!("Could not restore ZeroKey: {error}");
        }
    }
}

fn tray_host_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        let Ok(bus) = dbus::blocking::Connection::new_session() else {
            return false;
        };
        let proxy = bus.with_proxy(
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            std::time::Duration::from_millis(700),
        );
        let result: Result<(bool,), _> = proxy.method_call(
            "org.freedesktop.DBus",
            "NameHasOwner",
            ("org.kde.StatusNotifierWatcher",),
        );
        result.map(|value| value.0).unwrap_or(false)
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

fn check_tray_support() -> Result<(), String> {
    if !tray_host_available() {
        return Err("No hay una bandeja del sistema disponible. En GNOME, habilita el soporte AppIndicator antes de activar esta opción.".into());
    }
    #[cfg(target_os = "linux")]
    {
        // The tray dependency panics if both libraries are absent. Check before
        // calling it so an optional setting cannot terminate the application.
        let available = [c"libayatana-appindicator3.so.1", c"libappindicator3.so.1"]
            .iter()
            .any(|name| unsafe {
                let handle = libc::dlopen(name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
                if handle.is_null() {
                    false
                } else {
                    libc::dlclose(handle);
                    true
                }
            });
        if !available {
            return Err(
                "Falta la biblioteca AppIndicator del sistema para mostrar el icono de bandeja."
                    .into(),
            );
        }
    }
    Ok(())
}

fn tray_visible(app: &tauri::AppHandle, visible: bool) -> Result<(), String> {
    if visible {
        check_tray_support()?;
    }
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        return tray.set_visible(visible).map_err(|e| e.to_string());
    }
    if !visible {
        return Ok(());
    }
    let open = MenuItem::with_id(
        app,
        "zerokey-open",
        "Abrir ZeroKey / Open ZeroKey",
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let quit = MenuItem::with_id(app, "zerokey-quit", "Salir / Quit", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let menu = Menu::with_items(app, &[&open, &quit]).map_err(|e| e.to_string())?;
    let icon = app
        .default_window_icon()
        .ok_or("No se encontró el icono de ZeroKey")?
        .clone();
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("ZeroKey")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "zerokey-open" => show_main(app),
            // Exit bypasses close-to-tray and reaches the existing DSP cleanup.
            "zerokey-quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show_main(tray.app_handle());
            }
        })
        .build(app)
        .map_err(|e| format!("No se pudo crear el icono de bandeja: {e}"))?;
    Ok(())
}

pub fn setup(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let path = app.path().app_config_dir()?.join("preferences.json");
    let (mut preferences, mut warning) = match Preferences::load(&path) {
        Ok(value) => (value, None),
        Err(error) => (Preferences::default(), Some(error)),
    };
    if preferences.close_to_tray {
        if let Err(error) = tray_visible(app.handle(), true) {
            // Never hide the only window if a usable tray could not be created.
            preferences.close_to_tray = false;
            warning = Some(error);
        }
    }
    app.manage(Mutex::new(DesktopState {
        preferences,
        warning,
    }));
    Ok(())
}

pub fn close_to_tray(window: &tauri::Window, event: &tauri::WindowEvent) {
    if window.label() != "main" {
        return;
    }
    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        let Some(state) = window.app_handle().try_state::<Mutex<DesktopState>>() else {
            return;
        };
        let enabled = state
            .lock()
            .map(|s| s.preferences.close_to_tray)
            .unwrap_or(false);
        if enabled && window.app_handle().tray_by_id(TRAY_ID).is_some() && tray_host_available() {
            // If hiding fails, allow an ordinary close instead of trapping the user.
            if window.hide().is_ok() {
                api.prevent_close();
            }
        }
    }
}

fn autostart_enabled(app: &tauri::AppHandle) -> Result<bool, String> {
    #[cfg(target_os = "linux")]
    {
        zerokey::autostart::is_enabled(
            &app.path()
                .config_dir()
                .map_err(|e| e.to_string())?
                .join("autostart/io.zerokey.app.desktop"),
        )
    }
    #[cfg(target_os = "windows")]
    {
        app.autolaunch().is_enabled().map_err(|e| e.to_string())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = app;
        Ok(false)
    }
}

fn set_autostart(app: &tauri::AppHandle, enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let executable = app
            .env()
            .appimage
            .map(std::path::PathBuf::from)
            .unwrap_or(std::env::current_exe().map_err(|e| e.to_string())?);
        zerokey::autostart::set_enabled(
            &app.path()
                .config_dir()
                .map_err(|e| e.to_string())?
                .join("autostart/io.zerokey.app.desktop"),
            &executable,
            enabled,
        )
    }
    #[cfg(target_os = "windows")]
    {
        if enabled {
            app.autolaunch().enable()
        } else {
            app.autolaunch().disable()
        }
        .map_err(|e| e.to_string())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        let _ = (app, enabled);
        Err("El inicio automático solo está disponible en Linux y Windows".into())
    }
}

#[tauri::command]
pub fn read_desktop_preferences(app: tauri::AppHandle) -> Result<DesktopPreferences, String> {
    let state = app.state::<Mutex<DesktopState>>();
    let state = state.lock().map_err(|e| e.to_string())?;
    Ok(DesktopPreferences {
        preferences: state.preferences.clone(),
        autostart: autostart_enabled(&app)?,
        warning: state.warning.clone(),
    })
}

#[tauri::command]
pub fn save_desktop_preferences(
    app: tauri::AppHandle,
    close_to_tray: bool,
    autostart: bool,
) -> Result<DesktopPreferences, String> {
    let state = app.state::<Mutex<DesktopState>>();
    let mut state = state.lock().map_err(|e| e.to_string())?;
    let old = state.preferences.clone();
    let old_autostart = autostart_enabled(&app)?;
    let path = app
        .path()
        .app_config_dir()
        .map_err(|e| e.to_string())?
        .join("preferences.json");
    let next = Preferences {
        onboarding_completed: true,
        close_to_tray,
    };
    tray_visible(&app, close_to_tray)?;
    let apply = (|| -> Result<(), String> {
        if autostart != old_autostart {
            set_autostart(&app, autostart)?;
        }
        if autostart_enabled(&app)? != autostart {
            return Err("El sistema no confirmó el cambio de inicio automático".into());
        }
        next.save(&path)
    })();
    if let Err(error) = apply {
        let rollback = if autostart == old_autostart {
            Ok(())
        } else {
            set_autostart(&app, old_autostart)
        };
        let tray_rollback = tray_visible(&app, old.close_to_tray);
        return Err(format!(
            "No se guardó la configuración: {error}{}{}",
            rollback
                .err()
                .map(|e| format!(". No se pudo restaurar el inicio automático: {e}"))
                .unwrap_or_default(),
            tray_rollback
                .err()
                .map(|e| format!(". No se pudo restaurar la bandeja: {e}"))
                .unwrap_or_default()
        ));
    }
    state.preferences = next.clone();
    state.warning = None;
    Ok(DesktopPreferences {
        preferences: next,
        autostart,
        warning: None,
    })
}
