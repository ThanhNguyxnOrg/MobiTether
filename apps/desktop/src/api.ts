import { invoke } from "@tauri-apps/api/core";
import type { CapabilityMatrix, Device, DeviceKind, DoctorReport, LogEntry, Platform } from "./types";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function runDoctor(): Promise<DoctorReport> {
  if (isTauriRuntime()) {
    return invoke<DoctorReport>("run_doctor");
  }
  return {
    host_os: "windows",
    generated_at: new Date().toISOString(),
    android_ready: true,
    ios_local_ready: false,
    ios_usb_ready: true,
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
        id: "go-ios",
        name: "go-ios (Cross-Platform iPhone USB, MIT)",
        category: "iOS",
        required_for: ["No-Mac physical iPhone USB control on Windows/Linux"],
        status: "available",
        executable_path: "C:\\Tools\\go-ios\\ios.exe",
        version: "go-ios v1.0.174",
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
        key: "screen_mirror",
        label: "Live Screen Mirror & Mouse/Keyboard Control",
        status: iosBlocked ? "remote_mac_required" : "supported",
        reason: iosBlocked
          ? "Requires BYOI Remote Mac Agent for iOS Simulator streaming."
          : "Interactive desktop mouse/keyboard control & uncut PoC MP4 recording.",
        remediation: null,
      },
      {
        key: "network_inspect",
        label: "HTTP/HTTPS Traffic Inspector",
        status: iosBlocked ? "remote_mac_required" : "requires_debug_build",
        reason: iosBlocked
          ? "Requires BYOI Remote Mac Agent for Simulator proxy."
          : "HTTPS inspection requires trusted user CA and unpinned debug build. Pinned/MTProto traffic is flagged honestly.",
        remediation: "Use Realistic PoC Mode (Mock OFF) when submitting security triage videos.",
      },
    ],
  };
}

export async function listDevices(
  remoteUrl?: string,
  remoteToken?: string,
): Promise<Device[]> {
  if (isTauriRuntime()) {
    return invoke<Device[]>("list_devices", {
      remoteUrl: remoteUrl || null,
      remoteToken: remoteToken || null,
    });
  }
  return [];
}

export async function openDeeplink(
  platform: Platform,
  deviceId: string,
  url: string,
): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>("open_deeplink", { platform, deviceId, url });
  }
  return `[preview] Dispatched ${url} to ${platform}:${deviceId}`;
}

export async function spawnAndroidMirror(
  deviceId: string,
  showTouches: boolean,
  recordPath?: string,
): Promise<number> {
  if (isTauriRuntime()) {
    return invoke<number>("spawn_android_mirror", {
      deviceId,
      showTouches,
      recordPath: recordPath || null,
    });
  }
  return 0;
}

export async function readAndroidLogs(deviceId: string, limit = 100): Promise<LogEntry[]> {
  if (isTauriRuntime()) {
    return invoke<LogEntry[]>("read_android_logs", { deviceId, limit });
  }
  return [];
}

export async function probeRemoteAgent(
  remoteUrl: string,
  remoteToken: string,
): Promise<DoctorReport> {
  if (isTauriRuntime()) {
    return invoke<DoctorReport>("probe_remote_agent", { remoteUrl, remoteToken });
  }
  throw new Error("Remote agent probe runs inside the native Tauri desktop app.");
}

export async function exportPocBundle(
  request: import("./types").BundleBuildRequest,
  outZip: string,
): Promise<import("./types").ExportedBundle> {
  if (isTauriRuntime()) {
    return invoke<import("./types").ExportedBundle>("export_poc_bundle", { request, outZip });
  }
  return {
    bundle_path: outZip,
    bytes: 2048,
    markdown_preview: `# ${request.title}\n\n- **Session Mode**: \`${request.mode}\`\n- **Network Mock**: \`${request.network_mock_active ? "ON" : "OFF"}\`\n- **Device**: \`${request.device_name}\` (${request.platform} ${request.device_kind})\n\n## Steps to Reproduce\n${request.steps.map((s, i) => `${i + 1}. ${s}`).join("\n")}\n`,
  };
}

export async function applyChaosPreset(
  preset: import("./types").ChaosPreset,
): Promise<number> {
  if (isTauriRuntime()) {
    return invoke<number>("apply_chaos_preset", { preset });
  }
  return preset === "clean_realistic" ? 0 : 1;
}

export async function readNetworkEvents(
  limit = 100,
): Promise<import("./types").TrafficEvent[]> {
  if (isTauriRuntime()) {
    return invoke<import("./types").TrafficEvent[]>("read_network_events", { limit });
  }
  return [];
}
