use std::path::Path;
use std::process::Stdio;

use chrono::Utc;
use mobitether_core::{evaluate_capability_matrix, run_environment_doctor};
use mobitether_domain::{
    AppInfo, CaptureResult, Device, DeviceKind, HostOs, LogEntry, LogLevel, Platform, TransportKind,
};
use thiserror::Error;
use tokio::process::Command;

#[derive(Debug, Error)]
pub enum AndroidError {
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
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, AndroidError>;

/// Android platform adapter backed by `adb` and `scrcpy`.
pub struct AndroidAdapter;

impl AndroidAdapter {
    /// Discover connected Android emulators and USB/Wi-Fi physical devices via `adb devices -l`.
    pub async fn list_devices() -> Result<Vec<Device>> {
        let output = run_adb(&["devices", "-l"]).await?;
        let doctor = run_environment_doctor();
        Ok(parse_adb_devices_output(
            &output,
            HostOs::current(),
            Some(&doctor),
        ))
    }

    /// List third-party installed packages on a device.
    pub async fn list_apps(device_id: &str) -> Result<Vec<AppInfo>> {
        let output = run_adb(&["-s", device_id, "shell", "pm", "list", "packages", "-3"]).await?;
        let apps = output
            .lines()
            .filter_map(|line| line.trim().strip_prefix("package:"))
            .map(|pkg| AppInfo {
                identifier: pkg.trim().to_string(),
                name: None,
                version: None,
            })
            .collect();
        Ok(apps)
    }

    /// Install an APK onto the target Android device (`adb install -r`).
    pub async fn install_apk(device_id: &str, apk_path: &Path) -> Result<String> {
        let path_str = apk_path.to_string_lossy();
        run_adb(&["-s", device_id, "install", "-r", &path_str]).await
    }

    /// Launch an installed app by package name.
    pub async fn launch_app(device_id: &str, package: &str) -> Result<String> {
        run_adb(&[
            "-s",
            device_id,
            "shell",
            "monkey",
            "-p",
            package,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ])
        .await
    }

    /// Force-stop a running app.
    pub async fn stop_app(device_id: &str, package: &str) -> Result<String> {
        run_adb(&["-s", device_id, "shell", "am", "force-stop", package]).await
    }

    /// Clear app storage & cache (useful for clean-state PoC / replay).
    pub async fn clear_data(device_id: &str, package: &str) -> Result<String> {
        run_adb(&["-s", device_id, "shell", "pm", "clear", package]).await
    }

    /// Uninstall an app by package name.
    pub async fn uninstall_app(device_id: &str, package: &str) -> Result<String> {
        run_adb(&["-s", device_id, "uninstall", package]).await
    }

    /// Open a deep link / URL scheme via Android VIEW intent.
    pub async fn open_deeplink(device_id: &str, url: &str) -> Result<String> {
        run_adb(&[
            "-s",
            device_id,
            "shell",
            "am",
            "start",
            "-a",
            "android.intent.action.VIEW",
            "-d",
            url,
        ])
        .await
    }

    /// Toggle visual touch indicators (`show_touches`) for clear PoC video recordings.
    pub async fn set_show_touches(device_id: &str, enabled: bool) -> Result<String> {
        let val = if enabled { "1" } else { "0" };
        run_adb(&[
            "-s",
            device_id,
            "shell",
            "settings",
            "put",
            "system",
            "show_touches",
            val,
        ])
        .await
    }

    /// Capture a lossless PNG screenshot directly from the device framebuffer.
    pub async fn screenshot(device_id: &str, out_path: &Path) -> Result<CaptureResult> {
        let output = Command::new("adb")
            .args(["-s", device_id, "exec-out", "screencap", "-p"])
            .output()
            .await
            .map_err(|source| AndroidError::Spawn {
                cmd: "adb exec-out screencap -p".to_string(),
                source,
            })?;

        if !output.status.success() {
            return Err(AndroidError::CommandFailed {
                cmd: "adb exec-out screencap -p".to_string(),
                code: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            });
        }

        if let Some(parent) = out_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(out_path, &output.stdout).await?;

        Ok(CaptureResult {
            device_id: device_id.to_string(),
            path: out_path.display().to_string(),
            bytes: output.stdout.len() as u64,
            captured_at: Utc::now(),
        })
    }

    /// Read recent Logcat lines with automatic crash / ANR tagging.
    pub async fn read_recent_logs(device_id: &str, limit: usize) -> Result<Vec<LogEntry>> {
        let limit_str = limit.clamp(1, 5000).to_string();
        let output = run_adb(&["-s", device_id, "logcat", "-d", "-v", "time", "-t", &limit_str]).await?;
        Ok(parse_logcat_lines(&output))
    }

    /// Spawn `scrcpy` for low-latency mouse/keyboard control & optional MP4 PoC recording.
    pub fn spawn_scrcpy(
        device_id: &str,
        show_touches: bool,
        record_mp4: Option<&Path>,
    ) -> Result<u32> {
        let mut cmd = std::process::Command::new("scrcpy");
        cmd.args(["-s", device_id, "--window-title", &format!("MobiTether — {device_id}")]);
        if show_touches {
            cmd.arg("--show-touches");
        }
        if let Some(record_path) = record_mp4 {
            cmd.arg("--record").arg(record_path);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let child = cmd.spawn().map_err(|source| AndroidError::Spawn {
            cmd: "scrcpy".to_string(),
            source,
        })?;
        Ok(child.id())
    }

    /// 1-click Android proxy attach (inspired by HTTP Toolkit):
    /// tunnels `tcp:<port>` over ADB reverse and configures global HTTP proxy on the device.
    pub async fn enable_reverse_proxy(device_id: &str, port: u16) -> Result<String> {
        let spec = format!("tcp:{port}");
        run_adb(&["-s", device_id, "reverse", &spec, &spec]).await?;
        let proxy = format!("127.0.0.1:{port}");
        run_adb(&["-s", device_id, "shell", "settings", "put", "global", "http_proxy", &proxy]).await?;
        Ok(format!("Attached Android proxy on {device_id} -> {proxy}"))
    }

    /// Cleanly resets global HTTP proxy (`:0`) and removes the ADB reverse tunnel so the device
    /// immediately regains normal network connectivity.
    pub async fn disable_reverse_proxy(device_id: &str, port: u16) -> Result<String> {
        let _ = run_adb(&["-s", device_id, "shell", "settings", "put", "global", "http_proxy", ":0"]).await;
        let spec = format!("tcp:{port}");
        let _ = run_adb(&["-s", device_id, "reverse", "--remove", &spec]).await;
        Ok(format!("Detached Android proxy on {device_id} (port {port})"))
    }
}

async fn run_adb(args: &[&str]) -> Result<String> {
    let output = Command::new("adb")
        .args(args)
        .output()
        .await
        .map_err(|source| AndroidError::Spawn {
            cmd: format!("adb {}", args.join(" ")),
            source,
        })?;

    if !output.status.success() {
        return Err(AndroidError::CommandFailed {
            cmd: format!("adb {}", args.join(" ")),
            code: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Pure parser for `adb devices -l` output.
pub fn parse_adb_devices_output(
    raw: &str,
    host_os: HostOs,
    doctor: Option<&mobitether_domain::DoctorReport>,
) -> Vec<Device> {
    let mut devices = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("List of devices") || trimmed.starts_with('*') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(serial) = parts.next() else {
            continue;
        };
        let Some(state) = parts.next() else {
            continue;
        };

        let mut model: Option<String> = None;
        for token in parts {
            if let Some(val) = token.strip_prefix("model:") {
                model = Some(val.replace('_', " "));
            }
        }

        let is_emulator = serial.starts_with("emulator-");
        let is_wifi = serial.contains(':') && !is_emulator;
        let kind = if is_emulator {
            DeviceKind::Emulator
        } else {
            DeviceKind::Physical
        };
        let transport = if is_emulator {
            TransportKind::LocalVirtual
        } else if is_wifi {
            TransportKind::LocalWifi
        } else {
            TransportKind::LocalUsb
        };

        let name = model.unwrap_or_else(|| serial.to_string());
        let capabilities = evaluate_capability_matrix(host_os, Platform::Android, kind, false, doctor);

        devices.push(Device {
            id: serial.to_string(),
            name,
            platform: Platform::Android,
            kind,
            os_version: None,
            transport,
            online: state == "device",
            capabilities,
        });
    }
    devices
}

/// Pure parser for `adb logcat -v time` lines with crash/ANR detection.
pub fn parse_logcat_lines(raw: &str) -> Vec<LogEntry> {
    raw.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("---------"))
        .map(|line| {
            // Format: `12-02 13:40:12.345 E/AndroidRuntime(12345): FATAL EXCEPTION: main`
            let mut timestamp = None;
            let mut level = LogLevel::Info;
            let mut tag = "logcat".to_string();
            let mut message = line.to_string();

            if let Some((prefix, rest)) = line.split_once(": ") {
                message = rest.to_string();
                let tokens: Vec<&str> = prefix.split_whitespace().collect();
                if tokens.len() >= 3 {
                    timestamp = Some(format!("{} {}", tokens[0], tokens[1]));
                    let level_tag = tokens[2];
                    if let Some((lvl, raw_tag)) = level_tag.split_once('/') {
                        level = match lvl {
                            "V" => LogLevel::Verbose,
                            "D" => LogLevel::Debug,
                            "I" => LogLevel::Info,
                            "W" => LogLevel::Warn,
                            "E" => LogLevel::Error,
                            "F" | "A" => LogLevel::Fatal,
                            _ => LogLevel::Info,
                        };
                        tag = raw_tag
                            .split('(')
                            .next()
                            .unwrap_or(raw_tag)
                            .trim()
                            .to_string();
                    }
                }
            }

            let is_crash = level == LogLevel::Fatal
                || message.contains("FATAL EXCEPTION")
                || message.contains("ANR in ")
                || tag == "AndroidRuntime";

            LogEntry {
                timestamp,
                level,
                tag,
                message,
                is_crash,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_adb_devices_list_accurately() {
        let sample = "\
List of devices attached
emulator-5554          device product:sdk_gphone64_arm64 model:Pixel_8_API_35 device:emu64a transport_id:1
192.168.1.45:5555      device product:husky model:Pixel_8_Pro device:husky transport_id:2
R5CT123456A            unauthorized usb:1-1 transport_id:3
";
        let devices = parse_adb_devices_output(sample, HostOs::Windows, None);
        assert_eq!(devices.len(), 3);
        assert_eq!(devices[0].kind, DeviceKind::Emulator);
        assert_eq!(devices[0].name, "Pixel 8 API 35");
        assert!(devices[0].online);

        assert_eq!(devices[1].transport, TransportKind::LocalWifi);
        assert_eq!(devices[1].name, "Pixel 8 Pro");

        assert!(!devices[2].online);
        assert_eq!(devices[2].transport, TransportKind::LocalUsb);
    }

    #[test]
    fn detects_crashes_in_logcat_output() {
        let sample = "\
--------- beginning of main
12-02 13:40:12.345 I/ActivityManager( 1000): Displayed com.example/.MainActivity
12-02 13:40:15.112 E/AndroidRuntime(12345): FATAL EXCEPTION: main
";
        let entries = parse_logcat_lines(sample);
        assert_eq!(entries.len(), 2);
        assert!(!entries[0].is_crash);
        assert_eq!(entries[0].level, LogLevel::Info);
        assert!(entries[1].is_crash);
        assert_eq!(entries[1].level, LogLevel::Error);
        assert_eq!(entries[1].tag, "AndroidRuntime");
    }
}
