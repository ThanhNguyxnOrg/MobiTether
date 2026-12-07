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

export type OracleAssertion =
  | { kind: "no_crashes" }
  | { kind: "no_http_5xx" }
  | { kind: "max_latency_ms"; max_ms: number; url_contains?: string | null }
  | { kind: "log_contains"; pattern: string }
  | { kind: "log_not_contains"; pattern: string }
  | { kind: "traffic_url_seen"; url_contains: string; expected_status?: number | null }
  | { kind: "realistic_poc_integrity" };

export interface OracleSessionInput {
  realistic_poc: boolean;
  network_mock_active: boolean;
  proxy_tampering_active: boolean;
  logs: LogEntry[];
  traffic: TrafficEvent[];
}

export type OracleVerdict = "pass" | "fail" | "inconclusive";

export interface AssertionOutcome {
  assertion: OracleAssertion;
  label: string;
  passed: boolean;
  status: OracleVerdict;
  detail: string;
}

export interface OracleReport {
  passed: boolean;
  status: OracleVerdict;
  passed_count: number;
  failed_count: number;
  inconclusive_count: number;
  results: AssertionOutcome[];
}

export interface UiNode {
  id: string;
  role: string;
  label?: string | null;
  text?: string | null;
  clickable: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
  screen: string;
}

export interface A11yIssue {
  code: string;
  severity: "error" | "warning";
  screen: string;
  node_id: string;
  message: string;
  remediation: string;
}

export interface A11yAuditReport {
  passed: boolean;
  total_nodes: number;
  error_count: number;
  warning_count: number;
  issues: A11yIssue[];
}

export interface Recipe {
  name: string;
  description: string;
  target_platform: string;
  realistic_poc: boolean;
  steps: Array<Record<string, unknown>>;
  assertions: OracleAssertion[];
}

export interface RecipeValidation {
  valid: boolean;
  step_count: number;
  assertion_count: number;
  errors: string[];
  warnings: string[];
}
