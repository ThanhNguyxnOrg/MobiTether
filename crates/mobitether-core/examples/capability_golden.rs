//! Prints the canonical Honest Capability Matrix as a compact, stable snapshot.
//!
//! Regenerate the golden file with:
//!
//! ```text
//! cargo run -p mobitether-core --example capability_golden > \
//!   crates/mobitether-core/tests/capability_matrix.golden.txt
//! ```
//!
//! One line per (host, platform, device, remote-mac) combination, ten
//! `key=status` pairs each. `docs/02` promises the UI never claims a capability
//! the device does not have; this file is that promise in a form a reviewer can
//! read in one sitting.

use mobitether_core::evaluate_capability_matrix;
use mobitether_domain::{CapabilityKey, CapabilityStatus, DeviceKind, HostOs, Platform};

fn status_code(status: CapabilityStatus) -> &'static str {
    match status {
        CapabilityStatus::Supported => "supported",
        CapabilityStatus::Partial => "partial",
        CapabilityStatus::RemoteMacRequired => "remote_mac",
        CapabilityStatus::RequiresDebugBuild => "debug_build",
        CapabilityStatus::MissingToolchain => "missing_toolchain",
        CapabilityStatus::Unsupported => "unsupported",
    }
}

fn key_code(key: CapabilityKey) -> &'static str {
    match key {
        CapabilityKey::DeviceLifecycle => "device_lifecycle",
        CapabilityKey::AppInstall => "app_install",
        CapabilityKey::ScreenMirror => "screen_mirror",
        CapabilityKey::ScreenshotRecord => "screenshot_record",
        CapabilityKey::LiveLogs => "live_logs",
        CapabilityKey::CrashReports => "crash_reports",
        CapabilityKey::NetworkInspect => "network_inspect",
        CapabilityKey::FaultInjection => "fault_injection",
        CapabilityKey::StorageInspect => "storage_inspect",
        CapabilityKey::UiAutomation => "ui_automation",
    }
}

fn main() {
    // `None` doctor = "every external tool is present", so this snapshot is the
    // *device/platform* matrix alone. Tool availability is covered separately by
    // the invariant tests in `tests/capability_matrix.rs`.
    for host in [HostOs::Windows, HostOs::Linux, HostOs::MacOs] {
        for platform in [Platform::Android, Platform::Ios] {
            for device_kind in [
                DeviceKind::Emulator,
                DeviceKind::Simulator,
                DeviceKind::Physical,
            ] {
                for remote_mac in [false, true] {
                    let matrix =
                        evaluate_capability_matrix(host, platform, device_kind, remote_mac, None);
                    let cells: Vec<String> = CapabilityKey::ALL
                        .into_iter()
                        .map(|key| {
                            let entry = matrix
                                .entries
                                .iter()
                                .find(|entry| entry.key == key)
                                .expect("matrix must cover every key");
                            format!("{}={}", key_code(key), status_code(entry.status))
                        })
                        .collect();
                    println!(
                        "{}|{}|{}|remote_mac={}|{}",
                        host.as_debug(),
                        platform.as_debug(),
                        device_kind.as_debug(),
                        remote_mac,
                        cells.join(" ")
                    );
                }
            }
        }
    }
}

/// Small helper so the golden file reads like the CLI output.
trait DebugName {
    fn as_debug(&self) -> &'static str;
}

impl DebugName for HostOs {
    fn as_debug(&self) -> &'static str {
        match self {
            HostOs::Windows => "windows",
            HostOs::Linux => "linux",
            HostOs::MacOs => "macos",
        }
    }
}

impl DebugName for Platform {
    fn as_debug(&self) -> &'static str {
        match self {
            Platform::Android => "android",
            Platform::Ios => "ios",
        }
    }
}

impl DebugName for DeviceKind {
    fn as_debug(&self) -> &'static str {
        match self {
            DeviceKind::Emulator => "emulator",
            DeviceKind::Simulator => "simulator",
            DeviceKind::Physical => "physical",
        }
    }
}
