use std::collections::HashMap;
use std::path::Path;

use chrono::Utc;
use mobitether_core::{evaluate_capability_matrix, run_environment_doctor};
use mobitether_domain::{
    CaptureResult, Device, DeviceKind, DoctorReport, HostOs, Platform, TransportKind,
};
use serde::Deserialize;
use thiserror::Error;
use tokio::process::Command;

#[derive(Debug, Error)]
pub enum IosError {
    #[error("failed to execute `{cmd}`: {source}")]
    Spawn {
        cmd: String,
        #[source]
        source: std::io::Error,
    },
    #[error("command `{cmd}` failed (status {code:?}): {stderr}")]
    CommandFailed {
        cmd: String,
        code: Option<i32>,
        stderr: String,
    },
    #[error("failed to parse JSON from `{cmd}`: {source}")]
    Json {
        cmd: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("iOS Simulator operations require macOS with Xcode (or a tethered BYOI Remote Mac Agent)")]
    RequiresMacOs,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, IosError>;

/// Dual-engine iOS adapter:
/// - Native macOS: `xcrun simctl` for iOS Simulators.
/// - Cross-platform Windows/Linux/macOS: `go-ios` (`ios`) for physical iPhones over USB (no Mac required).
pub struct IosAdapter;

impl IosAdapter {
    /// Discover all reachable local iOS targets:
    /// - On macOS: Xcode Simulators (`xcrun simctl`) + USB physical iPhones (`go-ios` if installed).
    /// - On Windows/Linux: USB physical iPhones via `go-ios` (no Mac needed).
    pub async fn list_devices() -> Vec<Device> {
        let host = HostOs::current();
        let doctor = run_environment_doctor();
        let mut all = Vec::new();

        if host == HostOs::MacOs {
            if let Ok(sims) = Self::list_simulators(Some(&doctor)).await {
                all.extend(sims);
            }
        }

        if let Ok(usb) = Self::list_usb_devices_go_ios(host, Some(&doctor)).await {
            all.extend(usb);
        }

        all
    }

    /// List Xcode iOS Simulators on macOS (`xcrun simctl list devices -j`).
    pub async fn list_simulators(doctor: Option<&DoctorReport>) -> Result<Vec<Device>> {
        if HostOs::current() != HostOs::MacOs {
            return Err(IosError::RequiresMacOs);
        }
        let raw = run_cmd("xcrun", &["simctl", "list", "devices", "-j"]).await?;
        parse_simctl_devices_json(&raw, HostOs::MacOs, false, doctor)
    }

    /// Discover physical iOS devices plugged via USB on Windows, Linux, or macOS via `go-ios`.
    pub async fn list_usb_devices_go_ios(
        host: HostOs,
        doctor: Option<&DoctorReport>,
    ) -> Result<Vec<Device>> {
        let raw = run_cmd("ios", &["list", "--details"]).await?;
        parse_go_ios_list_json(&raw, host, doctor)
    }

    /// Boot an iOS Simulator (macOS).
    pub async fn boot_simulator(udid: &str) -> Result<String> {
        if HostOs::current() != HostOs::MacOs {
            return Err(IosError::RequiresMacOs);
        }
        run_cmd("xcrun", &["simctl", "boot", udid]).await
    }

    /// Shutdown an iOS Simulator (macOS).
    pub async fn shutdown_simulator(udid: &str) -> Result<String> {
        if HostOs::current() != HostOs::MacOs {
            return Err(IosError::RequiresMacOs);
        }
        run_cmd("xcrun", &["simctl", "shutdown", udid]).await
    }

    /// Install an `.app` on an iOS Simulator (macOS) or signed `.ipa` on a physical iPhone (`go-ios`).
    pub async fn install_app(udid: &str, app_path: &Path, is_simulator: bool) -> Result<String> {
        let path_str = app_path.to_string_lossy();
        if is_simulator {
            if HostOs::current() != HostOs::MacOs {
                return Err(IosError::RequiresMacOs);
            }
            run_cmd("xcrun", &["simctl", "install", udid, &path_str]).await
        } else {
            let path_arg = format!("--path={path_str}");
            let udid_arg = format!("--udid={udid}");
            run_cmd("ios", &["install", &path_arg, &udid_arg]).await
        }
    }

    /// Launch an iOS app by bundle identifier.
    pub async fn launch_app(udid: &str, bundle_id: &str, is_simulator: bool) -> Result<String> {
        if is_simulator {
            if HostOs::current() != HostOs::MacOs {
                return Err(IosError::RequiresMacOs);
            }
            run_cmd("xcrun", &["simctl", "launch", udid, bundle_id]).await
        } else {
            let udid_arg = format!("--udid={udid}");
            run_cmd("ios", &["launch", bundle_id, &udid_arg]).await
        }
    }

    /// Open a deep link / URL scheme on an iOS Simulator (macOS).
    pub async fn open_deeplink(udid: &str, url: &str) -> Result<String> {
        if HostOs::current() != HostOs::MacOs {
            return Err(IosError::RequiresMacOs);
        }
        run_cmd("xcrun", &["simctl", "openurl", udid, url]).await
    }

    /// Capture a PNG screenshot from an iOS Simulator (`simctl`) or physical iPhone (`go-ios`).
    pub async fn screenshot(
        udid: &str,
        out_path: &Path,
        is_simulator: bool,
    ) -> Result<CaptureResult> {
        if let Some(parent) = out_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let path_str = out_path.to_string_lossy();
        if is_simulator {
            if HostOs::current() != HostOs::MacOs {
                return Err(IosError::RequiresMacOs);
            }
            run_cmd("xcrun", &["simctl", "io", udid, "screenshot", &path_str]).await?;
        } else {
            let out_arg = format!("--output={path_str}");
            let udid_arg = format!("--udid={udid}");
            run_cmd("ios", &["screenshot", &out_arg, &udid_arg]).await?;
        }
        let meta = tokio::fs::metadata(out_path).await?;
        Ok(CaptureResult {
            device_id: udid.to_string(),
            path: out_path.display().to_string(),
            bytes: meta.len(),
            captured_at: Utc::now(),
        })
    }
}

async fn run_cmd(bin: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(bin)
        .args(args)
        .output()
        .await
        .map_err(|source| IosError::Spawn {
            cmd: format!("{bin} {}", args.join(" ")),
            source,
        })?;

    if !output.status.success() {
        return Err(IosError::CommandFailed {
            cmd: format!("{bin} {}", args.join(" ")),
            code: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

#[derive(Deserialize)]
struct SimctlListResponse {
    devices: HashMap<String, Vec<SimctlDevice>>,
}

#[derive(Deserialize)]
struct SimctlDevice {
    udid: String,
    name: String,
    state: String,
    #[serde(rename = "isAvailable", default = "default_true")]
    is_available: bool,
}

fn default_true() -> bool {
    true
}

/// Pure JSON parser for `xcrun simctl list devices -j`.
pub fn parse_simctl_devices_json(
    raw: &str,
    host_os: HostOs,
    remote_mac: bool,
    doctor: Option<&DoctorReport>,
) -> Result<Vec<Device>> {
    let parsed: SimctlListResponse =
        serde_json::from_str(raw).map_err(|source| IosError::Json {
            cmd: "xcrun simctl list devices -j".to_string(),
            source,
        })?;

    let mut out = Vec::new();
    for (runtime_key, list) in parsed.devices {
        if !runtime_key.contains("iOS") {
            continue;
        }
        let os_version = runtime_key
            .rsplit("iOS-")
            .next()
            .map(|v| v.replace('-', "."));

        for sim in list {
            if !sim.is_available {
                continue;
            }
            let capabilities = evaluate_capability_matrix(
                host_os,
                Platform::Ios,
                DeviceKind::Simulator,
                remote_mac,
                doctor,
            );
            out.push(Device {
                id: sim.udid,
                name: sim.name,
                platform: Platform::Ios,
                kind: DeviceKind::Simulator,
                os_version: os_version.clone(),
                transport: if remote_mac {
                    TransportKind::RemoteTailscale
                } else {
                    TransportKind::LocalVirtual
                },
                online: sim.state.eq_ignore_ascii_case("booted"),
                capabilities,
            });
        }
    }
    Ok(out)
}

#[derive(Deserialize)]
struct GoIosListResponse {
    #[serde(rename = "deviceList", default)]
    device_list: Vec<GoIosDevice>,
}

#[derive(Deserialize)]
struct GoIosDevice {
    #[serde(rename = "Udid")]
    udid: String,
    #[serde(rename = "DeviceName")]
    device_name: Option<String>,
    #[serde(rename = "ProductVersion")]
    product_version: Option<String>,
}

/// Pure JSON parser for `ios list --details` (`go-ios`).
pub fn parse_go_ios_list_json(
    raw: &str,
    host_os: HostOs,
    doctor: Option<&DoctorReport>,
) -> Result<Vec<Device>> {
    let parsed: GoIosListResponse =
        serde_json::from_str(raw).map_err(|source| IosError::Json {
            cmd: "ios list --details".to_string(),
            source,
        })?;

    let devices = parsed
        .device_list
        .into_iter()
        .map(|d| {
            let capabilities = evaluate_capability_matrix(
                host_os,
                Platform::Ios,
                DeviceKind::Physical,
                false,
                doctor,
            );
            Device {
                id: d.udid.clone(),
                name: d.device_name.unwrap_or(d.udid),
                platform: Platform::Ios,
                kind: DeviceKind::Physical,
                os_version: d.product_version,
                transport: TransportKind::LocalUsb,
                online: true,
                capabilities,
            }
        })
        .collect();

    Ok(devices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simctl_json_output() {
        let sample = r#"{
            "devices": {
                "com.apple.CoreSimulator.SimRuntime.iOS-18-2": [
                    {"udid": "AAAA-1111", "name": "iPhone 16 Pro", "state": "Booted", "isAvailable": true},
                    {"udid": "BBBB-2222", "name": "iPhone SE", "state": "Shutdown", "isAvailable": true}
                ],
                "com.apple.CoreSimulator.SimRuntime.watchOS-11-0": [
                    {"udid": "CCCC-3333", "name": "Apple Watch", "state": "Shutdown", "isAvailable": true}
                ]
            }
        }"#;
        let sims = parse_simctl_devices_json(sample, HostOs::MacOs, false, None).unwrap();
        assert_eq!(sims.len(), 2);
        let booted = sims.iter().find(|d| d.id == "AAAA-1111").unwrap();
        assert!(booted.online);
        assert_eq!(booted.os_version.as_deref(), Some("18.2"));
    }

    #[test]
    fn parses_go_ios_usb_devices_on_windows() {
        let sample = r#"{
            "deviceList": [
                {"Udid": "00008130-001234567890001E", "DeviceName": "Thanh's iPhone 15 Pro", "ProductVersion": "18.1"}
            ]
        }"#;
        let devices = parse_go_ios_list_json(sample, HostOs::Windows, None).unwrap();
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "Thanh's iPhone 15 Pro");
        assert_eq!(devices[0].os_version.as_deref(), Some("18.1"));
        assert_eq!(devices[0].transport, TransportKind::LocalUsb);
    }
}
