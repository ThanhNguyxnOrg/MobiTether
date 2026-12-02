import { invoke } from "@tauri-apps/api/core";
import type { CapabilityMatrix, DeviceKind, DoctorReport, Platform } from "./types";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function runDoctor(): Promise<DoctorReport> {
  if (isTauriRuntime()) {
    return invoke<DoctorReport>("run_doctor");
  }
  // Browser-only preview fallback when running `pnpm dev` outside Tauri
  return {
    host_os: "windows",
    generated_at: new Date().toISOString(),
    android_ready: true,
    ios_local_ready: false,
    network_lab_ready: false,
    remote_tether_ready: true,
    checks: [
      {
        id: "adb",
        name: "Android Debug Bridge (adb)",
        category: "Android",
        required_for: ["Android device management", "APK install", "Logcat"],
        status: "available",
        executable_path: "C:\\Android\\platform-tools\\adb.exe",
        version: "Android Debug Bridge version 1.0.41",
        remediation: null,
      },
      {
        id: "scrcpy",
        name: "scrcpy",
        category: "Android",
        required_for: ["Android live screen mirroring & interactive control"],
        status: "available",
        executable_path: "C:\\Tools\\scrcpy\\scrcpy.exe",
        version: "scrcpy 3.1",
        remediation: null,
      },
      {
        id: "xcrun",
        name: "Xcode Command Line Tools (xcrun / simctl)",
        category: "iOS",
        required_for: ["Local iOS Simulator & physical iOS device control"],
        status: "not_applicable",
        executable_path: null,
        version: null,
        remediation:
          "iOS local execution requires macOS with Xcode. Use BYOI Remote Mac Tether to connect your own Mac.",
      },
      {
        id: "mitmproxy",
        name: "mitmproxy / mitmdump",
        category: "Network & Chaos Lab",
        required_for: ["HTTP/HTTPS traffic capture", "Response mocking", "HAR export"],
        status: "missing",
        executable_path: null,
        version: null,
        remediation: "Install mitmproxy (`pipx install mitmproxy` or https://mitmproxy.org).",
      },
      {
        id: "tailscale",
        name: "Tailscale",
        category: "BYOI Remote Tether",
        required_for: ["Private tailnet connection to your remote Mac worker"],
        status: "available",
        executable_path: "C:\\Program Files\\Tailscale\\tailscale.exe",
        version: "1.82.0",
        remediation: null,
      },
    ],
  };
}

export async function evaluateCapabilities(
  platform: Platform,
  deviceKind: DeviceKind,
  remoteMacConnected: boolean,
): Promise<CapabilityMatrix> {
  if (isTauriRuntime()) {
    return invoke<CapabilityMatrix>("evaluate_capabilities", {
      platform,
      deviceKind,
      remoteMacConnected,
    });
  }

  const isIos = platform === "ios";
  const iosBlocked = isIos && !remoteMacConnected;

  return {
    host_os: "windows",
    platform,
    device_kind: deviceKind,
    remote_mac_connected: remoteMacConnected,
    entries: [
      {
        key: "device_lifecycle",
        label: "Device Lifecycle (Boot / Shutdown / Erase)",
        status: iosBlocked ? "remote_mac_required" : "supported",
        reason: iosBlocked
          ? "iOS Simulator, Xcode, simctl, devicectl, and XCTest require macOS with Xcode."
          : isIos
            ? "Supported via tethered BYOI Remote Mac Agent (`simctl` / `devicectl`)."
            : "Fully supported locally via Android Platform Tools / Emulator.",
        remediation: iosBlocked
          ? "Open Remote Tether Wizard to connect your own Mac (LAN, Tailscale, WireGuard, or SSH)."
          : null,
      },
      {
        key: "app_install",
        label: "App Install & Launch (APK/AAB / IPA/.app)",
        status: iosBlocked ? "remote_mac_required" : "supported",
        reason: iosBlocked
          ? "Requires macOS with Xcode or BYOI Remote Mac Agent."
          : "Install, launch, terminate, and clear data supported.",
        remediation: iosBlocked ? "Connect a user-owned Mac via BYOI Remote Tether." : null,
      },
      {
        key: "network_inspect",
        label: "HTTP/HTTPS Traffic Inspector",
        status: iosBlocked ? "remote_mac_required" : "requires_debug_build",
        reason: iosBlocked
          ? "Requires BYOI Remote Mac Agent for Simulator proxy."
          : "HTTPS inspection requires trusted user CA and unpinned debug build. Pinned traffic is flagged explicitly.",
        remediation: "Use a debug build with user CA enabled.",
      },
    ],
  };
}
