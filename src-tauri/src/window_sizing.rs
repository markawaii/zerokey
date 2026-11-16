//! Native window sizing. GTK content requests keep Wayland's minimum intact.
use tauri::Manager;

pub fn configure(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|config| config.label == "main")
        .ok_or("Main window configuration is missing")?;
    let minimum = tauri::LogicalSize::new(
        config.min_width.unwrap_or(1060.0),
        config.min_height.unwrap_or(600.0),
    );
    let window = app
        .get_webview_window("main")
        .ok_or("Main window is missing")?;
    window.set_min_size(Some(minimum))?;
    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::WidgetExt;
        // GTK's toplevel size includes client-side decorations and shadows.
        // Request the usable content minimum independently of those decorations.
        window
            .default_vbox()?
            .set_size_request(minimum.width.ceil() as i32, minimum.height.ceil() as i32);
    }
    #[cfg(debug_assertions)]
    if let Some(path) = std::env::var_os("ZEROKEY_CHECK_WINDOW_MINIMUM") {
        check_native_minimum(window, minimum, path.into());
    }
    Ok(())
}

// Opt-in check against the actual native window, never browser emulation.
#[cfg(debug_assertions)]
fn check_native_minimum(
    window: tauri::WebviewWindow,
    minimum: tauri::LogicalSize<f64>,
    path: std::path::PathBuf,
) {
    std::thread::spawn(move || {
        let result = (|| -> Result<serde_json::Value, String> {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let original = window.inner_size().map_err(|e| e.to_string())?;
            let result = (|| -> Result<Vec<serde_json::Value>, String> {
                let mut checks = Vec::new();
                for (width, height) in [(640.0, 360.0), (900.0, 780.0), (1200.0, 420.0)] {
                    window
                        .set_size(tauri::LogicalSize::new(width, height))
                        .map_err(|e| e.to_string())?;
                    std::thread::sleep(std::time::Duration::from_millis(800));
                    let scale = window.scale_factor().map_err(|e| e.to_string())?;
                    let actual = window
                        .inner_size()
                        .map_err(|e| e.to_string())?
                        .to_logical::<f64>(scale);
                    #[cfg(target_os = "linux")]
                    let content = {
                        let (sender, receiver) = std::sync::mpsc::channel();
                        let target = window.clone();
                        window
                            .run_on_main_thread(move || {
                                use gtk::prelude::WidgetExt;
                                let size = target
                                    .default_vbox()
                                    .map(|widget| {
                                        (widget.allocated_width(), widget.allocated_height())
                                    })
                                    .map_err(|e| e.to_string());
                                let _ = sender.send(size);
                            })
                            .map_err(|e| e.to_string())?;
                        let (w, h) = receiver
                            .recv_timeout(std::time::Duration::from_secs(3))
                            .map_err(|e| e.to_string())??;
                        tauri::LogicalSize::new(w as f64, h as f64)
                    };
                    #[cfg(not(target_os = "linux"))]
                    let content = actual;
                    checks.push(serde_json::json!({"requested":[width,height],"native_inner":[actual.width,actual.height],"content":[content.width,content.height],"scale":scale,"passed":content.width>=minimum.width&&content.height>=minimum.height}));
                }
                Ok(checks)
            })();
            window.set_size(original).map_err(|e| e.to_string())?;
            let checks = result?;
            Ok(
                serde_json::json!({"minimum":[minimum.width,minimum.height],"passed":checks.iter().all(|check|check["passed"]==true),"checks":checks}),
            )
        })();
        match result {
            Ok(report) => {
                eprintln!("Native window minimum check: {report}");
                if let Err(error) = super::save_private(&path, &report) {
                    eprintln!("Could not save window check: {error}");
                }
            }
            Err(error) => eprintln!("Native window minimum check failed: {error}"),
        }
    });
}
