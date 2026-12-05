pub mod redact;
pub mod report;

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use mobitether_domain::{
    DeviceKind, EventSeverity, HostOs, LogEntry, Platform, ReproBundleManifest, SessionMode,
    TimelineEvent, TimelineEventKind,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub use redact::redact_sensitive_text;
pub use report::render_poc_markdown_report;

#[derive(Debug, Error)]
pub enum ReproError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("zip archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("missing manifest.json in reproduction bundle")]
    MissingManifest,
}

pub type Result<T> = std::result::Result<T, ReproError>;

// Scrub string values before serialization so header redaction cannot truncate JSONL syntax.
fn serialize_evidence(value: &impl Serialize, redact: bool) -> serde_json::Result<String> {
    fn scrub(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::String(text) => *text = redact_sensitive_text(text),
            serde_json::Value::Array(items) => items.iter_mut().for_each(scrub),
            serde_json::Value::Object(fields) => fields.values_mut().for_each(scrub),
            _ => {}
        }
    }
    let mut value = serde_json::to_value(value)?;
    if redact {
        scrub(&mut value);
    }
    serde_json::to_string(&value)
}

/// Input configuration for building a portable Reproduction / PoC Bundle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleBuildRequest {
    pub title: String,
    pub summary: Option<String>,
    pub expected: Option<String>,
    pub actual_impact: Option<String>,
    pub mode: SessionMode,
    pub network_mock_active: bool,
    pub proxy_tampering_active: bool,
    pub device_name: String,
    pub platform: Platform,
    pub device_kind: DeviceKind,
    pub os_version: Option<String>,
    pub app_identifier: Option<String>,
    pub app_version: Option<String>,
    pub steps: Vec<String>,
    pub logs: Vec<LogEntry>,
    pub artifact_paths: Vec<PathBuf>,
    pub redact_secrets: bool,
}

/// Summary returned after exporting a `.zip` Reproduction / PoC Bundle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedBundle {
    pub bundle_path: String,
    pub bytes: u64,
    pub manifest: ReproBundleManifest,
    pub markdown_preview: String,
}

/// Builds and writes a complete, portable `.zip` Reproduction / PoC Bundle containing:
/// - `manifest.json`
/// - `poc-report.md`
/// - `timeline.jsonl`
/// - `logs.jsonl` (optional)
/// - `crash.txt` (auto-extracted if crash logs exist)
/// - `artifacts/*` (attached MP4 videos, PNG screenshots, HAR files)
pub fn export_repro_bundle(req: &BundleBuildRequest, out_zip: &Path) -> Result<ExportedBundle> {
    let session_id = Uuid::new_v4();
    let created_at: DateTime<Utc> = Utc::now();

    let mut events: Vec<TimelineEvent> = Vec::new();
    events.push(TimelineEvent {
        id: Uuid::new_v4(),
        session_id,
        timestamp: created_at,
        kind: TimelineEventKind::Session,
        severity: EventSeverity::Info,
        summary: format!(
            "Session started on {} ({:?} {:?})",
            req.device_name, req.platform, req.device_kind
        ),
        payload_ref: None,
    });

    for (idx, step) in req.steps.iter().enumerate() {
        let ts = created_at + chrono::Duration::seconds((idx as i64 + 1) * 2);
        events.push(TimelineEvent {
            id: Uuid::new_v4(),
            session_id,
            timestamp: ts,
            kind: TimelineEventKind::Action,
            severity: EventSeverity::Info,
            summary: step.clone(),
            payload_ref: None,
        });
    }

    let crash_lines: Vec<String> = req
        .logs
        .iter()
        .filter(|l| l.is_crash)
        .map(|l| {
            let raw = format!("[{:?}/{}] {}", l.level, l.tag, l.message);
            if req.redact_secrets {
                redact_sensitive_text(&raw)
            } else {
                raw
            }
        })
        .collect();

    if !crash_lines.is_empty() {
        events.push(TimelineEvent {
            id: Uuid::new_v4(),
            session_id,
            timestamp: created_at + chrono::Duration::seconds((req.steps.len() as i64 + 2) * 2),
            kind: TimelineEventKind::Crash,
            severity: EventSeverity::Fatal,
            summary: format!("Detected {} crash/fatal log line(s)", crash_lines.len()),
            payload_ref: Some("crash.txt".to_string()),
        });
    }

    let mut attached_names = Vec::new();
    let mut includes_video = false;
    let mut includes_har = false;
    for path in &req.artifact_paths {
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                let lower = name.to_ascii_lowercase();
                if lower.ends_with(".mp4") || lower.ends_with(".mov") {
                    includes_video = true;
                }
                if lower.ends_with(".har") {
                    includes_har = true;
                }
                attached_names.push(name.to_string());
            }
        }
    }

    let manifest = ReproBundleManifest {
        schema_version: "1.0".to_string(),
        session_id,
        mode: req.mode.clone(),
        network_mock_active: req.network_mock_active,
        proxy_tampering_active: req.proxy_tampering_active,
        created_at,
        host_os: HostOs::current(),
        device_name: req.device_name.clone(),
        platform: req.platform,
        device_kind: req.device_kind,
        os_version: req.os_version.clone(),
        app_identifier: req.app_identifier.clone(),
        app_version: req.app_version.clone(),
        event_count: events.len(),
        includes_har,
        includes_video,
    };

    let expected_vs_actual = match (req.expected.as_deref(), req.actual_impact.as_deref()) {
        (None, None) => None,
        (expected, actual) => Some((
            expected.unwrap_or("_not provided_"),
            actual.unwrap_or("_not provided_"),
        )),
    };

    let markdown = render_poc_markdown_report(
        &req.title,
        req.summary.as_deref(),
        expected_vs_actual,
        &manifest,
        &events,
        &req.logs,
        &attached_names,
        req.redact_secrets,
    );

    if let Some(parent) = out_zip.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let file = File::create(out_zip)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    // 1. manifest.json
    zip.start_file("manifest.json", options)?;
    zip.write_all(serialize_evidence(&manifest, req.redact_secrets)?.as_bytes())?;

    // 2. poc-report.md
    zip.start_file("poc-report.md", options)?;
    zip.write_all(markdown.as_bytes())?;

    // 3. timeline.jsonl
    zip.start_file("timeline.jsonl", options)?;
    for ev in &events {
        let line = serialize_evidence(ev, req.redact_secrets)?;
        zip.write_all(line.as_bytes())?;
        zip.write_all(b"\n")?;
    }

    // 4. logs.jsonl
    if !req.logs.is_empty() {
        zip.start_file("logs.jsonl", options)?;
        for entry in &req.logs {
            let line = serialize_evidence(entry, req.redact_secrets)?;
            zip.write_all(line.as_bytes())?;
            zip.write_all(b"\n")?;
        }
    }

    // 5. crash.txt
    if !crash_lines.is_empty() {
        zip.start_file("crash.txt", options)?;
        zip.write_all(crash_lines.join("\n").as_bytes())?;
    }

    // 6. Attached artifacts (videos, screenshots, HARs)
    for path in &req.artifact_paths {
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                let bytes = std::fs::read(path)?;
                zip.start_file(format!("artifacts/{name}"), options)?;
                zip.write_all(&bytes)?;
            }
        }
    }

    zip.finish()?;

    let meta = std::fs::metadata(out_zip)?;
    Ok(ExportedBundle {
        bundle_path: out_zip.display().to_string(),
        bytes: meta.len(),
        manifest,
        markdown_preview: markdown,
    })
}

/// Reads and verifies `manifest.json` from an existing `.zip` Reproduction Bundle.
pub fn inspect_repro_bundle(zip_path: &Path) -> Result<ReproBundleManifest> {
    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(file)?;
    let manifest_file = archive
        .by_name("manifest.json")
        .map_err(|_| ReproError::MissingManifest)?;
    let manifest: ReproBundleManifest = serde_json::from_reader(manifest_file)?;
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mobitether_domain::LogLevel;
    use std::io::Read;

    #[test]
    fn redaction_preserves_structured_log_syntax_and_opt_out() {
        let entry = LogEntry {
            timestamp: None,
            level: LogLevel::Info,
            tag: "HTTP".to_string(),
            message: "Cookie: session=private; theme=dark".to_string(),
            is_crash: false,
        };
        let safe = serialize_evidence(&entry, true).unwrap();
        let parsed: LogEntry = serde_json::from_str(&safe).unwrap();
        assert_eq!(parsed.message, "Cookie: [REDACTED]");
        let raw: LogEntry =
            serde_json::from_str(&serialize_evidence(&entry, false).unwrap()).unwrap();
        assert_eq!(raw, entry);
    }

    #[test]
    fn exports_and_inspects_realistic_poc_zip_bundle() {
        let tmp_dir = std::env::temp_dir().join(format!("mobitether_test_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&tmp_dir).unwrap();
        let fake_video = tmp_dir.join("poc-flow.mp4");
        std::fs::write(&fake_video, b"FAKE_MP4_BYTES").unwrap();
        let out_zip = tmp_dir.join("auth-poc-bundle.zip");

        let req = BundleBuildRequest {
            title: "Auth Flow State Issue on iOS Client".to_string(),
            summary: Some("Captured password=private_summary".to_string()),
            expected: Some("Client rejects expired auth state.".to_string()),
            actual_impact: Some("Client enters inconsistent session state.".to_string()),
            mode: SessionMode::RealisticPoc,
            network_mock_active: false,
            proxy_tampering_active: false,
            device_name: "iPhone 16 Pro".to_string(),
            platform: Platform::Ios,
            device_kind: DeviceKind::Physical,
            os_version: Some("18.2".to_string()),
            app_identifier: Some("com.example.client".to_string()),
            app_version: Some("11.4.0".to_string()),
            steps: vec![
                "Launch affected client from clean state".to_string(),
                "Open deep link with Authorization: Bearer secret_token_123".to_string(),
                "{\n  \"note\": \"left|right\",\n  \"password\": \"private_json\"\n}".to_string(),
                "Check C:\\logs\\| then \\\ncontinue".to_string(),
                "`adb pull /sdcard/*/*.txt` and `echo $APP_ID`".to_string(),
            ],
            logs: vec![
                LogEntry {
                    timestamp: Some("12-02 14:00:01.000".to_string()),
                    level: LogLevel::Fatal,
                    tag: "AuthManager".to_string(),
                    message: "FATAL EXCEPTION: token=super_secret_val".to_string(),
                    is_crash: true,
                },
                LogEntry {
                    timestamp: None,
                    level: LogLevel::Info,
                    tag: "HTTP".to_string(),
                    message: "Cookie: session=private_cookie".to_string(),
                    is_crash: false,
                },
            ],
            artifact_paths: vec![fake_video],
            redact_secrets: true,
        };

        let exported = export_repro_bundle(&req, &out_zip).unwrap();
        assert!(exported.bytes > 0);
        assert!(exported.manifest.includes_video);
        assert!(!exported.manifest.network_mock_active);
        assert!(exported.markdown_preview.contains("Realistic PoC Mode"));
        assert!(exported.markdown_preview.contains("[REDACTED]"));
        assert!(!exported.markdown_preview.contains("secret_token_123"));
        assert!(exported.markdown_preview.contains("{<br>"));
        assert!(exported.markdown_preview.contains("left&#124;right"));
        assert!(exported.markdown_preview.contains("C:&#92;logs&#92;&#124;"));
        assert!(exported.markdown_preview.contains("&#92;<br>continue"));
        assert!(exported
            .markdown_preview
            .contains("/sdcard/&#42;/&#42;.txt"));
        assert!(exported.markdown_preview.contains("&#36;APP&#95;ID"));
        assert!(!exported.markdown_preview.contains("private_json"));

        let inspected = inspect_repro_bundle(&out_zip).unwrap();
        assert_eq!(inspected.session_id, exported.manifest.session_id);
        assert_eq!(inspected.device_name, "iPhone 16 Pro");

        let mut archive = zip::ZipArchive::new(File::open(&out_zip).unwrap()).unwrap();
        for name in [
            "manifest.json",
            "poc-report.md",
            "timeline.jsonl",
            "logs.jsonl",
            "crash.txt",
        ] {
            let mut text = String::new();
            archive
                .by_name(name)
                .unwrap()
                .read_to_string(&mut text)
                .unwrap();
            for secret in [
                "private_summary",
                "private_cookie",
                "super_secret_val",
                "secret_token_123",
            ] {
                assert!(
                    !text.contains(secret),
                    "{name} contains a credential fixture"
                );
            }
            if name.ends_with("jsonl") {
                for line in text.lines() {
                    serde_json::from_str::<serde_json::Value>(line).unwrap();
                }
            }
        }

        drop(archive);
        for (expected, actual) in [(Some("Expected only"), None), (None, Some("Observed only"))] {
            let mut partial = req.clone();
            partial.expected = expected.map(str::to_string);
            partial.actual_impact = actual.map(str::to_string);
            let report = export_repro_bundle(&partial, &out_zip)
                .unwrap()
                .markdown_preview;
            assert!(report.contains(expected.or(actual).unwrap()));
            assert!(report.contains("_not provided_"));
        }

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
