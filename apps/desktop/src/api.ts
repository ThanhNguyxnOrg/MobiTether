import { invoke } from "@tauri-apps/api/core";
import type {
  CapabilityMatrix,
  Device,
  DeviceKind,
  DoctorReport,
  LogEntry,
  Platform,
  TrafficEvent,
} from "./types";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** True when running in a plain browser (vite dev / preview) with mock data instead of native IPC. */
export const isPreviewRuntime = !isTauriRuntime();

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
  const remoteMac = Boolean(remoteToken);
  return Promise.all(
    PREVIEW_DEVICES.map(async (d) => ({
      ...d,
      capabilities: await evaluateCapabilities(d.platform, d.kind, remoteMac),
    })),
  );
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
  return PREVIEW_LOGS.slice(-limit);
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
  return PREVIEW_TRAFFIC.slice(-limit);
}

export async function startNetworkProxy(port = 8888): Promise<number> {
  if (isTauriRuntime()) {
    return invoke<number>("start_network_proxy", { port });
  }
  return 48888;
}

export async function exportHarFile(outPath = "./mobitether-session.har", redact = true): Promise<number> {
  if (isTauriRuntime()) {
    return invoke<number>("export_har_file", { outPath, redact });
  }
  return PREVIEW_TRAFFIC.length;
}

export async function attachAndroidProxy(deviceId: string, port = 8888): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>("attach_android_proxy", { deviceId, port });
  }
  return `[preview] Attached Android proxy on ${deviceId} -> 127.0.0.1:${port}`;
}

export async function detachAndroidProxy(deviceId: string, port = 8888): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>("detach_android_proxy", { deviceId, port });
  }
  return `[preview] Detached Android proxy on ${deviceId} (port ${port})`;
}

// ---------------------------------------------------------------------------
// Browser-preview fixtures (never used inside the native Tauri runtime).
// ---------------------------------------------------------------------------

const PREVIEW_DEVICES: Omit<Device, "capabilities">[] = [
  {
    id: "emulator-5554",
    name: "Pixel 8 API 35",
    platform: "android",
    kind: "emulator",
    os_version: "Android 15",
    transport: "adb · local",
    online: true,
  },
  {
    id: "R5CW30ABCDE",
    name: "Galaxy S23",
    platform: "android",
    kind: "physical",
    os_version: "Android 14",
    transport: "adb · USB",
    online: true,
  },
  {
    id: "00008110-001A2B3C4D5E",
    name: "iPhone 15 Pro",
    platform: "ios",
    kind: "physical",
    os_version: "iOS 18.1",
    transport: "go-ios · USB",
    online: true,
  },
];

const PREVIEW_LOGS: LogEntry[] = [
  { timestamp: "12-02 14:31:02.114", level: "info", tag: "ActivityTaskManager", message: "START u0 {act=android.intent.action.VIEW dat=tg://resolve?domain=telegram cmp=org.telegram.messenger/.DefaultIcon}", is_crash: false },
  { timestamp: "12-02 14:31:02.388", level: "debug", tag: "tgnet", message: "Connection 1 opened to DC2 (149.154.167.51:443)", is_crash: false },
  { timestamp: "12-02 14:31:02.902", level: "info", tag: "AuthController", message: "Received login token payload, validating session state", is_crash: false },
  { timestamp: "12-02 14:31:03.017", level: "warn", tag: "AuthController", message: "Session flagged as pending_2fa, presenting password screen", is_crash: false },
  { timestamp: "12-02 14:31:03.442", level: "debug", tag: "Choreographer", message: "Skipped 31 frames! The application may be doing too much work on its main thread.", is_crash: false },
  { timestamp: "12-02 14:31:04.120", level: "error", tag: "AuthController", message: "Unexpected state transition: pending_2fa -> authorized without password verification", is_crash: false },
  { timestamp: "12-02 14:31:04.551", level: "info", tag: "MessagesController", message: "Loaded 48 dialogs from cache", is_crash: false },
  { timestamp: "12-02 14:31:06.003", level: "fatal", tag: "AndroidRuntime", message: "FATAL EXCEPTION: main java.lang.IllegalStateException: Session not initialized at org.telegram.ui.LoginActivity.onAuthSuccess(LoginActivity.java:1842)", is_crash: true },
];

const PREVIEW_TRAFFIC: TrafficEvent[] = [
  { timestamp: "14:31:01.902", kind: "request", method: "GET", url: "https://config.example.app/v2/bootstrap", status: 200, duration_ms: 142, mocked: false, chaos_applied: null, tls_pinned: false, note: null },
  { timestamp: "14:31:02.205", kind: "request", method: "POST", url: "https://api.example.app/v1/auth/token", status: 200, duration_ms: 388, mocked: false, chaos_applied: null, tls_pinned: false, note: null },
  { timestamp: "14:31:02.390", kind: "tls_failed_client", method: "CONNECT", url: "149.154.167.51:443", status: 0, duration_ms: 12, mocked: false, chaos_applied: null, tls_pinned: true, note: "Client rejected MITM certificate (certificate pinning or MTProto). Traffic not decrypted." },
  { timestamp: "14:31:02.811", kind: "request", method: "GET", url: "https://api.example.app/v1/profile/me", status: 200, duration_ms: 96, mocked: false, chaos_applied: null, tls_pinned: false, note: null },
  { timestamp: "14:31:03.120", kind: "request", method: "GET", url: "https://cdn.example.app/avatars/u_8812.webp", status: 200, duration_ms: 731, mocked: false, chaos_applied: null, tls_pinned: false, note: null },
  { timestamp: "14:31:04.006", kind: "request", method: "POST", url: "https://api.example.app/v1/auth/2fa/verify", status: 401, duration_ms: 214, mocked: false, chaos_applied: null, tls_pinned: false, note: null },
  { timestamp: "14:31:04.480", kind: "request", method: "GET", url: "https://api.example.app/v1/dialogs?limit=50", status: 200, duration_ms: 1240, mocked: false, chaos_applied: null, tls_pinned: false, note: null },
];
