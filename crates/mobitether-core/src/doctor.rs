use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::Utc;
use mobitether_domain::{DoctorCheck, DoctorReport, HostOs, ToolAvailability};

struct ToolSpec {
    id: &'static str,
    name: &'static str,
    category: &'static str,
    binaries: &'static [&'static str],
    version_args: &'static [&'static str],
    required_for: &'static [&'static str],
    macos_only: bool,
    remediation: &'static str,
}

const TOOL_SPECS: &[ToolSpec] = &[
    ToolSpec {
        id: "adb",
        name: "Android Debug Bridge (adb)",
        category: "Android",
        binaries: &["adb"],
        version_args: &["version"],
        required_for: &["Android device management", "APK install", "Logcat"],
        macos_only: false,
        remediation: "Install Android Platform Tools and ensure `adb` is on your PATH.",
    },
    ToolSpec {
        id: "emulator",
        name: "Android Emulator",
        category: "Android",
        binaries: &["emulator"],
        version_args: &["-version"],
        required_for: &["Boot/manage local Android AVDs"],
        macos_only: false,
        remediation: "Install Android SDK Emulator via Android Studio SDK Manager or `sdkmanager`.",
    },
    ToolSpec {
        id: "scrcpy",
        name: "scrcpy",
        category: "Android",
        binaries: &["scrcpy"],
        version_args: &["--version"],
        required_for: &["Android live screen mirroring & interactive control"],
        macos_only: false,
        remediation: "Install scrcpy (https://github.com/Genymobile/scrcpy) for low-latency Android mirroring.",
    },
    ToolSpec {
        id: "xcrun",
        name: "Xcode Command Line Tools (xcrun / simctl)",
        category: "iOS",
        binaries: &["xcrun"],
        version_args: &["--version"],
        required_for: &["Local iOS Simulator & physical iOS device control"],
        macos_only: true,
        remediation: "On macOS, install Xcode and run `xcode-select --install`. On Windows/Linux, connect a BYOI Remote Mac Agent.",
    },
    ToolSpec {
        id: "go-ios",
        name: "go-ios (Cross-Platform iPhone USB, MIT)",
        category: "iOS",
        binaries: &["ios"],
        version_args: &["version"],
        required_for: &["No-Mac physical iPhone USB control on Windows/Linux (install IPA, launch, syslog, screenshot)"],
        macos_only: false,
        remediation: "Install go-ios (`npm install -g go-ios` or https://github.com/danielpaulus/go-ios/releases) to debug real iPhones on Windows/Linux without a Mac.",
    },
    ToolSpec {
        id: "pymobiledevice3",
        name: "pymobiledevice3 (Optional External iOS CLI)",
        category: "iOS",
        binaries: &["pymobiledevice3"],
        version_args: &["version"],
        required_for: &["Optional advanced iOS 17+ RSD tunnel, crash pulls, and DVT profiling"],
        macos_only: false,
        remediation: "Optional: install externally via `pipx install pymobiledevice3` (GPL-3.0 external CLI, never bundled into MobiTether core).",
    },
    ToolSpec {
        id: "mitmproxy",
        name: "mitmproxy / mitmdump",
        category: "Network & Chaos Lab",
        binaries: &["mitmdump", "mitmproxy"],
        version_args: &["--version"],
        required_for: &["HTTP/HTTPS traffic capture", "Response mocking", "HAR export"],
        macos_only: false,
        remediation: "Install mitmproxy (`pipx install mitmproxy` or download from https://mitmproxy.org).",
    },
    ToolSpec {
        id: "tailscale",
        name: "Tailscale",
        category: "BYOI Remote Tether",
        binaries: &["tailscale"],
        version_args: &["version"],
        required_for: &["Private tailnet connection to your remote Mac worker"],
        macos_only: false,
        remediation: "Install Tailscale (https://tailscale.com/download) to tether your remote Mac securely without opening public ports.",
    },
    ToolSpec {
        id: "ssh",
        name: "OpenSSH Client",
        category: "BYOI Remote Tether",
        binaries: &["ssh"],
        version_args: &["-V"],
        required_for: &["SSH tunnel to user-owned Mac server or Cloud Mac"],
        macos_only: false,
        remediation: "Install OpenSSH client to tunnel securely to a remote Mac agent.",
    },
    ToolSpec {
        id: "agent-device",
        name: "agent-device (Callstack)",
        category: "Automation",
        binaries: &["agent-device"],
        version_args: &["--version"],
        required_for: &["Accessibility snapshot automation & AI-assisted recipes"],
        macos_only: false,
        remediation: "Optional for Phase 5: install with `npm install -g agent-device`.",
    },
];

/// Runs pre-flight environment diagnostics on the current host.
pub fn run_environment_doctor() -> DoctorReport {
    let host_os = HostOs::current();
    let checks: Vec<DoctorCheck> = TOOL_SPECS
        .iter()
        .map(|spec| check_tool(spec, host_os))
        .collect();

    let is_avail = |id: &str| {
        checks
            .iter()
            .any(|c| c.id == id && c.status == ToolAvailability::Available)
    };

    DoctorReport {
        host_os,
        generated_at: Utc::now(),
        android_ready: is_avail("adb"),
        ios_local_ready: host_os == HostOs::MacOs && is_avail("xcrun"),
        ios_usb_ready: is_avail("go-ios") || is_avail("pymobiledevice3"),
        network_lab_ready: is_avail("mitmproxy"),
        remote_tether_ready: is_avail("tailscale") || is_avail("ssh"),
        checks,
    }
}

fn check_tool(spec: &ToolSpec, host_os: HostOs) -> DoctorCheck {
    if spec.macos_only && host_os != HostOs::MacOs {
        return DoctorCheck {
            id: spec.id.to_string(),
            name: spec.name.to_string(),
            category: spec.category.to_string(),
            required_for: spec.required_for.iter().map(|s| s.to_string()).collect(),
            status: ToolAvailability::NotApplicable,
            executable_path: None,
            version: None,
            remediation: Some(
                "iOS local execution requires macOS with Xcode. Use BYOI Remote Mac Tether to connect your own Mac."
                    .to_string(),
            ),
        };
    }

    for bin in spec.binaries {
        if let Some(path) = find_in_path(bin) {
            let version = probe_version(&path, spec.version_args);
            return DoctorCheck {
                id: spec.id.to_string(),
                name: spec.name.to_string(),
                category: spec.category.to_string(),
                required_for: spec.required_for.iter().map(|s| s.to_string()).collect(),
                status: ToolAvailability::Available,
                executable_path: Some(path.display().to_string()),
                version,
                remediation: None,
            };
        }
    }

    DoctorCheck {
        id: spec.id.to_string(),
        name: spec.name.to_string(),
        category: spec.category.to_string(),
        required_for: spec.required_for.iter().map(|s| s.to_string()).collect(),
        status: ToolAvailability::Missing,
        executable_path: None,
        version: None,
        remediation: Some(spec.remediation.to_string()),
    }
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if is_executable(&candidate) {
            return Some(candidate);
        }
        #[cfg(target_os = "windows")]
        {
            for ext in ["exe", "cmd", "bat"] {
                let with_ext = dir.join(format!("{binary}.{ext}"));
                if with_ext.is_file() {
                    return Some(with_ext);
                }
            }
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    path.is_file()
}

fn probe_version(path: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new(path).args(args).output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let raw = if !stdout.trim().is_empty() {
        stdout.trim()
    } else {
        stderr.trim()
    };
    raw.lines().next().map(|line| line.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doctor_returns_checks_for_all_specs() {
        let report = run_environment_doctor();
        assert_eq!(report.checks.len(), TOOL_SPECS.len());
        if report.host_os != HostOs::MacOs {
            let xcrun = report.checks.iter().find(|c| c.id == "xcrun").unwrap();
            assert_eq!(xcrun.status, ToolAvailability::NotApplicable);
            assert!(!report.ios_local_ready);
        }
    }
}
