use mobitether_domain::{LogEntry, ReproBundleManifest, SessionMode, TimelineEvent};

use crate::redact::redact_sensitive_text;

// Author-written Markdown may contain inline code; redact its contents before restoring
// delimiters. Backticks embedded in an unquoted credential are not code-span openers.
fn redact_markdown_text(input: &str) -> String {
    let mut out = String::new();
    let mut rest = input;
    while let Some(open) = rest.find('`') {
        if open > 0 && !rest.as_bytes()[open - 1].is_ascii_whitespace() {
            break;
        }
        let Some(close) = rest[open + 1..].find('`').map(|pos| open + 1 + pos) else {
            break;
        };
        out.push_str(&redact_sensitive_text(&rest[..open]));
        out.push('`');
        out.push_str(&redact_sensitive_text(&rest[open + 1..close]));
        out.push('`');
        rest = &rest[close + 1..];
    }
    out.push_str(&redact_sensitive_text(rest));
    out
}

/// Renders a security-triage & QA-ready Markdown report (`poc-report.md`)
/// synchronized to the session's relative timestamps.
#[allow(clippy::too_many_arguments)]
pub fn render_poc_markdown_report(
    title: &str,
    summary: Option<&str>,
    expected_vs_actual: Option<(&str, &str)>,
    manifest: &ReproBundleManifest,
    events: &[TimelineEvent],
    logs: &[LogEntry],
    artifacts: &[String],
    redact_secrets: bool,
) -> String {
    let mut md = String::new();
    let safe = |text: &str| {
        if redact_secrets {
            redact_sensitive_text(text)
        } else {
            text.to_string()
        }
    };
    let safe_md = |text: &str| {
        if redact_secrets {
            redact_markdown_text(text)
        } else {
            text.to_string()
        }
    };

    md.push_str(&format!("# {}\n\n", safe_md(title)));

    if let Some(sum) = summary {
        md.push_str(&safe_md(sum.trim()));
        md.push_str("\n\n");
    }

    // Verification & Conditions Banner
    let mode_label = match manifest.mode {
        SessionMode::RealisticPoc => "Realistic PoC Mode (Untampered Client)",
        SessionMode::Standard => "Standard Debug / QA Session",
    };
    md.push_str("## 1. Verification Conditions\n\n");
    md.push_str(&format!("- **Session Mode**: `{}`\n", mode_label));
    md.push_str(&format!(
        "- **Network Mocking**: `{}`\n",
        if manifest.network_mock_active {
            "ON"
        } else {
            "OFF"
        }
    ));
    md.push_str(&format!(
        "- **Proxy Tampering**: `{}`\n",
        if manifest.proxy_tampering_active {
            "ON"
        } else {
            "OFF"
        }
    ));
    md.push_str(&format!(
        "- **Captured At (UTC)**: `{}`\n\n",
        manifest.created_at.to_rfc3339()
    ));

    // Environment Metadata
    md.push_str("## 2. Affected Environment\n\n");
    md.push_str("| Field | Value |\n| :--- | :--- |\n");
    md.push_str(&format!(
        "| **Platform** | `{:?}` ({:?}) |\n",
        manifest.platform, manifest.device_kind
    ));
    md.push_str(&format!(
        "| **Device** | `{}` |\n",
        safe(&manifest.device_name)
    ));
    md.push_str(&format!(
        "| **OS Version** | `{}` |\n",
        safe(manifest.os_version.as_deref().unwrap_or("Unknown"))
    ));
    md.push_str(&format!(
        "| **App Identifier** | `{}` |\n",
        safe(
            manifest
                .app_identifier
                .as_deref()
                .unwrap_or("Not specified")
        )
    ));
    md.push_str(&format!(
        "| **App Version** | `{}` |\n",
        safe(manifest.app_version.as_deref().unwrap_or("Not specified"))
    ));
    md.push_str(&format!(
        "| **Host OS** | `{}` |\n\n",
        manifest.host_os.label()
    ));

    if let Some((expected, actual)) = expected_vs_actual {
        md.push_str("## 3. Expected vs. Observed Impact\n\n");
        md.push_str(&format!("- **Expected**: {}\n", safe_md(expected)));
        md.push_str(&format!("- **Observed Impact**: {}\n\n", safe_md(actual)));
    }

    // Synchronized Timeline
    md.push_str("## 4. Steps to Reproduce & Synchronized Timeline\n\n");
    if events.is_empty() {
        md.push_str("_No timeline events recorded._\n\n");
    } else {
        let base_ts = manifest.created_at;
        md.push_str(
            "| Video Offset | Kind | Severity | Event |\n| :---: | :---: | :---: | :--- |\n",
        );
        for ev in events {
            let delta = (ev.timestamp - base_ts).num_milliseconds().max(0);
            let mins = delta / 60_000;
            let secs = (delta % 60_000) / 1_000;
            let ms = delta % 1_000;
            let text = if redact_secrets {
                redact_markdown_text(&ev.summary)
            } else {
                ev.summary.clone()
            };
            md.push_str(&format!(
                "| `{mins:02}:{secs:02}.{ms:03}` | `{:?}` | `{:?}` | {} |\n",
                ev.kind, ev.severity, text
            ));
        }
        md.push('\n');
    }

    // Crash Highlights
    let crashes: Vec<&LogEntry> = logs.iter().filter(|l| l.is_crash).collect();
    if !crashes.is_empty() {
        md.push_str("## 5. Detected Crash / Fatal Log Highlights\n\n```text\n");
        for c in crashes.iter().take(30) {
            let line = format!("[{:?}/{}] {}", c.level, c.tag, c.message);
            let safe = if redact_secrets {
                redact_sensitive_text(&line)
            } else {
                line
            };
            md.push_str(&safe);
            md.push('\n');
        }
        md.push_str("```\n\n");
    }

    // Attached Evidence
    md.push_str("## 6. Attached Evidence Files\n\n");
    md.push_str("- `manifest.json` — Machine-readable session metadata (AI/MCP compatible)\n");
    md.push_str("- `timeline.jsonl` — Full structured timeline events\n");
    if !logs.is_empty() {
        md.push_str("- `logs.jsonl` — Captured device logs\n");
    }
    if !crashes.is_empty() {
        md.push_str("- `crash.txt` — Extracted crash / fatal highlights\n");
    }
    for art in artifacts {
        md.push_str(&format!("- `artifacts/{}`\n", safe(art)));
    }

    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_code_spans_without_leaking_literal_backtick_credentials() {
        assert_eq!(
            redact_markdown_text("Observed `password=value`"),
            "Observed `password=[REDACTED]`"
        );
        assert_eq!(
            redact_markdown_text("Observed password=alpha`tail"),
            "Observed password=[REDACTED]"
        );
    }
}
