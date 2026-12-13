use serde::Serialize;
use std::{fs, path::Path};

#[derive(Clone, Debug, Serialize)]
pub struct Device {
    pub name: String,
    pub model_code: Option<String>,
    pub vendor_id: String,
    pub product_id: String,
}

fn model_hint(name: &str) -> Option<String> {
    let value = name.to_lowercase();
    if value.contains("integra") {
        Some("ZV901".into())
    } else if value.contains("goggles n3") {
        Some("ZV300".into())
    } else if value.contains("goggles 3") {
        Some("ZV902".into())
    } else if value.contains("goggles 2") {
        Some("ZV900".into())
    } else {
        None
    }
}

pub fn detect() -> Vec<Device> {
    #[cfg(target_os = "linux")]
    {
        let mut devices = Vec::new();
        let Ok(nodes) = fs::read_dir("/sys/bus/usb/devices") else {
            return devices;
        };
        for node in nodes.flatten() {
            let base = node.path();
            let vendor = read(&base.join("idVendor"));
            let product = read(&base.join("idProduct"));
            let name = read(&base.join("product"));
            if vendor.eq_ignore_ascii_case("2ca3") || name.to_lowercase().contains("dji") {
                devices.push(Device {
                    model_code: model_hint(&name),
                    name,
                    vendor_id: vendor,
                    product_id: product,
                });
            }
        }
        devices
    }
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("system_profiler")
            .args(["SPUSBDataType", "-json"])
            .output();
        let Ok(output) = output else {
            return Vec::new();
        };
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
            return Vec::new();
        };
        let mut devices = Vec::new();
        visit_mac(&value, &mut devices);
        devices
    }
    #[cfg(target_os = "windows")]
    {
        let script = "Get-PnpDevice -PresentOnly | Where-Object {$_.InstanceId -match 'VID_2CA3' -or $_.FriendlyName -match 'DJI'} | Select-Object FriendlyName,InstanceId | ConvertTo-Json -Compress";
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output();
        let Ok(output) = output else {
            return Vec::new();
        };
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
            return Vec::new();
        };
        let records = value.as_array().cloned().unwrap_or_else(|| vec![value]);
        records
            .iter()
            .filter_map(|record| {
                let name = record.get("FriendlyName")?.as_str()?.to_owned();
                let instance = record.get("InstanceId")?.as_str()?.to_uppercase();
                if !instance.contains("VID_2CA3") && !name.to_lowercase().contains("dji") {
                    return None;
                }
                Some(Device {
                    model_code: model_hint(&name),
                    name,
                    vendor_id: if instance.contains("VID_2CA3") {
                        "2ca3".into()
                    } else {
                        String::new()
                    },
                    product_id: String::new(),
                })
            })
            .collect()
    }
}

#[cfg(target_os = "linux")]
fn read(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

#[cfg(target_os = "macos")]
fn visit_mac(value: &serde_json::Value, devices: &mut Vec<Device>) {
    if let Some(items) = value.as_array() {
        for item in items {
            visit_mac(item, devices);
        }
    }
    if let Some(map) = value.as_object() {
        let name = map
            .get("_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let vendor = map
            .get("vendor_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let product = map
            .get("product_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        if vendor.to_lowercase().contains("2ca3") || name.to_lowercase().contains("dji") {
            devices.push(Device {
                model_code: model_hint(&name),
                name,
                vendor_id: vendor,
                product_id: product,
            });
        }
        for child in map.values() {
            visit_mac(child, devices);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hints_do_not_claim_unknown_models() {
        assert_eq!(model_hint("DJI Goggles Integra"), Some("ZV901".into()));
        assert_eq!(model_hint("DJI USB Device"), None);
    }
}
