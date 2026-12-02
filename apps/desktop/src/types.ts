export type HostOs = "windows" | "linux" | "mac_os";
export type Platform = "android" | "ios";
export type DeviceKind = "emulator" | "simulator" | "physical";

export type ToolAvailability = "available" | "missing" | "not_applicable";

export type CapabilityStatus =
  | "supported"
  | "partial"
  | "remote_mac_required"
  | "requires_debug_build"
  | "missing_toolchain"
  | "unsupported";

export interface DoctorCheck {
  id: string;
  name: string;
  category: string;
  required_for: string[];
  status: ToolAvailability;
  executable_path: string | null;
  version: string | null;
  remediation: string | null;
}

export interface DoctorReport {
  host_os: HostOs;
  generated_at: string;
  checks: DoctorCheck[];
  android_ready: boolean;
  ios_local_ready: boolean;
  ios_usb_ready: boolean;
  network_lab_ready: boolean;
  remote_tether_ready: boolean;
}

export interface CapabilityEntry {
  key: string;
  label: string;
  status: CapabilityStatus;
  reason: string;
  remediation: string | null;
}

export interface CapabilityMatrix {
  host_os: HostOs;
  platform: Platform;
  device_kind: DeviceKind;
  remote_mac_connected: boolean;
  entries: CapabilityEntry[];
}

export interface Device {
  id: string;
  name: string;
  platform: Platform;
  kind: DeviceKind;
  os_version: string | null;
  transport: string;
  online: boolean;
  capabilities: CapabilityMatrix;
}

export interface LogEntry {
  timestamp: string | null;
  level: "verbose" | "debug" | "info" | "warn" | "error" | "fatal";
  tag: string;
  message: string;
  is_crash: boolean;
}

export interface BundleBuildRequest {
  title: string;
  summary: string | null;
  expected: string | null;
  actual_impact: string | null;
  mode: "standard" | "realistic_poc";
  network_mock_active: boolean;
  proxy_tampering_active: boolean;
  device_name: string;
  platform: Platform;
  device_kind: DeviceKind;
  os_version: string | null;
  app_identifier: string | null;
  app_version: string | null;
  steps: string[];
  logs: LogEntry[];
  artifact_paths: string[];
  redact_secrets: boolean;
}

export interface ExportedBundle {
  bundle_path: string;
  bytes: number;
  markdown_preview: string;
}

export type ChaosPreset = "clean_realistic" | "slow_3g" | "flaky_backend_500" | "offline_drop";

export interface TrafficEvent {
  timestamp: string | null;
  kind: string;
  method: string;
  url: string;
  status: number;
  duration_ms: number;
  mocked: boolean;
  chaos_applied: string | null;
  tls_pinned: boolean;
  note: string | null;
}
