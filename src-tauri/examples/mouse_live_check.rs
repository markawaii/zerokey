//! Opt-in reversible polling-rate check for one explicitly selected physical mouse.
use zerokey::mouse::{self, MouseChange, MouseState};
fn main() -> Result<(), String> {
    if std::env::var("ZEROKEY_ALLOW_MOUSE_WRITE").as_deref() != Ok("1") {
        return Err("Set ZEROKEY_ALLOW_MOUSE_WRITE=1 only for an authorized physical test.".into());
    }
    let path = std::env::args()
        .nth(1)
        .ok_or("Pass an existing private baseline JSON path")?;
    let baseline: MouseState =
        serde_json::from_slice(&std::fs::read(&path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let identity = &baseline.device.identity;
    let before = mouse::read(identity)?;
    if serde_json::to_value(&before.profiles).unwrap()
        != serde_json::to_value(&baseline.profiles).unwrap()
    {
        return Err("Mouse settings changed since the baseline; refusing the test.".into());
    }
    let profile = before
        .profiles
        .iter()
        .find(|p| p.active && !p.disabled)
        .ok_or("No enabled active profile")?;
    let target = profile
        .report_rates
        .iter()
        .copied()
        .find(|rate| *rate == 500 && *rate != profile.report_rate)
        .or_else(|| {
            profile
                .report_rates
                .iter()
                .copied()
                .find(|rate| *rate == 1000 && *rate != profile.report_rate)
        })
        .ok_or("No safe alternate polling rate")?;
    let root = std::path::Path::new(&path)
        .parent()
        .ok_or("Baseline needs a parent directory")?
        .join("mouse-live-check-history");
    let index = profile.index;
    let original = profile.report_rate;
    println!(
        "Testing profile {}: {} Hz -> {} Hz; original DPI and buttons are preserved.",
        index + 1,
        original,
        target
    );
    let tested = mouse::apply(
        identity,
        MouseChange::Rate {
            profile: index,
            rate: target,
        },
        &root,
        false,
    );
    match &tested {
        Ok(applied) => println!(
            "Readback confirmed {} Hz. Backup: {}",
            target, applied.backup
        ),
        Err(e) => eprintln!("Test write reported an error: {e}"),
    };
    // Always restore after attempting the test, including a failed confirmation.
    let restored = mouse::apply(
        identity,
        MouseChange::Rate {
            profile: index,
            rate: original,
        },
        &root,
        true,
    )
    .map_err(|e| {
        format!("RESTORATION FAILED: {e}. Original rate: {original} Hz; baseline: {path}")
    })?;
    if serde_json::to_value(&restored.state.profiles).unwrap()
        != serde_json::to_value(&baseline.profiles).unwrap()
    {
        return Err(format!(
            "Restored rate, but the complete profile readback differs. Baseline: {path}"
        ));
    }
    println!(
        "RESTORED: all five profile configurations match the baseline. Restoration backup: {}",
        restored.backup
    );
    tested.map(|_| ())
}
