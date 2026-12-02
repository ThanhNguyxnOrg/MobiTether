use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Host operating system running the MobiTether desktop workbench or CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostOs {
    Windows,
    Linux,
    MacOs,
}

impl HostOs {
    pub fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(target_os = "macos")]
        {
            Self::MacOs
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            Self::Linux
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Windows => "Windows",
            Self::Linux => "Linux",
            Self::MacOs => "macOS",
        }
    }
}

/// Target mobile platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Android,
    Ios,
}

/// Execution target kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Emulator,
    Simulator,
    Physical,
}

/// How the workbench connects to a device or BYOI remote worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportKind {
    LocalUsb,
    LocalWifi,
    LocalVirtual,
    RemoteLanMdns,
    RemoteTailscale,
    RemoteWireGuard,
    RemoteSsh,
    RemoteCloudMac,
}

/// Individual functional capability in the Honest Capability Matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityKey {
    DeviceLifecycle,
    AppInstall,
    ScreenMirror,
    ScreenshotRecord,
    LiveLogs,
    CrashReports,
    NetworkInspect,
    FaultInjection,
    StorageInspect,
    UiAutomation,
}

impl CapabilityKey {
    pub const ALL: [CapabilityKey; 10] = [
        Self::DeviceLifecycle,
        Self::AppInstall,
        Self::ScreenMirror,
        Self::ScreenshotRecord,
        Self::LiveLogs,
        Self::CrashReports,
        Self::NetworkInspect,
        Self::FaultInjection,
        Self::StorageInspect,
        Self::UiAutomation,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Self::DeviceLifecycle => "Device Lifecycle (Boot / Shutdown / Erase)",
            Self::AppInstall => "App Install & Launch (APK/AAB / IPA/.app)",
            Self::ScreenMirror => "Live Screen Mirror & Control",
            Self::ScreenshotRecord => "Screenshot & Screen Recording",
            Self::LiveLogs => "Live Logs (Logcat / Unified Logs)",
            Self::CrashReports => "Crash Reports & Stack Traces",
            Self::NetworkInspect => "HTTP/HTTPS Traffic Inspector",
            Self::FaultInjection => "Network Chaos & Fault Injection",
            Self::StorageInspect => "DB & App Sandbox Inspector",
            Self::UiAutomation => "UI Automation & Replay",
        }
    }
}

/// Honest support state — prevents silent failures or misleading UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    Supported,
    Partial,
    RemoteMacRequired,
    RequiresDebugBuild,
    MissingToolchain,
    Unsupported,
}

/// Detailed entry in a device's Capability Matrix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityEntry {
    pub key: CapabilityKey,
    pub label: String,
    pub status: CapabilityStatus,
    pub reason: String,
    pub remediation: Option<String>,
}

/// Complete capability evaluation for a specific host/platform/device combination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityMatrix {
    pub host_os: HostOs,
    pub platform: Platform,
    pub device_kind: DeviceKind,
    pub remote_mac_connected: bool,
    pub entries: Vec<CapabilityEntry>,
}

/// Normalized device descriptor managed by the Core Orchestrator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub platform: Platform,
    pub kind: DeviceKind,
    pub os_version: Option<String>,
    pub transport: TransportKind,
    pub online: bool,
    pub capabilities: CapabilityMatrix,
}

/// Installed application metadata on a target device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppInfo {
    pub identifier: String,
    pub name: Option<String>,
    pub version: Option<String>,
}

/// Log severity normalized across Android Logcat and Apple Unified Logs / syslog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Verbose,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

/// Single normalized log line with crash/ANR flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: Option<String>,
    pub level: LogLevel,
    pub tag: String,
    pub message: String,
    pub is_crash: bool,
}

/// Result of a screenshot or video capture action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureResult {
    pub device_id: String,
    pub path: String,
    pub bytes: u64,
    pub captured_at: DateTime<Utc>,
}

/// Availability status of an external CLI/sidecar tool checked by Environment Doctor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolAvailability {
    Available,
    Missing,
    NotApplicable,
}

/// Single check produced by Environment Doctor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub id: String,
    pub name: String,
    pub category: String,
    pub required_for: Vec<String>,
    pub status: ToolAvailability,
    pub executable_path: Option<String>,
    pub version: Option<String>,
    pub remediation: Option<String>,
}

/// Pre-flight environment diagnostics report (separates environment failures from app bugs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DoctorReport {
    pub host_os: HostOs,
    pub generated_at: DateTime<Utc>,
    pub checks: Vec<DoctorCheck>,
    pub android_ready: bool,
    pub ios_local_ready: bool,
    pub ios_usb_ready: bool,
    pub network_lab_ready: bool,
    pub remote_tether_ready: bool,
}

/// Severity of a timeline event in Repro Lab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventSeverity {
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

/// Category of a synchronized event in Repro Lab's Unified Event Timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimelineEventKind {
    Session,
    Action,
    Network,
    Log,
    Crash,
    Capture,
    Oracle,
}

/// Single timestamped event recorded during a test/debug session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub id: Uuid,
    pub session_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub kind: TimelineEventKind,
    pub severity: EventSeverity,
    pub summary: String,
    pub payload_ref: Option<String>,
}

/// Mode flag indicating whether a PoC/Repro session ran under untampered realistic conditions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionMode {
    Standard,
    RealisticPoc,
}

/// Portable metadata manifest stored inside every exported Reproduction / PoC Bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReproBundleManifest {
    pub schema_version: String,
    pub session_id: Uuid,
    pub mode: SessionMode,
    pub network_mock_active: bool,
    pub proxy_tampering_active: bool,
    pub created_at: DateTime<Utc>,
    pub host_os: HostOs,
    pub device_name: String,
    pub platform: Platform,
    pub device_kind: DeviceKind,
    pub os_version: Option<String>,
    pub app_identifier: Option<String>,
    pub app_version: Option<String>,
    pub event_count: usize,
    pub includes_har: bool,
    pub includes_video: bool,
}
