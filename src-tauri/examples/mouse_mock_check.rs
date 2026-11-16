//! Run only with tests/ratbagd_mock.py on an isolated D-Bus session.
#[cfg(target_os = "linux")]
fn main() -> Result<(), String> {
    use zerokey::mouse::{self, MouseChange, MouseMapping};
    let session = std::env::var("DBUS_SESSION_BUS_ADDRESS").map_err(|e| e.to_string())?;
    if std::env::var("ZEROKEY_MOCK_DBUS").as_deref() != Ok("1")
        || std::env::var("DBUS_SYSTEM_BUS_ADDRESS").as_deref() != Ok(session.as_str())
    {
        return Err("This test requires the isolated mock D-Bus service.".into());
    }
    let devices = mouse::discovery();
    let device = devices
        .devices
        .first()
        .ok_or_else(|| devices.error.unwrap_or("No fixture".into()))?;
    if device.name != "ZeroKey private-bus fixture" {
        return Err("Refusing to modify a real mouse.".into());
    }
    let baseline = mouse::read(&device.identity)?;
    let root = std::env::temp_dir().join(format!("zerokey-mouse-mock-{}", std::process::id()));
    for change in [
        MouseChange::Dpi {
            profile: 0,
            resolution: 1,
            dpi: [1600, 1600],
        },
        MouseChange::Rate {
            profile: 0,
            rate: 500,
        },
        MouseChange::Button {
            profile: 0,
            button: 3,
            mapping: MouseMapping {
                action_type: 4,
                value: 0,
                events: vec![[1, 29], [1, 33], [3, 50], [2, 33], [2, 29]],
            },
        },
        MouseChange::Enabled {
            profile: 1,
            enabled: true,
        },
        MouseChange::ActiveResolution {
            profile: 0,
            resolution: 0,
        },
    ] {
        let applied = mouse::apply(&device.identity, change, &root, false)?;
        assert_ne!(
            serde_json::to_value(&baseline.profiles).unwrap(),
            serde_json::to_value(&applied.state.profiles).unwrap()
        );
        assert!(std::path::Path::new(&applied.backup).is_file());
        mouse::apply(&device.identity, applied.inverse, &root, true)?;
    }
    let enabled = mouse::apply(
        &device.identity,
        MouseChange::Enabled {
            profile: 1,
            enabled: true,
        },
        &root,
        false,
    )?;
    let activated = mouse::apply(
        &device.identity,
        MouseChange::ActiveProfile { profile: 1 },
        &root,
        false,
    )?;
    assert!(activated
        .state
        .profiles
        .iter()
        .any(|p| p.index == 1 && p.active));
    mouse::apply(&device.identity, activated.inverse, &root, true)?;
    mouse::apply(&device.identity, enabled.inverse, &root, true)?;
    let restored = mouse::read(&device.identity)?;
    assert_eq!(
        serde_json::to_value(&baseline.profiles).unwrap(),
        serde_json::to_value(&restored.profiles).unwrap()
    );
    let conn = dbus::blocking::Connection::new_system().map_err(|e| e.to_string())?;
    let _: () = conn
        .with_proxy(
            "org.freedesktop.ratbag1",
            "/org/freedesktop/ratbag1",
            std::time::Duration::from_secs(2),
        )
        .method_call("org.zerokey.MockControl", "FailNext", ())
        .map_err(|e| e.to_string())?;
    assert!(mouse::apply(
        &device.identity,
        MouseChange::Rate {
            profile: 0,
            rate: 250
        },
        &root,
        false
    )
    .is_err());
    let after_error = mouse::read(&device.identity)?;
    assert_eq!(
        serde_json::to_value(&baseline.profiles).unwrap(),
        serde_json::to_value(&after_error.profiles).unwrap()
    );
    let _: () = conn
        .with_proxy(
            "org.freedesktop.ratbag1",
            "/org/freedesktop/ratbag1",
            std::time::Duration::from_secs(2),
        )
        .method_call("org.zerokey.MockControl", "IgnoreNext", ())
        .map_err(|e| e.to_string())?;
    let ignored = mouse::apply(
        &device.identity,
        MouseChange::Rate {
            profile: 0,
            rate: 500,
        },
        &root,
        false,
    )
    .err()
    .ok_or("Ignored write was incorrectly accepted")?;
    assert!(ignored.contains("did not confirm"));
    assert_eq!(
        serde_json::to_value(&baseline.profiles).unwrap(),
        serde_json::to_value(mouse::read(&device.identity)?.profiles).unwrap()
    );
    let mut replaced = device.identity.clone();
    replaced.connection.push_str("-replacement");
    assert!(mouse::read(&replaced).is_err());
    std::fs::remove_dir_all(root).map_err(|e| e.to_string())?;
    println!("PASS: real D-Bus serialization for DPI, rate, macro, profile enable, DPI activation and undo; profile activation, ignored writes, Resync failure and device replacement verified. No real mouse was changed.");
    Ok(())
}
#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This integration check is Linux-only.");
}
