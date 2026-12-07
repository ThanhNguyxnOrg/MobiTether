use std::collections::HashMap;

use mobitether_domain::LogEntry;
use mobitether_network::{ChaosPreset, TrafficEvent};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OracleError {
    #[error("Failed to parse recipe JSON: {0}")]
    InvalidRecipeJson(#[from] serde_json::Error),
}

// ============================================================================
// 1. Deterministic Test Oracle (Human/Deterministic-Decided Pass/Fail)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OracleAssertion {
    /// Fails if any captured log entry is flagged as a crash / FATAL exception.
    NoCrashes,
    /// Fails if any captured network event returned HTTP 5xx.
    NoHttp5xx,
    /// Fails if any matching (or all) network event exceeds `max_ms`.
    MaxLatencyMs {
        max_ms: u64,
        #[serde(default)]
        url_contains: Option<String>,
    },
    /// Passes if at least one log line (tag or message) contains `pattern` (case-insensitive).
    LogContains { pattern: String },
    /// Fails if any log line (tag or message) contains `pattern` (case-insensitive).
    LogNotContains { pattern: String },
    /// Passes if a request matching `url_contains` was observed (optionally with `expected_status`).
    TrafficUrlSeen {
        url_contains: String,
        #[serde(default)]
        expected_status: Option<u16>,
    },
    /// Passes only when the session ran under Realistic PoC conditions (no mocks, no proxy tampering).
    RealisticPocIntegrity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleSessionInput {
    pub realistic_poc: bool,
    pub network_mock_active: bool,
    pub proxy_tampering_active: bool,
    #[serde(default)]
    pub logs: Vec<LogEntry>,
    #[serde(default)]
    pub traffic: Vec<TrafficEvent>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OracleVerdict {
    Pass,
    Fail,
    Inconclusive,
}

impl OracleVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Fail => "FAIL",
            Self::Inconclusive => "INCONCLUSIVE",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssertionOutcome {
    pub assertion: OracleAssertion,
    pub label: String,
    pub passed: bool,
    pub status: OracleVerdict,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleReport {
    pub passed: bool,
    pub status: OracleVerdict,
    pub passed_count: usize,
    pub failed_count: usize,
    pub inconclusive_count: usize,
    pub results: Vec<AssertionOutcome>,
}

pub fn default_oracle_assertions() -> Vec<OracleAssertion> {
    vec![
        OracleAssertion::NoCrashes,
        OracleAssertion::NoHttp5xx,
        OracleAssertion::MaxLatencyMs {
            max_ms: 2000,
            url_contains: None,
        },
        OracleAssertion::RealisticPocIntegrity,
    ]
}

pub fn evaluate_oracle(
    input: &OracleSessionInput,
    assertions: &[OracleAssertion],
) -> OracleReport {
    let mut results = Vec::with_capacity(assertions.len());

    // A TLS rejection/drop is not a completed HTTP response.
    let http = |t: &TrafficEvent| (100..600).contains(&t.status);
    let observed_chaos = input.traffic.iter().any(|t| {
        t.mocked || t.chaos_applied.is_some() || t.kind == "chaos_dropped"
    });

    for assertion in assertions {
        let missing = match assertion {
            OracleAssertion::NoCrashes
            | OracleAssertion::LogContains { .. }
            | OracleAssertion::LogNotContains { .. } if input.logs.is_empty() => {
                Some("No captured logs; cannot evaluate this assertion.")
            }
            OracleAssertion::NoHttp5xx if !input.traffic.iter().any(http) => {
                Some("No completed HTTP responses; cannot evaluate this assertion.")
            }
            OracleAssertion::TrafficUrlSeen { .. } if input.traffic.is_empty() => {
                Some("No captured traffic; cannot evaluate this assertion.")
            }
            OracleAssertion::MaxLatencyMs { url_contains, .. }
                if !input.traffic.iter().any(|t| {
                    http(t) && url_contains.as_ref().is_none_or(|needle| {
                        t.url.to_lowercase().contains(&needle.to_lowercase())
                    })
                }) =>
            {
                Some("No matching completed HTTP responses; cannot evaluate latency.")
            }
            OracleAssertion::RealisticPocIntegrity
                if input.realistic_poc
                    && !input.network_mock_active
                    && !input.proxy_tampering_active
                    && !observed_chaos
                    && input.traffic.is_empty() =>
            {
                Some("No captured traffic; declared clean flags alone are not evidence.")
            }
            _ => None,
        };
        if let Some(detail) = missing {
            results.push(AssertionOutcome {
                assertion: assertion.clone(),
                label: match assertion {
                    OracleAssertion::NoCrashes => "No Fatal Crashes / ANRs",
                    OracleAssertion::NoHttp5xx => "No HTTP 5xx Server Errors",
                    OracleAssertion::MaxLatencyMs { .. } => "Latency budget",
                    OracleAssertion::LogContains { .. } => "Log contains",
                    OracleAssertion::LogNotContains { .. } => "Log excludes",
                    OracleAssertion::TrafficUrlSeen { .. } => "Traffic observed",
                    OracleAssertion::RealisticPocIntegrity => "Realistic PoC Integrity",
                }.to_string(),
                passed: false,
                status: OracleVerdict::Inconclusive,
                detail: detail.to_string(),
            });
            continue;
        }

        let outcome = match assertion {
            OracleAssertion::NoCrashes => {
                let crashes: Vec<&LogEntry> = input.logs.iter().filter(|l| l.is_crash).collect();
                let passed = crashes.is_empty();
                let detail = if passed {
                    format!("0 crashes detected across {} log lines.", input.logs.len())
                } else {
                    format!(
                        "{} crash(es) detected — first: [{}] {}",
                        crashes.len(),
                        crashes[0].tag,
                        crashes[0].message.chars().take(120).collect::<String>()
                    )
                };
                AssertionOutcome {
                    assertion: assertion.clone(),
                    label: "No Fatal Crashes / ANRs".to_string(),
                    passed,
                    status: if passed { OracleVerdict::Pass } else { OracleVerdict::Fail },
                    detail,
                }
            }
            OracleAssertion::NoHttp5xx => {
                let bad: Vec<&TrafficEvent> = input
                    .traffic
                    .iter()
                    .filter(|t| t.status >= 500 && t.status < 600)
                    .collect();
                let passed = bad.is_empty();
                let detail = if passed {
                    format!(
                        "0 HTTP 5xx responses across {} completed HTTP responses.",
                        input.traffic.iter().filter(|t| http(t)).count()
                    )
                } else {
                    format!(
                        "{} HTTP 5xx response(s) — first: {} {} ({})",
                        bad.len(),
                        bad[0].method,
                        bad[0].url,
                        bad[0].status
                    )
                };
                AssertionOutcome {
                    assertion: assertion.clone(),
                    label: "No HTTP 5xx Server Errors".to_string(),
                    passed,
                    status: if passed { OracleVerdict::Pass } else { OracleVerdict::Fail },
                    detail,
                }
            }
            OracleAssertion::MaxLatencyMs {
                max_ms,
                url_contains,
            } => {
                let matching: Vec<&TrafficEvent> = input
                    .traffic
                    .iter()
                    .filter(|t| {
                        http(t) && url_contains
                            .as_ref()
                            .map(|needle| t.url.to_lowercase().contains(&needle.to_lowercase()))
                            .unwrap_or(true)
                    })
                    .collect();
                let slow: Vec<&&TrafficEvent> = matching
                    .iter()
                    .filter(|t| t.duration_ms > *max_ms)
                    .collect();
                let passed = slow.is_empty();
                let detail = if passed {
                    let peak = matching.iter().map(|t| t.duration_ms).max().unwrap_or(0);
                    format!(
                        "All {} matching request(s) stayed within {} ms (peak: {} ms).",
                        matching.len(),
                        max_ms,
                        peak
                    )
                } else {
                    format!(
                        "{} request(s) exceeded {} ms — slowest: {} ({} ms).",
                        slow.len(),
                        max_ms,
                        slow[0].url,
                        slow[0].duration_ms
                    )
                };
                AssertionOutcome {
                    assertion: assertion.clone(),
                    label: match url_contains {
                        Some(u) => format!("Latency ≤ {max_ms} ms ({u})"),
                        None => format!("Latency ≤ {max_ms} ms"),
                    },
                    passed,
                    status: if passed { OracleVerdict::Pass } else { OracleVerdict::Fail },
                    detail,
                }
            }
            OracleAssertion::LogContains { pattern } => {
                let needle = pattern.to_lowercase();
                let matched = input.logs.iter().find(|l| {
                    l.tag.to_lowercase().contains(&needle)
                        || l.message.to_lowercase().contains(&needle)
                });
                let passed = matched.is_some();
                let detail = match matched {
                    Some(l) => format!("Matched in [{}]: {}", l.tag, l.message.chars().take(100).collect::<String>()),
                    None => format!("Pattern \"{pattern}\" not found in {} log lines.", input.logs.len()),
                };
                AssertionOutcome {
                    assertion: assertion.clone(),
                    label: format!("Log contains \"{pattern}\""),
                    passed,
                    status: if passed { OracleVerdict::Pass } else { OracleVerdict::Fail },
                    detail,
                }
            }
            OracleAssertion::LogNotContains { pattern } => {
                let needle = pattern.to_lowercase();
                let matched = input.logs.iter().find(|l| {
                    l.tag.to_lowercase().contains(&needle)
                        || l.message.to_lowercase().contains(&needle)
                });
                let passed = matched.is_none();
                let detail = match matched {
                    None => format!("Forbidden pattern \"{pattern}\" absent across {} log lines.", input.logs.len()),
                    Some(l) => format!("Found forbidden pattern in [{}]: {}", l.tag, l.message.chars().take(100).collect::<String>()),
                };
                AssertionOutcome {
                    assertion: assertion.clone(),
                    label: format!("Log excludes \"{pattern}\""),
                    passed,
                    status: if passed { OracleVerdict::Pass } else { OracleVerdict::Fail },
                    detail,
                }
            }
            OracleAssertion::TrafficUrlSeen {
                url_contains,
                expected_status,
            } => {
                let needle = url_contains.to_lowercase();
                let found = input.traffic.iter().find(|t| {
                    t.url.to_lowercase().contains(&needle)
                        && expected_status.map(|s| t.status == s).unwrap_or(true)
                });
                let passed = found.is_some();
                let detail = match found {
                    Some(t) => format!("Observed {} {} -> HTTP {} ({} ms).", t.method, t.url, t.status, t.duration_ms),
                    None => format!(
                        "No request matching \"{url_contains}\"{} seen in {} traffic events.",
                        expected_status
                            .map(|s| format!(" with status {s}"))
                            .unwrap_or_default(),
                        input.traffic.len()
                    ),
                };
                AssertionOutcome {
                    assertion: assertion.clone(),
                    label: format!("Traffic observed ({url_contains})"),
                    passed,
                    status: if passed { OracleVerdict::Pass } else { OracleVerdict::Fail },
                    detail,
                }
            }
            OracleAssertion::RealisticPocIntegrity => {
                let passed = input.realistic_poc
                    && !input.network_mock_active
                    && !input.proxy_tampering_active
                    && !observed_chaos;
                let detail = if passed {
                    "Declared flags are clean and no mock/chaos was observed in the supplied traffic; this does not attest to the full session.".to_string()
                } else {
                    format!(
                        "Not clean Realistic PoC (realistic_poc={}, mock={}, proxy_tampering={}, observed_chaos={}).",
                        input.realistic_poc, input.network_mock_active, input.proxy_tampering_active, observed_chaos
                    )
                };
                AssertionOutcome {
                    assertion: assertion.clone(),
                    label: "Realistic PoC Integrity (No Mock / No Tampering)".to_string(),
                    passed,
                    status: if passed { OracleVerdict::Pass } else { OracleVerdict::Fail },
                    detail,
                }
            }
        };
        results.push(outcome);
    }

    let passed_count = results.iter().filter(|r| r.status == OracleVerdict::Pass).count();
    let failed_count = results.iter().filter(|r| r.status == OracleVerdict::Fail).count();
    let inconclusive_count = results.len() - passed_count - failed_count;
    let status = if failed_count > 0 {
        OracleVerdict::Fail
    } else if inconclusive_count > 0 || results.is_empty() {
        OracleVerdict::Inconclusive
    } else {
        OracleVerdict::Pass
    };

    OracleReport {
        passed: status == OracleVerdict::Pass,
        status,
        passed_count,
        failed_count,
        inconclusive_count,
        results,
    }
}

// ============================================================================
// 2. Deterministic Accessibility Audit (WCAG / Apple HIG / Material 3)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiNode {
    pub id: String,
    pub role: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub clickable: bool,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    #[serde(default = "default_screen")]
    pub screen: String,
}

fn default_screen() -> String {
    "MainScreen".to_string()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum A11ySeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct A11yIssue {
    pub code: String,
    pub severity: A11ySeverity,
    pub screen: String,
    pub node_id: String,
    pub message: String,
    pub remediation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct A11yAuditReport {
    pub passed: bool,
    pub total_nodes: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub issues: Vec<A11yIssue>,
}

/// Runs deterministic mobile accessibility checks grounded in WCAG 2.2 / Apple HIG / Material 3:
/// - `A11Y_MISSING_LABEL`: clickable control has neither accessibility label nor visible text.
/// - `A11Y_SMALL_TOUCH_TARGET`: clickable control is smaller than 44x44 dp/pt.
/// - `A11Y_OFFSCREEN_INTERACTIVE`: clickable control has zero size or negative origin.
/// - `A11Y_DUPLICATE_ID`: duplicate non-empty resource/accessibility ID on the same screen.
pub fn audit_accessibility(nodes: &[UiNode]) -> A11yAuditReport {
    let mut issues = Vec::new();
    let mut seen_ids: HashMap<(&str, &str), usize> = HashMap::new();

    for node in nodes {
        if !node.id.trim().is_empty() {
            let count = seen_ids.entry((&node.screen, &node.id)).or_insert(0);
            *count += 1;
            if *count == 2 {
                issues.push(A11yIssue {
                    code: "A11Y_DUPLICATE_ID".to_string(),
                    severity: A11ySeverity::Warning,
                    screen: node.screen.clone(),
                    node_id: node.id.clone(),
                    message: format!("Duplicate UI identifier \"{}\" on screen \"{}\".", node.id, node.screen),
                    remediation: "Assign unique contentDescription / accessibilityIdentifier values so screen readers and test automation target elements unambiguously.".to_string(),
                });
            }
        }

        if node.clickable {
            let has_label = node.label.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);
            let has_text = node.text.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false);

            if !has_label && !has_text {
                issues.push(A11yIssue {
                    code: "A11Y_MISSING_LABEL".to_string(),
                    severity: A11ySeverity::Error,
                    screen: node.screen.clone(),
                    node_id: node.id.clone(),
                    message: format!("Clickable {} \"{}\" has no accessibility label or visible text.", node.role, node.id),
                    remediation: "Add Android `contentDescription` or iOS `accessibilityLabel` describing the button's action.".to_string(),
                });
            }

            if node.width == 0 || node.height == 0 || node.x < 0 || node.y < 0 {
                issues.push(A11yIssue {
                    code: "A11Y_OFFSCREEN_INTERACTIVE".to_string(),
                    severity: A11ySeverity::Error,
                    screen: node.screen.clone(),
                    node_id: node.id.clone(),
                    message: format!(
                        "Clickable {} \"{}\" has invalid bounds ({}, {}, {}x{}).",
                        node.role, node.id, node.x, node.y, node.width, node.height
                    ),
                    remediation: "Ensure interactive controls are laid out on-screen with non-zero dimensions or mark hidden views non-focusable.".to_string(),
                });
            } else if node.width < 44 || node.height < 44 {
                issues.push(A11yIssue {
                    code: "A11Y_SMALL_TOUCH_TARGET".to_string(),
                    severity: A11ySeverity::Warning,
                    screen: node.screen.clone(),
                    node_id: node.id.clone(),
                    message: format!(
                        "Clickable {} \"{}\" touch target is {}x{} (recommended minimum: 44x44).",
                        node.role, node.id, node.width, node.height
                    ),
                    remediation: "Expand hit slop / padding to at least 44x44 pt (iOS HIG) or 48x48 dp (Material 3).".to_string(),
                });
            }
        }
    }

    let error_count = issues
        .iter()
        .filter(|i| i.severity == A11ySeverity::Error)
        .count();
    let warning_count = issues.len() - error_count;

    A11yAuditReport {
        passed: error_count == 0,
        total_nodes: nodes.len(),
        error_count,
        warning_count,
        issues,
    }
}

// ============================================================================
// 3. Cross-Platform Recipe Studio (Portable Declarative Test Workflows)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum RecipeStep {
    OpenDeeplink { url: String },
    WaitMs { ms: u64 },
    ApplyChaosPreset { preset: ChaosPreset },
    CaptureLogs {
        #[serde(default = "default_limit")]
        limit: usize,
    },
    CaptureTraffic {
        #[serde(default = "default_limit")]
        limit: usize,
    },
    TakeScreenshot { out_path: String },
    ExportPocBundle { title: String, out_zip: String },
}

fn default_limit() -> usize {
    150
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub name: String,
    pub description: String,
    /// `"android"`, `"ios"`, or `"any"`
    #[serde(default = "default_platform")]
    pub target_platform: String,
    /// When true, validator flags any non-realistic Chaos preset as a warning/error.
    #[serde(default)]
    pub realistic_poc: bool,
    pub steps: Vec<RecipeStep>,
    #[serde(default)]
    pub assertions: Vec<OracleAssertion>,
}

fn default_platform() -> String {
    "any".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeValidation {
    pub valid: bool,
    pub step_count: usize,
    pub assertion_count: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn validate_recipe(recipe: &Recipe) -> RecipeValidation {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    if recipe.name.trim().is_empty() {
        errors.push("Recipe `name` cannot be empty.".to_string());
    }
    if !matches!(recipe.target_platform.as_str(), "android" | "ios" | "any") {
        errors.push(format!(
            "Unsupported target_platform \"{}\" (expected \"android\", \"ios\", or \"any\").",
            recipe.target_platform
        ));
    }
    if recipe.steps.is_empty() {
        errors.push("Recipe must contain at least one step.".to_string());
    }
    if recipe.assertions.is_empty() {
        warnings.push("Recipe has no deterministic assertions — add at least `no_crashes` so pass/fail is objective.".to_string());
    }

    for (idx, step) in recipe.steps.iter().enumerate() {
        match step {
            RecipeStep::OpenDeeplink { url } => {
                if !url.contains("://") {
                    errors.push(format!(
                        "Step {}: deep link \"{}\" is missing a URL scheme (e.g. myapp:// or https://).",
                        idx + 1,
                        url
                    ));
                }
            }
            RecipeStep::ApplyChaosPreset { preset } => {
                if recipe.realistic_poc && *preset != ChaosPreset::CleanRealistic {
                    errors.push(format!(
                        "Step {}: recipe is marked `realistic_poc: true` but applies chaos preset `{:?}` — security triage PoCs must not use mocks or chaos tampering.",
                        idx + 1,
                        preset
                    ));
                }
            }
            RecipeStep::WaitMs { ms } if *ms > 60_000 => {
                warnings.push(format!("Step {}: wait_ms={}ms (>60s) may slow down CI runs.", idx + 1, ms));
            }
            _ => {}
        }
    }

    RecipeValidation {
        valid: errors.is_empty(),
        step_count: recipe.steps.len(),
        assertion_count: recipe.assertions.len(),
        errors,
        warnings,
    }
}

pub fn parse_and_validate_recipe(json_str: &str) -> Result<(Recipe, RecipeValidation), OracleError> {
    let recipe: Recipe = serde_json::from_str(json_str)?;
    let validation = validate_recipe(&recipe);
    Ok((recipe, validation))
}

pub fn builtin_recipe_templates() -> Vec<Recipe> {
    vec![
        Recipe {
            name: "auth-poc-realistic".to_string(),
            description: "Clean realistic PoC workflow: verifies auth deep link flow without mocks or proxy tampering and exports a redacted .zip bundle.".to_string(),
            target_platform: "any".to_string(),
            realistic_poc: true,
            steps: vec![
                RecipeStep::ApplyChaosPreset {
                    preset: ChaosPreset::CleanRealistic,
                },
                RecipeStep::OpenDeeplink {
                    url: "tg://resolve?domain=telegram".to_string(),
                },
                RecipeStep::WaitMs { ms: 1500 },
                RecipeStep::CaptureLogs { limit: 200 },
                RecipeStep::CaptureTraffic { limit: 100 },
                RecipeStep::ExportPocBundle {
                    title: "Auth Flow Client Behavior PoC".to_string(),
                    out_zip: "./mobitether-auth-poc.zip".to_string(),
                },
            ],
            assertions: vec![
                OracleAssertion::RealisticPocIntegrity,
                OracleAssertion::NoCrashes,
                OracleAssertion::NoHttp5xx,
            ],
        },
        Recipe {
            name: "offline-resilience-chaos".to_string(),
            description: "Injects Slow 3G and Offline Drop chaos presets to verify graceful retry UI and zero fatal crashes under bad network.".to_string(),
            target_platform: "any".to_string(),
            realistic_poc: false,
            steps: vec![
                RecipeStep::ApplyChaosPreset {
                    preset: ChaosPreset::Slow3g,
                },
                RecipeStep::WaitMs { ms: 2000 },
                RecipeStep::ApplyChaosPreset {
                    preset: ChaosPreset::OfflineDrop,
                },
                RecipeStep::WaitMs { ms: 2000 },
                RecipeStep::ApplyChaosPreset {
                    preset: ChaosPreset::CleanRealistic,
                },
                RecipeStep::CaptureLogs { limit: 200 },
                RecipeStep::CaptureTraffic { limit: 100 },
            ],
            assertions: vec![
                OracleAssertion::NoCrashes,
                OracleAssertion::LogNotContains {
                    pattern: "ANR in".to_string(),
                },
            ],
        },
        Recipe {
            name: "cold-start-smoke".to_string(),
            description: "Fast CI smoke test: opens entry deep link, captures logs/traffic, and enforces latency budget (< 1500ms) with zero 5xx or crashes.".to_string(),
            target_platform: "any".to_string(),
            realistic_poc: true,
            steps: vec![
                RecipeStep::OpenDeeplink {
                    url: "myapp://home".to_string(),
                },
                RecipeStep::WaitMs { ms: 1000 },
                RecipeStep::CaptureLogs { limit: 120 },
                RecipeStep::CaptureTraffic { limit: 80 },
            ],
            assertions: vec![
                OracleAssertion::NoCrashes,
                OracleAssertion::NoHttp5xx,
                OracleAssertion::MaxLatencyMs {
                    max_ms: 1500,
                    url_contains: None,
                },
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use mobitether_domain::LogLevel;

    #[test]
    fn missing_evidence_is_inconclusive_not_pass() {
        let input = OracleSessionInput {
            realistic_poc: true,
            network_mock_active: false,
            proxy_tampering_active: false,
            logs: vec![],
            traffic: vec![],
        };
        let report = evaluate_oracle(&input, &default_oracle_assertions());
        assert_eq!(report.status, OracleVerdict::Inconclusive);
        assert_eq!(report.inconclusive_count, 4);
        assert_eq!(report.failed_count, 0);
        assert!(!report.passed);
        assert_eq!(evaluate_oracle(&input, &[]).status, OracleVerdict::Inconclusive);
    }

    #[test]
    fn observed_chaos_overrides_clean_flags_and_non_http_is_not_latency_evidence() {
        let mut input = OracleSessionInput {
            realistic_poc: true,
            network_mock_active: false,
            proxy_tampering_active: false,
            logs: vec![],
            traffic: vec![TrafficEvent {
                timestamp: None,
                kind: "chaos_dropped".into(),
                method: "GET".into(),
                url: "https://example.test/api".into(),
                status: 0,
                duration_ms: 0,
                mocked: false,
                chaos_applied: Some("offline".into()),
                tls_pinned: false,
                note: None,
            }],
        };
        let report = evaluate_oracle(&input, &default_oracle_assertions());
        assert_eq!(report.status, OracleVerdict::Fail);
        assert_eq!(report.failed_count, 1);
        assert_eq!(report.inconclusive_count, 3);
        let seen_dropped = evaluate_oracle(
            &input,
            &[OracleAssertion::TrafficUrlSeen {
                url_contains: "/api".into(),
                expected_status: None,
            }],
        );
        assert_eq!(seen_dropped.status, OracleVerdict::Pass);
        let seen_with_status = evaluate_oracle(
            &input,
            &[OracleAssertion::TrafficUrlSeen {
                url_contains: "/api".into(),
                expected_status: Some(200),
            }],
        );
        assert_eq!(seen_with_status.status, OracleVerdict::Fail);
        input.traffic[0].status = 200;
        input.traffic[0].kind = "http".into();
        input.traffic[0].chaos_applied = None;
        let report = evaluate_oracle(&input, &[OracleAssertion::MaxLatencyMs {
            max_ms: 100,
            url_contains: Some("/missing".into()),
        }]);
        assert_eq!(report.status, OracleVerdict::Inconclusive);
    }

    #[test]
    fn oracle_catches_crash_and_5xx_and_latency() {
        let input = OracleSessionInput {
            realistic_poc: true,
            network_mock_active: false,
            proxy_tampering_active: false,
            logs: vec![LogEntry {
                timestamp: Some("12-02 14:31:06.003".into()),
                level: LogLevel::Fatal,
                tag: "AndroidRuntime".into(),
                message: "FATAL EXCEPTION: main".into(),
                is_crash: true,
            }],
            traffic: vec![TrafficEvent {
                timestamp: None,
                kind: "request".into(),
                method: "POST".into(),
                url: "https://api.example.app/v1/auth".into(),
                status: 503,
                duration_ms: 2450,
                mocked: false,
                chaos_applied: None,
                tls_pinned: false,
                note: None,
            }],
        };

        let report = evaluate_oracle(&input, &default_oracle_assertions());
        assert!(!report.passed);
        assert_eq!(report.passed_count, 1); // RealisticPocIntegrity passed
        assert_eq!(report.failed_count, 3); // NoCrashes, NoHttp5xx, MaxLatencyMs failed
    }

    #[test]
    fn a11y_audit_flags_missing_label_small_target_and_duplicate_id() {
        let nodes = vec![
            UiNode {
                id: "btn_close".into(),
                role: "Button".into(),
                label: None,
                text: None,
                clickable: true,
                x: 12,
                y: 44,
                width: 28,
                height: 28,
                screen: "LoginScreen".into(),
            },
            UiNode {
                id: "btn_close".into(),
                role: "Button".into(),
                label: Some("Close".into()),
                text: None,
                clickable: true,
                x: 320,
                y: 44,
                width: 48,
                height: 48,
                screen: "LoginScreen".into(),
            },
        ];

        let report = audit_accessibility(&nodes);
        assert!(!report.passed);
        assert_eq!(report.error_count, 1); // A11Y_MISSING_LABEL
        assert_eq!(report.warning_count, 2); // A11Y_SMALL_TOUCH_TARGET + A11Y_DUPLICATE_ID
    }

    #[test]
    fn recipe_validator_blocks_chaos_inside_realistic_poc_recipe() {
        let bad = Recipe {
            name: "bad-poc".into(),
            description: "Invalid mix".into(),
            target_platform: "android".into(),
            realistic_poc: true,
            steps: vec![RecipeStep::ApplyChaosPreset {
                preset: ChaosPreset::FlakyBackend500,
            }],
            assertions: vec![OracleAssertion::RealisticPocIntegrity],
        };
        let validation = validate_recipe(&bad);
        assert!(!validation.valid);
        assert_eq!(validation.errors.len(), 1);
    }

    #[test]
    fn builtin_templates_all_validate_cleanly() {
        for template in builtin_recipe_templates() {
            let v = validate_recipe(&template);
            assert!(v.valid, "template {} failed: {:?}", template.name, v.errors);
        }
    }
}
