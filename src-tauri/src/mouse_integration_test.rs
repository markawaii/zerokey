// Compiled only for unit tests; production always uses the real system bus and sysfs.
use super::*;

#[test]
#[ignore = "Run through tests/run_mouse_integration.py on a private D-Bus session"]
fn private_bus_round_trip() -> Result<()> {
    if std::env::var("ZEROKEY_MOCK_DBUS").as_deref() != Ok("1") {
        return Err("This test requires the private-bus launcher".into());
    }
    let root =
        std::path::PathBuf::from(std::env::var_os("ZEROKEY_TEST_ROOT").ok_or("Missing test root")?);
    let forbidden = format!("unix:path={}", root.join("system-bus-disabled").display());
    if std::env::var("DBUS_SYSTEM_BUS_ADDRESS").as_deref() != Ok(forbidden.as_str()) {
        return Err("The real system bus must be disabled for this test".into());
    }
    let hidraw = root.join("hidraw");
    let generation = root.join("generation-1");
    let power = root.join("power");
    fs::create_dir_all(hidraw.join("hidraw0")).map_err(err)?;
    fs::create_dir_all(&generation).map_err(err)?;
    fs::create_dir_all(power.join("hidpp_battery_0")).map_err(err)?;
    fs::write(generation.join("uevent"), "HID_UNIQ=A1B2C3D4\n").map_err(err)?;
    std::os::unix::fs::symlink(&generation, hidraw.join("hidraw0/device")).map_err(err)?;
    fs::write(power.join("hidpp_battery_0/serial_number"), "a1-b2-c3-d4").map_err(err)?;
    fs::write(power.join("hidpp_battery_0/capacity"), "37").map_err(err)?;
    fs::write(power.join("hidpp_battery_0/status"), "Discharging").map_err(err)?;
    let client = Client::with_connection(
        Connection::new_session().map_err(err)?,
        hidraw.clone(),
        power,
    )?;
    let model=std::env::var("ZEROKEY_MOCK_MODEL").unwrap_or_else(|_|"usb:046d:c094:0".into());
    let _:()=client.conn.with_proxy("org.freedesktop.ratbag1", "/org/freedesktop/ratbag1", std::time::Duration::from_secs(2))
        .method_call("org.zerokey.MockControl","SetModel",(model.clone(),)).map_err(err)?;
    let devices = client.devices()?;
    let device = devices.first().ok_or("No mock device")?;
    if device.name != "ZeroKey private-bus fixture" {
        return Err("Refusing to change a non-fixture device".into());
    }
    assert_eq!(
        client.status(&device.identity)?.battery.unwrap().percentage,
        Some(37)
    );
    assert_eq!(device.identity.model,model);
    let (model_id,transport)=model_spec(&model).ok_or("Unsupported fixture")?;
    assert_eq!(device.model_id,model_id);assert_eq!(device.transport,transport);
    let history = root.join("history");
    let baseline = client.read(&device.identity)?;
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
        let applied = client.apply(&device.identity, change, &history, false)?;
        assert_ne!(
            serde_json::to_value(&baseline.profiles).unwrap(),
            serde_json::to_value(&applied.state.profiles).unwrap()
        );
        assert!(std::path::Path::new(&applied.backup).is_file());
        client.apply(&device.identity, applied.inverse, &history, true)?;
    }
    let enabled = client.apply(
        &device.identity,
        MouseChange::Enabled {
            profile: 1,
            enabled: true,
        },
        &history,
        false,
    )?;
    let activated = client.apply(
        &device.identity,
        MouseChange::ActiveProfile { profile: 1 },
        &history,
        false,
    )?;
    assert!(activated
        .state
        .profiles
        .iter()
        .any(|p| p.index == 1 && p.active));
    client.apply(&device.identity, activated.inverse, &history, true)?;
    client.apply(&device.identity, enabled.inverse, &history, true)?;
    let restored = client.read(&device.identity)?;
    assert_eq!(
        serde_json::to_value(&baseline.profiles).unwrap(),
        serde_json::to_value(&restored.profiles).unwrap()
    );
    let _: () = client
        .conn
        .with_proxy(
            "org.freedesktop.ratbag1",
            "/org/freedesktop/ratbag1",
            std::time::Duration::from_secs(2),
        )
        .method_call("org.zerokey.MockControl", "FailNext", ())
        .map_err(|e| e.to_string())?;
    assert!(client
        .apply(
            &device.identity,
            MouseChange::Rate {
                profile: 0,
                rate: 250
            },
            &history,
            false
        )
        .is_err());
    let after_error = client.read(&device.identity)?;
    assert_eq!(
        serde_json::to_value(&baseline.profiles).unwrap(),
        serde_json::to_value(&after_error.profiles).unwrap()
    );
    let _: () = client
        .conn
        .with_proxy(
            "org.freedesktop.ratbag1",
            "/org/freedesktop/ratbag1",
            std::time::Duration::from_secs(2),
        )
        .method_call("org.zerokey.MockControl", "IgnoreNext", ())
        .map_err(|e| e.to_string())?;
    let ignored = client
        .apply(
            &device.identity,
            MouseChange::Rate {
                profile: 0,
                rate: 500,
            },
            &history,
            false,
        )
        .err()
        .ok_or("Ignored write was incorrectly accepted")?;
    assert!(ignored.contains("did not confirm"));
    assert_eq!(
        serde_json::to_value(&baseline.profiles).unwrap(),
        serde_json::to_value(client.read(&device.identity)?.profiles).unwrap()
    );
    let mut replaced = device.identity.clone();
    replaced.connection.push_str("-replacement");
    assert!(client.read(&replaced).is_err());
    let generation2 = root.join("generation-2");
    fs::create_dir_all(&generation2).map_err(err)?;
    fs::write(generation2.join("uevent"), "HID_UNIQ=A1B2C3D4\n").map_err(err)?;
    fs::remove_file(hidraw.join("hidraw0/device")).map_err(err)?;
    std::os::unix::fs::symlink(generation2, hidraw.join("hidraw0/device")).map_err(err)?;
    assert!(client.read(&device.identity).is_err());
    assert!(client.status(&device.identity).is_err());
    Ok(())
}
