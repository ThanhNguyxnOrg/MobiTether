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
