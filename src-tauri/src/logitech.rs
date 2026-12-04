//! Experimental G513 (046d:c33c) volatile lighting, no configuration readback.
//! Linux hidraw exposes both 20/64-byte reports on the same physical path.
//! Windows collection handles need separate routing and are not enabled.
//! Wire-format reference: MatMoul/g810-led src/classes/Keyboard.cpp,
//! getKeyGroupAddress / setKeys / commit. No firmware or stored-effect commands.
use crate::{Lighting, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct Led { slot: usize, hid: u8 }

/// Injectable output transport: tests use a recording device, production hidapi.
pub trait OutputTransport {
    fn write_report(&self, report: &[u8]) -> Result<usize>;
}
impl OutputTransport for hidapi::HidDevice {
    fn write_report(&self, report: &[u8]) -> Result<usize> {
        self.write(report).map_err(crate::hid_error)
    }
}

pub fn effect_colors(light: &Lighting) -> Result<Vec<u8>> {
    if !matches!(light.mode, 0 | 1) || light.brightness > 4 || light.option != 7 {
        return Err("G513: solo apagado o color estático, sin multicolor ni efectos animados.".into());
    }
    let rgb: [u8;3] = std::array::from_fn(|i| if light.mode == 0 {0}
        else {(u16::from(light.rgb[i])*u16::from(light.brightness)/4) as u8});
    Ok((0..384).map(|i| rgb[i%3]).collect())
}

pub fn color_reports(colors: &[u8]) -> Result<Vec<Vec<u8>>> {
    if colors.len() != 384 { return Err("Se requieren 128 colores RGB".into()); }
    let leds: Vec<Led> = serde_json::from_str(include_str!("../../src/g513-layout.json"))
        .map_err(|e| e.to_string())?;
    let mut reports = Vec::new();
    for chunk in leds.chunks(14) {
        let mut report = vec![0u8;64];
        report[..8].copy_from_slice(&[0x12,0xff,0x0c,0x3a,0,1,0,0x0e]);
        for (i,led) in chunk.iter().enumerate() {
            let offset=8+i*4;
            report[offset]=led.hid;
            report[offset+1..offset+4].copy_from_slice(&colors[led.slot*3..led.slot*3+3]);
        }
        reports.push(report);
    }
    let mut commit = vec![0;20];
    commit[..4].copy_from_slice(&[0x11,0xff,0x0c,0x5a]);
    reports.push(commit);
    Ok(reports)
}

pub fn send_colors(transport: &impl OutputTransport, colors: &[u8]) -> Result<()> {
    for report in color_reports(colors)? {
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
    struct Recorder { reports:RefCell<Vec<Vec<u8>>>, fail_at:Option<usize>, short:bool }
    impl OutputTransport for Recorder {
        fn write_report(&self, report:&[u8])->Result<usize> {
            if self.fail_at == Some(self.reports.borrow().len()) {return Err("unplugged".into());}
            self.reports.borrow_mut().push(report.to_vec());
            Ok(report.len()-usize::from(self.short))
        }
    }
    #[test]
    fn ansi_layout_and_wire_reports_match_reference() {
        let leds:Vec<Led>=serde_json::from_str(include_str!("../../src/g513-layout.json")).unwrap();
        assert_eq!(leds.len(),104);
        let mut ids=std::collections::BTreeSet::new();
        for (i,l) in leds.iter().enumerate() { assert_eq!(l.slot,i);assert!(ids.insert(l.hid)); }
        assert!(ids.contains(&0xe7));assert!(ids.contains(&0x63));
        let mut colors=vec![0;384];colors[..3].copy_from_slice(&[255,128,1]);
        let recorder=Recorder::default();send_colors(&recorder,&colors).unwrap();
        let reports=recorder.reports.borrow();assert_eq!(reports.len(),9);
        assert_eq!(&reports[0][..12],&[0x12,0xff,0x0c,0x3a,0,1,0,14,41,255,128,1]);
        let decoded:Vec<u8>=reports[..8].iter().flat_map(|p| p[8..].chunks_exact(4)
            .filter(|v|v[0]!=0).map(|v|v[0])).collect();
        assert_eq!(decoded,leds.iter().map(|l|l.hid).collect::<Vec<_>>());
        assert_eq!(reports[8],[vec![0x11,0xff,0x0c,0x5a],vec![0;16]].concat());
    }
    #[test]
    fn invalid_data_disconnects_and_short_writes_never_commit() {
        let recorder=Recorder::default();assert!(send_colors(&recorder,&[0;383]).is_err());
        assert!(recorder.reports.borrow().is_empty());
        let recorder=Recorder{fail_at:Some(2),..Default::default()};
        assert!(send_colors(&recorder,&[0;384]).is_err());assert_eq!(recorder.reports.borrow().len(),2);
        let recorder=Recorder{short:true,..Default::default()};
        assert!(send_colors(&recorder,&[0;384]).is_err());assert_eq!(recorder.reports.borrow().len(),1);
    }
    #[test]
    fn unsupported_features_are_rejected_and_brightness_scales() {
        let mut light=Lighting{mode:1,brightness:2,option:7,speed:0,rgb:[200,100,50]};
        assert_eq!(&effect_colors(&light).unwrap()[..3],&[100,50,25]);
        light.mode=0;assert!(effect_colors(&light).unwrap().iter().all(|v|*v==0));
        light.mode=4;assert!(effect_colors(&light).is_err());
        light.mode=1;light.option=8;assert!(effect_colors(&light).is_err());
        let caps=crate::Protocol::LogitechG513.capabilities();
        assert!(!caps.lighting_readback&&!caps.macros&&!caps.key_remapping);
        assert!(crate::Protocol::LogitechG513.require_key_remapping().is_err());
        assert!(crate::Protocol::LogitechG513.require_macros().is_err());
        assert!(crate::Protocol::LogitechG513.require_readback().is_err());
    }
}
