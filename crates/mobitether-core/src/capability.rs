use mobitether_domain::{
    CapabilityEntry, CapabilityKey, CapabilityMatrix, CapabilityStatus, DeviceKind, DoctorReport,
    HostOs, Platform, ToolAvailability,
};

/// Computes the Honest Capability Matrix for a target platform and device kind.
/// Never over-promises: distinguishes missing local tools, debug-build requirements,
/// iOS macOS/Remote Mac boundaries, and unsupported combinations.
pub fn evaluate_capability_matrix(
    host_os: HostOs,
    platform: Platform,
    device_kind: DeviceKind,
    remote_mac_connected: bool,
    doctor: Option<&DoctorReport>,
) -> CapabilityMatrix {
    let has_tool = |id: &str| -> bool {
        doctor
            .map(|d| {
                d.checks
                    .iter()
                    .any(|c| c.id == id && c.status == ToolAvailability::Available)
            })
            .unwrap_or(true)
    };

    let entries = CapabilityKey::ALL
        .into_iter()
        .map(|key| {
            let (status, reason, remediation) = match platform {
                Platform::Android => evaluate_android(key, device_kind, &has_tool),
                Platform::Ios => {
                    evaluate_ios(key, host_os, device_kind, remote_mac_connected, &has_tool)
                }
            };
            CapabilityEntry {
                key,
                label: key.label().to_string(),
                status,
                reason: reason.to_string(),
                remediation: remediation.map(|s| s.to_string()),
            }
        })
        .collect();

    CapabilityMatrix {
        host_os,
        platform,
        device_kind,
        remote_mac_connected,
        entries,
    }
}

fn evaluate_android<F: Fn(&str) -> bool>(
    key: CapabilityKey,
    device_kind: DeviceKind,
    has_tool: &F,
) -> (CapabilityStatus, &'static str, Option<&'static str>) {
    if device_kind == DeviceKind::Simulator {
        return (
            CapabilityStatus::Unsupported,
            "Android uses Emulators or Physical devices, not iOS Simulators.",
            Some("Switch device kind to Emulator or Physical."),
        );
    }

    let has_adb = has_tool("adb");
    let has_emulator = has_tool("emulator");
    let has_scrcpy = has_tool("scrcpy");
    let has_mitm = has_tool("mitmproxy");

    match key {
        CapabilityKey::DeviceLifecycle => match device_kind {
            DeviceKind::Emulator if !has_emulator => (
                CapabilityStatus::MissingToolchain,
                "Android Emulator binary not found on PATH.",
                Some("Install Android SDK Emulator or add `$ANDROID_HOME/emulator` to PATH."),
            ),
            DeviceKind::Physical if !has_adb => (
                CapabilityStatus::MissingToolchain,
                "`adb` not found on PATH.",
                Some("Install Android Platform Tools."),
            ),
            _ => (
                CapabilityStatus::Supported,
                "Fully supported locally via Android Platform Tools / Emulator.",
                None,
            ),
        },
        CapabilityKey::AppInstall
        | CapabilityKey::ScreenshotRecord
        | CapabilityKey::LiveLogs
        | CapabilityKey::CrashReports => {
            if !has_adb {
                (
                    CapabilityStatus::MissingToolchain,
                    "`adb` is required for this capability.",
                    Some("Install Android Platform Tools and verify in Environment Doctor."),
                )
            } else {
                (
                    CapabilityStatus::Supported,
                    "Supported locally via `adb`.",
                    None,
                )
            }
        }
        CapabilityKey::ScreenMirror => {
            if !has_scrcpy {
                (
                    CapabilityStatus::MissingToolchain,
                    "`scrcpy` is required for low-latency mirroring and input control.",
                    Some("Install scrcpy and re-run Environment Doctor."),
                )
            } else {
                (
                    CapabilityStatus::Supported,
                    "Supported locally via `scrcpy` sidecar.",
                    None,
                )
            }
        }
        CapabilityKey::NetworkInspect | CapabilityKey::FaultInjection => {
            if !has_mitm {
                (
                    CapabilityStatus::MissingToolchain,
                    "`mitmproxy` sidecar not installed.",
                    Some("Install mitmproxy to enable HTTP/HTTPS inspection and fault injection."),
                )
            } else {
                (
                    CapabilityStatus::RequiresDebugBuild,
                    "HTTPS interception requires user CA trust (network_security_config) and no certificate pinning. Pinned/raw-socket traffic is flagged explicitly.",
                    Some("Use a debug build with user CA enabled; MobiTether will flag any TLS handshake failures honestly."),
                )
            }
        }
        CapabilityKey::StorageInspect => (
            CapabilityStatus::RequiresDebugBuild,
            "App sandbox and SQLite inspection requires a debuggable APK (`run-as`) or rooted emulator.",
            Some("Install a debuggable build or use an AOSP userdebug emulator image."),
        ),
        CapabilityKey::UiAutomation => {
            if !has_adb {
                (
                    CapabilityStatus::MissingToolchain,
                    "`adb` is required for Android UI automation.",
                    Some("Install Android Platform Tools."),
                )
            } else {
                (
                    CapabilityStatus::Supported,
                    "Supported via UI Automator / `agent-device` / Maestro adapter.",
                    None,
                )
            }
        }
    }
}

fn evaluate_ios<F: Fn(&str) -> bool>(
    key: CapabilityKey,
    host_os: HostOs,
    device_kind: DeviceKind,
    remote_mac_connected: bool,
    has_tool: &F,
) -> (CapabilityStatus, &'static str, Option<&'static str>) {
    if device_kind == DeviceKind::Emulator {
        return (
            CapabilityStatus::Unsupported,
            "iOS uses Xcode Simulators or Physical iPhones/iPads, not Android Emulators.",
            Some("Switch device kind to Simulator or Physical."),
        );
    }

    let is_local_mac = host_os == HostOs::MacOs;
    if !is_local_mac && !remote_mac_connected {
        return match (device_kind, key) {
            (
                DeviceKind::Physical,
                CapabilityKey::AppInstall | CapabilityKey::LiveLogs | CapabilityKey::CrashReports,
            ) => (
                CapabilityStatus::Partial,
                "Limited physical iOS operations may work via libimobiledevice/go-ios, but full Xcode/devicectl workflows require a Mac.",
                Some("Connect your own Mac via BYOI Remote Mac Tether (LAN / Tailscale / SSH)."),
            ),
            _ => (
                CapabilityStatus::RemoteMacRequired,
                "iOS Simulator, Xcode, simctl, devicectl, and XCTest require macOS with Xcode.",
                Some("Open Remote Tether Wizard to connect a user-owned Mac (LAN, Tailscale, WireGuard, or SSH)."),
            ),
        };
    }

    if is_local_mac && !has_tool("xcrun") {
        return (
            CapabilityStatus::MissingToolchain,
            "Xcode Command Line Tools (`xcrun`) not detected on this Mac.",
            Some("Install Xcode and run `xcode-select --install`."),
        );
    }

    match key {
        CapabilityKey::DeviceLifecycle
        | CapabilityKey::AppInstall
        | CapabilityKey::ScreenshotRecord
        | CapabilityKey::LiveLogs
        | CapabilityKey::CrashReports
        | CapabilityKey::UiAutomation => (
            CapabilityStatus::Supported,
            if is_local_mac {
                "Supported locally via Xcode (`simctl` / `devicectl`)."
            } else {
                "Supported via tethered BYOI Remote Mac Agent (`simctl` / `devicectl`)."
            },
            None,
        ),
        CapabilityKey::ScreenMirror => match device_kind {
            DeviceKind::Simulator => (
                CapabilityStatus::Supported,
                "Simulator frame stream & input control supported via Mac host.",
                None,
            ),
            DeviceKind::Physical => (
                CapabilityStatus::Partial,
                "Physical iPhone USB preview is view-only without XCTest/CoreDevice control.",
                Some("Enable Developer Mode & trusted signing for interactive XCTest control."),
            ),
            DeviceKind::Emulator => unreachable!(),
        },
        CapabilityKey::NetworkInspect | CapabilityKey::FaultInjection => (
            CapabilityStatus::RequiresDebugBuild,
            "HTTPS inspection requires trusted proxy CA and no certificate pinning. Simulators support per-app/system proxy; physical devices use Wi-Fi proxy.",
            Some("Install MobiTether CA into the Simulator/device and use an unpinned debug build."),
        ),
        CapabilityKey::StorageInspect => match device_kind {
            DeviceKind::Simulator => (
                CapabilityStatus::Supported,
                if is_local_mac {
                    "Full Simulator app container & SQLite inspection available on the local Mac host."
                } else {
                    "Full Simulator app container & SQLite inspection via the tethered BYOI Mac agent."
                },
                None,
            ),
            DeviceKind::Physical => (
                CapabilityStatus::Partial,
                "Physical iOS sandbox inspection requires a development-signed app container.",
                Some("Use a development-signed build with Xcode provisioning."),
            ),
            DeviceKind::Emulator => unreachable!(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_without_remote_mac_requires_remote_for_ios_simulator() {
        let matrix = evaluate_capability_matrix(
            HostOs::Windows,
            Platform::Ios,
            DeviceKind::Simulator,
            false,
            None,
        );
        assert_eq!(matrix.entries.len(), CapabilityKey::ALL.len());
        assert!(matrix
            .entries
            .iter()
            .all(|e| e.status == CapabilityStatus::RemoteMacRequired));
    }

    #[test]
    fn windows_with_remote_mac_unlocks_ios_simulator() {
        let matrix = evaluate_capability_matrix(
            HostOs::Windows,
            Platform::Ios,
            DeviceKind::Simulator,
            true,
            None,
        );
        let lifecycle = matrix
            .entries
            .iter()
            .find(|e| e.key == CapabilityKey::DeviceLifecycle)
            .unwrap();
        assert_eq!(lifecycle.status, CapabilityStatus::Supported);

        let network = matrix
            .entries
            .iter()
            .find(|e| e.key == CapabilityKey::NetworkInspect)
            .unwrap();
        assert_eq!(network.status, CapabilityStatus::RequiresDebugBuild);
    }

    #[test]
    fn android_network_never_claims_unconditional_https_capture() {
        let matrix = evaluate_capability_matrix(
            HostOs::Linux,
            Platform::Android,
            DeviceKind::Emulator,
            false,
            None,
        );
        let network = matrix
            .entries
            .iter()
            .find(|e| e.key == CapabilityKey::NetworkInspect)
            .unwrap();
        assert_eq!(network.status, CapabilityStatus::RequiresDebugBuild);
    }
}
