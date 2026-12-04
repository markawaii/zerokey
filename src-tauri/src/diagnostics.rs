//! Local, read-only diagnostic reports. No raw profiles, mappings or serial fields.
use crate::{mouse, Keyboard, Result};
use serde_json::{json, Value};
fn sanitized(mut value: String, private: &[String]) -> String {
    for secret in private.iter().filter(|value| !value.is_empty()) {
        value = value.replace(secret, "<redacted>");
    }
    value
}
pub fn collect(selected: Option<mouse::MouseIdentity>, context: Option<String>) -> Result<String> {
    let mut private = Vec::new();
    for key in ["HOME", "USERPROFILE"] {
        if let Ok(value) = std::env::var(key) {
            private.push(value);
        }
    }
    let keyboards = match Keyboard::list() {
        Ok(devices) => {
            for device in &devices {
                private.push(device.id.clone());
            }
            json!({"devices":devices.iter().map(|device|json!({"model":device.model_id,"usb_id":device.usb_id,"accessible":device.access_ok})).collect::<Vec<_>>()})
        }
        Err(error) => json!({"error":error}),
    };
    let discovery = mouse::discovery();
    for device in &discovery.devices {
        private.push(device.identity.path.clone());
        private.push(device.identity.connection.clone());
        if let Some(serial) = &device.serial {
            private.push(serial.clone());
        }
    }
    let mouse_report=selected.as_ref().map(|identity|{
        private.push(identity.path.clone());private.push(identity.connection.clone());
        #[cfg(target_os="windows")]
        let read=serde_json::to_value(mouse::diagnose(identity)).unwrap_or(Value::Null);
        #[cfg(not(target_os="windows"))]
        let read=match mouse::read(identity){Ok(state)=>json!({"stage":"complete","profile_count":state.profiles.len(),"onboard_mode":state.onboard_mode}),Err(error)=>json!({"stage":"read","error":error})};
        json!({"usb_model":identity.model,"read":read})
    });
    let hid=match hidapi::HidApi::new(){
        Ok(api)=>json!(api.device_list().filter(|device|device.vendor_id()==0x046d).take(64).map(|device|json!({"vendor_id":format!("{:04x}",device.vendor_id()),"product_id":format!("{:04x}",device.product_id()),"interface":device.interface_number(),"usage_page":device.usage_page(),"usage":device.usage()})).collect::<Vec<_>>()),
        Err(error)=>json!({"error":error.to_string()}),
    };
    let report = json!({"schema":1,"application":"ZeroKey","version":env!("CARGO_PKG_VERSION"),"system":std::env::consts::OS,"architecture":std::env::consts::ARCH,"read_only":true,"context":context.map(|text|text.chars().take(4096).collect::<String>()),"keyboards":keyboards,"mouse_discovery":{"available":discovery.available,"present":discovery.present,"error":discovery.error,"devices":discovery.devices.iter().map(|device|json!({"model":device.model_id,"transport":device.transport})).collect::<Vec<_>>()},"logitech_interfaces":hid,"selected_mouse":mouse_report});
    // Redact values before serializing: replacing text in encoded JSON could break escapes.
    fn scrub(value: &mut Value, private: &[String]) {
        match value {
            Value::String(text) => *text = sanitized(text.clone(), private),
            Value::Array(values) => {
                for value in values {
                    scrub(value, private)
                }
            }
            Value::Object(values) => {
                for value in values.values_mut() {
                    scrub(value, private)
                }
            }
            _ => {}
        }
    }
    let mut report = report;
    private.sort_by_key(|value| std::cmp::Reverse(value.len()));
    scrub(&mut report, &private);
    serde_json::to_string_pretty(&report).map_err(|error| error.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removes_identifying_paths_and_preserves_error_reason() {
        let private = vec!["/home/alice".into(), "hid-device-serial123".into()];
        assert_eq!(
            sanitized(
                "Could not open hid-device-serial123; backup /home/alice/copy".into(),
                &private
            ),
            "Could not open <redacted>; backup <redacted>/copy"
        );
    }
}
