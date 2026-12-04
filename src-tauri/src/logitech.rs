//! Experimental G513 (046d:c33c) volatile lighting, no configuration readback.
//! Linux hidraw exposes both 20/64-byte reports on the same physical path.
//! Windows routes reports through separate collections of the same container.
//! Wire-format reference: MatMoul/g810-led src/classes/Keyboard.cpp,
//! getKeyGroupAddress / setKeys / commit. No firmware or stored-effect commands.
use crate::{Lighting, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct Led {
    slot: usize,
    hid: u8,
}

/// Injectable output transport: tests use a recording device, production hidapi.
pub trait OutputTransport {
    fn write_report(&self, report: &[u8]) -> Result<usize>;
}
impl OutputTransport for hidapi::HidDevice {
    fn write_report(&self, report: &[u8]) -> Result<usize> {
        #[cfg(target_os = "windows")]
        {
            windows_write(self, report)?;
            Ok(report.len())
        }
        #[cfg(not(target_os = "windows"))]
        self.write(report).map_err(crate::hid_error)
    }
}

pub fn effect_colors(light: &Lighting) -> Result<Vec<u8>> {
    if !matches!(light.mode, 0 | 1) || light.brightness > 4 || light.option != 7 {
        return Err(
            "G513: solo apagado o color estático, sin multicolor ni efectos animados.".into(),
        );
    }
    let rgb: [u8; 3] = std::array::from_fn(|i| {
        if light.mode == 0 {
            0
        } else {
            (u16::from(light.rgb[i]) * u16::from(light.brightness) / 4) as u8
        }
    });
    Ok((0..384).map(|i| rgb[i % 3]).collect())
}

pub fn color_reports(colors: &[u8]) -> Result<Vec<Vec<u8>>> {
    color_reports_for_layout(colors, false)
}
pub fn color_reports_for_layout(colors: &[u8], iso: bool) -> Result<Vec<Vec<u8>>> {
    if colors.len() != 384 {
        return Err("Se requieren 128 colores RGB".into());
    }
    let mut leds: Vec<Led> = serde_json::from_str(include_str!("../../src/g513-layout.json"))
        .map_err(|e| e.to_string())?;
    if iso {
        // ISO Non-US #/~ and Non-US backslash are distinct HID LED addresses.
        for led in &mut leds { if led.hid == 0x31 { led.hid = 0x32; } }
        leds.push(Led { slot:104, hid:0x64 });
    }
    let mut reports = Vec::new();
    for chunk in leds.chunks(14) {
        let mut report = vec![0u8; 64];
        report[..8].copy_from_slice(&[0x12, 0xff, 0x0c, 0x3a, 0, 1, 0, 0x0e]);
        for (i, led) in chunk.iter().enumerate() {
            let offset = 8 + i * 4;
            report[offset] = led.hid;
            report[offset + 1..offset + 4].copy_from_slice(&colors[led.slot * 3..led.slot * 3 + 3]);
        }
        reports.push(report);
    }
    let mut commit = vec![0; 20];
    commit[..4].copy_from_slice(&[0x11, 0xff, 0x0c, 0x5a]);
    reports.push(commit);
    Ok(reports)
}

pub fn send_colors(transport: &impl OutputTransport, colors: &[u8]) -> Result<()> {
    send_colors_for_layout(transport, colors, false)
}
pub fn send_colors_for_layout(transport: &impl OutputTransport, colors: &[u8], iso: bool) -> Result<()> {
    for report in color_reports_for_layout(colors, iso)? {
        if transport.write_report(&report)? != report.len() {
            return Err("G513: escritura HID incompleta; vuelve a aplicar los colores.".into());
        }
    }
    Ok(()) // Host delivery, never a claim that hardware confirmed it.
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    #[derive(Default)]
    struct Recorder {
        reports: RefCell<Vec<Vec<u8>>>,
        fail_at: Option<usize>,
        short: bool,
    }
    impl OutputTransport for Recorder {
        fn write_report(&self, report: &[u8]) -> Result<usize> {
            if self.fail_at == Some(self.reports.borrow().len()) {
                return Err("unplugged".into());
            }
            self.reports.borrow_mut().push(report.to_vec());
            Ok(report.len() - usize::from(self.short))
        }
    }
    #[test]
    fn ansi_layout_and_wire_reports_match_reference() {
        let leds: Vec<Led> =
            serde_json::from_str(include_str!("../../src/g513-layout.json")).unwrap();
        assert_eq!(leds.len(), 104);
        let mut ids = std::collections::BTreeSet::new();
        for (i, l) in leds.iter().enumerate() {
            assert_eq!(l.slot, i);
            assert!(ids.insert(l.hid));
        }
        assert!(ids.contains(&0xe7));
        assert!(ids.contains(&0x63));
        let mut colors = vec![0; 384];
        colors[..3].copy_from_slice(&[255, 128, 1]);
        let recorder = Recorder::default();
        send_colors(&recorder, &colors).unwrap();
        let reports = recorder.reports.borrow();
        assert_eq!(reports.len(), 9);
        assert_eq!(
            &reports[0][..12],
            &[0x12, 0xff, 0x0c, 0x3a, 0, 1, 0, 14, 41, 255, 128, 1]
        );
        let decoded: Vec<u8> = reports[..8]
            .iter()
            .flat_map(|p| p[8..].chunks_exact(4).filter(|v| v[0] != 0).map(|v| v[0]))
            .collect();
        assert_eq!(decoded, leds.iter().map(|l| l.hid).collect::<Vec<_>>());
        assert_eq!(
            reports[8],
            [vec![0x11, 0xff, 0x0c, 0x5a], vec![0; 16]].concat()
        );
    }
    #[test]
    fn iso_packets_address_the_extra_key_and_keep_ansi_output_unchanged() {
        let mut colors=vec![0;384];
        colors[43*3..43*3+3].copy_from_slice(&[20,40,60]);
        colors[104*3..104*3+3].copy_from_slice(&[70,80,90]);
        let ansi=color_reports(&colors).unwrap();
        assert_eq!(ansi,color_reports_for_layout(&colors,false).unwrap());
        let iso=color_reports_for_layout(&colors,true).unwrap();
        let entries:Vec<_>=iso[..iso.len()-1].iter().flat_map(|p|p[8..].chunks_exact(4)).filter(|v|v[0]!=0).collect();
        assert_eq!(entries.len(),105);
        assert!(!entries.iter().any(|v|v[0]==0x31));
        assert!(entries.iter().any(|v|*v==[0x32,20,40,60]));
        assert!(entries.iter().any(|v|*v==[0x64,70,80,90]));
        assert_eq!(iso.last(),ansi.last());
    }
    #[test]
    fn invalid_data_disconnects_and_short_writes_never_commit() {
        let recorder = Recorder::default();
        assert!(send_colors(&recorder, &[0; 383]).is_err());
        assert!(recorder.reports.borrow().is_empty());
        let recorder = Recorder {
            fail_at: Some(2),
            ..Default::default()
        };
        assert!(send_colors(&recorder, &[0; 384]).is_err());
        assert_eq!(recorder.reports.borrow().len(), 2);
        let recorder = Recorder {
            short: true,
            ..Default::default()
        };
        assert!(send_colors(&recorder, &[0; 384]).is_err());
        assert_eq!(recorder.reports.borrow().len(), 1);
    }
    #[test]
    fn unsupported_features_are_rejected_and_brightness_scales() {
        let mut light = Lighting {
            mode: 1,
            brightness: 2,
            option: 7,
            speed: 0,
            rgb: [200, 100, 50],
        };
        assert_eq!(&effect_colors(&light).unwrap()[..3], &[100, 50, 25]);
        light.mode = 0;
        assert!(effect_colors(&light).unwrap().iter().all(|v| *v == 0));
        light.mode = 4;
        assert!(effect_colors(&light).is_err());
        light.mode = 1;
        light.option = 8;
        assert!(effect_colors(&light).is_err());
        let caps = crate::Protocol::LogitechG513.capabilities();
        assert!(!caps.lighting_readback && !caps.macros && !caps.key_remapping);
        assert!(crate::Protocol::LogitechG513
            .require_key_remapping()
            .is_err());
        assert!(crate::Protocol::LogitechG513.require_macros().is_err());
        assert!(crate::Protocol::LogitechG513.require_readback().is_err());
    }
}

/// Route by the actual report id/length, never to the keyboard input collection.
pub fn report_usage(report: &[u8]) -> Result<u16> {
    match (report.first(), report.len()) {
        (Some(0x11), 20) => Ok(0x0602),
        (Some(0x12), 64) => Ok(0x0604),
        _ => Err("G513: reporte HID no válido".into()),
    }
}
pub struct SplitOutput<'a, S: OutputTransport, L: OutputTransport> {
    pub short: &'a S,
    pub long: &'a L,
}
impl<S: OutputTransport, L: OutputTransport> OutputTransport for SplitOutput<'_, S, L> {
    fn write_report(&self, report: &[u8]) -> Result<usize> {
        if report_usage(report)? == 0x0604 {
            self.long.write_report(report)
        } else {
            self.short.write_report(report)
        }
    }
}
impl OutputTransport for crate::Keyboard {
    fn write_report(&self, report: &[u8]) -> Result<usize> {
        #[cfg(target_os = "windows")]
        let long = self
            .long_device
            .as_ref()
            .ok_or("G513: falta la colección HID de 64 bytes")?;
        #[cfg(not(target_os = "windows"))]
        let long = &self.device;
        SplitOutput {
            short: &self.device,
            long,
        }
        .write_report(report)
    }
}
#[cfg(target_os = "windows")]
pub(crate) fn container_key(device: &hidapi::HidDevice) -> Result<String> {
    let id = device
        .get_container_id()
        .map_err(|e| format!("Windows HID: {e}"))?;
    if id.data1 == 0 && id.data2 == 0 && id.data3 == 0 && id.data4 == [0; 8] {
        return Err("Identidad de contenedor HID vacía".into());
    }
    Ok(format!(
        "{:08x}-{:04x}-{:04x}-{:02x?}",
        id.data1, id.data2, id.data3, id.data4
    ))
}
/// Metadata match is insufficient: the OS container must match this exact unit.
pub fn matching_collection(
    short_container: &str,
    long_container: &str,
    page: u16,
    usage: u16,
) -> bool {
    !short_container.is_empty()
        && short_container == long_container
        && page == 0xff43
        && usage == 0x0604
}
#[cfg(target_os = "windows")]
pub(crate) fn open_long_collection(
    api: &hidapi::HidApi,
    short: &hidapi::HidDevice,
) -> Result<hidapi::HidDevice> {
    let key = container_key(short)?;
    let mut matches = Vec::new();
    for info in api.device_list().filter(|d| {
        d.vendor_id() == 0x046d
            && d.product_id() == 0xc33c
            && d.usage_page() == 0xff43
            && d.usage() == 0x0604
    }) {
        if let Ok(device) = info.open_device(api) {
            if matching_collection(
                &key,
                &container_key(&device)?,
                info.usage_page(),
                info.usage(),
            ) {
                matches.push(device);
            }
        }
    }
    if matches.len() != 1 {
        return Err("G513: no se pudo identificar una única colección RGB del mismo teclado. Cierra otros controladores y vuelve a conectar el USB.".into());
    }
    Ok(matches.remove(0))
}
#[cfg(test)]
mod windows_collection_tests {
    use super::*;
    #[test]
    fn split_transport_sends_rgb_and_commit_through_different_collections() {
        use std::cell::RefCell;
        struct Capture(RefCell<Vec<Vec<u8>>>);
        impl OutputTransport for Capture {
            fn write_report(&self, bytes: &[u8]) -> Result<usize> {
                self.0.borrow_mut().push(bytes.to_vec());
                Ok(bytes.len())
            }
        }
        let short = Capture(RefCell::new(vec![]));
        let long = Capture(RefCell::new(vec![]));
        send_colors(
            &SplitOutput {
                short: &short,
                long: &long,
            },
            &[127; 384],
        )
        .unwrap();
        assert_eq!(short.0.borrow().len(), 1);
        assert_eq!(short.0.borrow()[0][0], 0x11);
        assert_eq!(long.0.borrow().len(), 8);
        assert!(long
            .0
            .borrow()
            .iter()
            .all(|r| r[0] == 0x12 && r.len() == 64));
    }
    #[test]
    fn routes_sizes_and_never_pairs_two_units_or_input_collections() {
        let reports = color_reports(&[0; 384]).unwrap();
        for p in &reports[..8] {
            assert_eq!(report_usage(p).unwrap(), 0x0604);
        }
        assert_eq!(report_usage(reports.last().unwrap()).unwrap(), 0x0602);
        assert!(report_usage(&[0x12; 20]).is_err());
        assert!(matching_collection("unit-a", "unit-a", 0xff43, 0x0604));
        assert!(!matching_collection("unit-a", "unit-b", 0xff43, 0x0604));
        assert!(!matching_collection("unit-a", "unit-a", 1, 6));
        assert!(!matching_collection("", "", 0xff43, 0x0604));
    }
}

/// hidapi 2.6 windows-native returns Ok(0) for synchronous WriteFile success,
/// and the actual byte count for overlapped completion. The OS output buffer
/// (not the feature-report buffer) is used by HidDevice::write.
pub fn completed_windows_write(written: usize, expected: usize) -> Result<()> {
    if expected == 0 || !(written == 0 || written == expected) {
        return Err("Escritura HID de Windows incompleta".into());
    }
    Ok(())
}
#[cfg(target_os = "windows")]
pub(crate) fn windows_write(device: &hidapi::HidDevice, report: &[u8]) -> Result<()> {
    completed_windows_write(
        device
            .write(report)
            .map_err(|e| format!("Windows HID: {e}"))?,
        report.len(),
    )
}
#[cfg(test)]
mod output_completion_tests {
    #[test]
    fn handles_both_windows_native_completion_paths_without_accepting_short_writes() {
        assert!(super::completed_windows_write(0, 20).is_ok());
        assert!(super::completed_windows_write(20, 20).is_ok());
        assert!(super::completed_windows_write(19, 20).is_err());
        assert!(super::completed_windows_write(0, 0).is_err());
    }
}

/// Windows may omit the interface number; an exact vendor collection plus the
/// paired container identity is still required. Never match an input usage.
pub fn g513_short_endpoint(
    vid: u16,
    pid: u16,
    page: u16,
    usage: u16,
    interface: i32,
    windows: bool,
) -> bool {
    vid == 0x046d
        && pid == 0xc33c
        && page == 0xff43
        && usage == 0x0602
        && (interface == 1 || (windows && interface == -1))
}
#[cfg(test)]
mod registration_tests {
    #[test]
    fn g513_is_registered_and_detection_accepts_only_the_vendor_collection() {
        assert!(crate::SUPPORTED_DEVICES
            .iter()
            .any(|s| s.model_id == "logitech-g513"));
        assert!(super::g513_short_endpoint(
            0x046d, 0xc33c, 0xff43, 0x0602, 1, false
        ));
        assert!(super::g513_short_endpoint(
            0x046d, 0xc33c, 0xff43, 0x0602, -1, true
        ));
        assert!(!super::g513_short_endpoint(
            0x046d, 0xc33c, 0xff43, 0x0602, -1, false
        ));
        assert!(!super::g513_short_endpoint(0x046d, 0xc33c, 1, 6, 1, true));
        assert!(!super::g513_short_endpoint(
            0x046d, 0xc33c, 0xff43, 0x0604, 1, true
        ));
    }
}
