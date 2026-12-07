use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Stdio;

use chrono::{DateTime, Utc};
use mobitether_repro::redact_sensitive_text;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("failed to start mitmdump: {0}")]
    Spawn(String),
}

pub type Result<T> = std::result::Result<T, NetworkError>;

/// Dynamic Mock & Chaos Fault Injection rule consumed by `sidecars/mitmproxy-addon/addon.py`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub url_pattern: String,
    pub method: Option<String>,
    pub delay_ms: u64,
    pub drop_connection: bool,
    pub mock_status: Option<u16>,
    pub mock_body: Option<String>,
    pub mock_content_type: Option<String>,
}

/// Built-in 1-click Chaos & Realistic presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChaosPreset {
    /// Zero mocking, zero delay, zero drops — required for Realistic PoC Mode.
    CleanRealistic,
    /// Simulates high-latency mobile 3G network (800ms delay on all requests).
    Slow3g,
    /// Injects HTTP 500 Internal Server Error on `/api/` endpoints to test client resilience.
    FlakyBackend500,
    /// Drops connections to test offline & reconnect handling.
    OfflineDrop,
}

impl ChaosPreset {
    pub fn to_rules(self) -> Vec<NetworkRule> {
        match self {
            Self::CleanRealistic => Vec::new(),
            Self::Slow3g => vec![NetworkRule {
                id: Uuid::new_v4().to_string(),
                name: "Chaos: Slow 3G (800ms latency)".to_string(),
                enabled: true,
                url_pattern: "*".to_string(),
                method: None,
                delay_ms: 800,
                drop_connection: false,
                mock_status: None,
                mock_body: None,
                mock_content_type: None,
            }],
            Self::FlakyBackend500 => vec![NetworkRule {
                id: Uuid::new_v4().to_string(),
                name: "Chaos: Backend 500 on /api/".to_string(),
                enabled: true,
                url_pattern: "/api/".to_string(),
                method: None,
                delay_ms: 150,
                drop_connection: false,
                mock_status: Some(500),
                mock_body: Some(r#"{"error":"injected_500","source":"mobitether-chaos"}"#.to_string()),
                mock_content_type: Some("application/json".to_string()),
            }],
            Self::OfflineDrop => vec![NetworkRule {
                id: Uuid::new_v4().to_string(),
                name: "Chaos: Offline Connection Drop".to_string(),
                enabled: true,
                url_pattern: "*".to_string(),
                method: None,
                delay_ms: 0,
                drop_connection: true,
                mock_status: None,
                mock_body: None,
                mock_content_type: None,
            }],
        }
    }
}

/// Single HTTP/HTTPS or Honest TLS Pinning event emitted by the mitmproxy addon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrafficEvent {
    pub timestamp: Option<DateTime<Utc>>,
    pub kind: String,
    pub method: String,
    pub url: String,
    pub status: u16,
    pub duration_ms: u64,
    pub mocked: bool,
    pub chaos_applied: Option<String>,
    pub tls_pinned: bool,
    pub note: Option<String>,
}

/// Persists active Mock & Chaos rules atomically for the running mitmproxy sidecar.
pub fn write_rules(rules_path: &Path, rules: &[NetworkRule]) -> Result<()> {
    if let Some(parent) = rules_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(rules)?;
    std::fs::write(rules_path, json)?;
    Ok(())
}

/// Reads captured traffic events from a JSONL log emitted by the mitmproxy sidecar.
pub fn read_traffic_events(events_path: &Path, limit: usize) -> Result<Vec<TrafficEvent>> {
    read_events(events_path, limit, false)
}

/// For verdicts, reject malformed evidence rather than silently ignoring it.
pub fn read_traffic_events_strict(events_path: &Path, limit: usize) -> Result<Vec<TrafficEvent>> {
    read_events(events_path, limit, true)
}

fn read_events(events_path: &Path, limit: usize, strict: bool) -> Result<Vec<TrafficEvent>> {
    if limit == 0 {
        return Ok(Vec::new());
    }
    match std::fs::metadata(events_path) {
        Ok(metadata) if !metadata.is_file() => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "traffic evidence must be a regular file",
            ).into());
        }
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    }
    let reader = BufReader::new(std::fs::File::open(events_path)?);
    let mut events = VecDeque::new();
    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<TrafficEvent>(&line) {
            Ok(event) => {
                if events.len() == limit {
                    events.pop_front();
                }
                events.push_back(event);
            }
            Err(err) if strict => return Err(err.into()),
            Err(_) => {}
        }
    }
    Ok(events.into_iter().collect())
}

/// Converts captured `TrafficEvent`s into a standards-compliant HAR 1.2 JSON file
/// (with optional Auto-Redaction for URLs/tokens) ready to attach to a Repro/PoC Bundle.
pub fn export_har(events: &[TrafficEvent], out_har: &Path, redact_secrets: bool) -> Result<usize> {
    let entries: Vec<Value> = events
        .iter()
        .map(|ev| {
            let safe_url = if redact_secrets {
                redact_sensitive_text(&ev.url)
            } else {
                ev.url.clone()
            };
            json!({
                "startedDateTime": ev.timestamp.unwrap_or_else(Utc::now).to_rfc3339(),
                "time": ev.duration_ms,
                "request": {
                    "method": ev.method,
                    "url": safe_url,
                    "httpVersion": "HTTP/1.1",
                    "headers": [],
                    "queryString": [],
                    "cookies": [],
                    "headersSize": -1,
                    "bodySize": -1
                },
                "response": {
                    "status": ev.status,
                    "statusText": if ev.tls_pinned { "TLS_PINNED_OR_REJECTED" } else { "" },
                    "httpVersion": "HTTP/1.1",
                    "headers": [],
                    "cookies": [],
                    "content": { "size": 0, "mimeType": "application/json" },
                    "redirectURL": "",
                    "headersSize": -1,
                    "bodySize": -1
                },
                "cache": {},
                "timings": { "send": 0, "wait": ev.duration_ms, "receive": 0 },
                "comment": ev.note.clone().unwrap_or_default()
            })
        })
        .collect();

    let har = json!({
        "log": {
            "version": "1.2",
            "creator": {
                "name": "MobiTether Network & Chaos Lab",
                "version": env!("CARGO_PKG_VERSION")
            },
            "entries": entries
        }
    });

    if let Some(parent) = out_har.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(out_har, serde_json::to_string_pretty(&har)?)?;
    Ok(events.len())
}

/// Spawns `mitmdump` with the MobiTether addon wired to `rules_path` and `events_path`.
pub fn spawn_mitmdump(
    port: u16,
    addon_script: &Path,
    rules_path: &Path,
    events_path: &Path,
) -> Result<u32> {
    let child = std::process::Command::new("mitmdump")
        .args(["-p", &port.to_string(), "-s"])
        .arg(addon_script)
        .env("MOBITETHER_RULES_FILE", rules_path)
        .env("MOBITETHER_EVENTS_FILE", events_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| NetworkError::Spawn(e.to_string()))?;
    Ok(child.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_realistic_preset_has_zero_rules_and_chaos_presets_generate_rules() {
        assert!(ChaosPreset::CleanRealistic.to_rules().is_empty());
        let flaky = ChaosPreset::FlakyBackend500.to_rules();
        assert_eq!(flaky.len(), 1);
        assert_eq!(flaky[0].mock_status, Some(500));
    }

    #[test]
    fn parses_tls_pinned_event_and_exports_redacted_har() {
        let tmp = std::env::temp_dir().join(format!("mt_net_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&tmp).unwrap();
        let events_file = tmp.join("events.jsonl");
        let har_file = tmp.join("capture.har");

        let jsonl = r#"{"kind":"http","method":"GET","url":"https://api.example.com/v1/me?token=secret123","status":200,"duration_ms":42,"mocked":false,"chaos_applied":null,"tls_pinned":false,"note":null}
{"kind":"tls_pinned","method":"CONNECT","url":"https://pinned.example.com","status":0,"duration_ms":0,"mocked":false,"chaos_applied":null,"tls_pinned":true,"note":"Client rejected proxy TLS certificate"}
"#;
        std::fs::write(&events_file, jsonl).unwrap();

        let events = read_traffic_events(&events_file, 50).unwrap();
        assert_eq!(events.len(), 2);
        assert!(events[1].tls_pinned);
        let latest = read_traffic_events_strict(&events_file, 1).unwrap();
        assert_eq!(latest, vec![events[1].clone()]);
        assert!(read_traffic_events(&events_file, 0).unwrap().is_empty());
        std::fs::write(&events_file, format!("{jsonl}invalid JSON\n")).unwrap();
        assert!(read_traffic_events_strict(&events_file, 50).is_err());
        assert_eq!(read_traffic_events(&events_file, 50).unwrap(), events);

        let count = export_har(&events, &har_file, true).unwrap();
        assert_eq!(count, 2);
        let har_raw = std::fs::read_to_string(&har_file).unwrap();
        assert!(har_raw.contains("token=[REDACTED]"));
        assert!(!har_raw.contains("secret123"));
        assert!(har_raw.contains("TLS_PINNED_OR_REJECTED"));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
