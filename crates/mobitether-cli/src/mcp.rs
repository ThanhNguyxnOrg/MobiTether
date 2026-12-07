use std::path::PathBuf;

use mobitether_adapter_android::AndroidAdapter;
use mobitether_adapter_ios::IosAdapter;
use mobitether_agent::RemoteAgentClient;
use mobitether_core::{evaluate_capability_matrix, run_environment_doctor};
use mobitether_domain::{DeviceKind, HostOs, Platform};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[derive(Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: Option<String>,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Serialize)]
struct JsonRpcResponse {
    jsonrpc: &'static str,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Serialize)]
struct JsonRpcError {
    code: i32,
    message: String,
}

/// Runs a standards-compliant Model Context Protocol (MCP) JSON-RPC 2.0 server over stdio.
/// Compatible with Claude Code, Cursor, Codex, Windsurf, and Antigravity.
/// When `privacy_mode` is true (default), all tool outputs are auto-redacted for tokens/JWTs/secrets
/// before leaving the local machine to an external LLM provider.
pub async fn run_mcp_stdio_server(privacy_mode: bool) -> Result<(), Box<dyn std::error::Error>> {
    let stdin = BufReader::new(tokio::io::stdin());
    let mut stdout = tokio::io::stdout();
    let mut lines = stdin.lines();

    while let Some(line) = lines.next_line().await? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: JsonRpcRequest = match serde_json::from_str(trimmed) {
            Ok(r) => r,
            Err(e) => {
                let err = JsonRpcResponse {
                    jsonrpc: "2.0",
                    id: Value::Null,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32700,
                        message: format!("parse error: {e}"),
                    }),
                };
                write_json_line(&mut stdout, &err).await?;
                continue;
            }
        };

        // Notifications (no id) do not require a response.
        let Some(id) = req.id else {
            continue;
        };

        let response = match req.method.as_str() {
            "initialize" => JsonRpcResponse {
                jsonrpc: "2.0",
                id,
                result: Some(json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "mobitether",
                        "version": env!("CARGO_PKG_VERSION"),
                        "privacyMode": privacy_mode
                    }
                })),
                error: None,
            },
            "tools/list" => JsonRpcResponse {
                jsonrpc: "2.0",
                id,
                result: Some(json!({ "tools": tool_definitions() })),
                error: None,
            },
            "tools/call" => {
                let name = req.params["name"].as_str().unwrap_or_default();
                let args = &req.params["arguments"];
                match dispatch_tool(name, args).await {
                    Ok(payload) => {
                        let raw_text = serde_json::to_string_pretty(&payload).unwrap_or_default();
                        let text = if privacy_mode {
                            mobitether_repro::redact_sensitive_text(&raw_text)
                        } else {
                            raw_text
                        };
                        JsonRpcResponse {
                            jsonrpc: "2.0",
                            id,
                            result: Some(json!({
                                "content": [{
                                    "type": "text",
                                    "text": text
                                }]
                            })),
                            error: None,
                        }
                    }
                    Err(msg) => JsonRpcResponse {
                        jsonrpc: "2.0",
                        id,
                        result: Some(json!({
                            "isError": true,
                            "content": [{ "type": "text", "text": if privacy_mode {
                                mobitether_repro::redact_sensitive_text(&msg)
                            } else {
                                msg
                            } }]
                        })),
                        error: None,
                    },
                }
            }
            other => JsonRpcResponse {
                jsonrpc: "2.0",
                id,
                result: None,
                error: Some(JsonRpcError {
                    code: -32601,
                    message: format!("method not found: {other}"),
                }),
            },
        };

        write_json_line(&mut stdout, &response).await?;
    }

    Ok(())
}

async fn write_json_line<T: Serialize>(
    stdout: &mut tokio::io::Stdout,
    val: &T,
) -> Result<(), std::io::Error> {
    let mut s = serde_json::to_string(val).unwrap_or_else(|_| "{}".to_string());
    s.push('\n');
    stdout.write_all(s.as_bytes()).await?;
    stdout.flush().await
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "doctor",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Run MobiTether Environment Doctor to verify Android, iOS local/USB, Network Lab, and BYOI Remote Tether readiness.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "list_devices",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": true },
            "description": "List all connected Android devices/emulators, local/USB iOS devices, and optional BYOI Remote Mac iOS simulators.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "remote_url": { "type": "string", "description": "Optional BYOI Remote Mac Agent base URL (e.g. http://100.64.0.5:9470)" },
                    "remote_token": { "type": "string", "description": "Optional pairing token for the BYOI Remote Mac Agent" }
                }
            }
        },
        {
            "name": "evaluate_capabilities",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Return the Honest Capability Matrix for a target platform and device kind.",
            "inputSchema": {
                "type": "object",
                "required": ["platform", "device_kind"],
                "properties": {
                    "platform": { "type": "string", "enum": ["android", "ios"] },
                    "device_kind": { "type": "string", "enum": ["emulator", "simulator", "physical"] },
                    "remote_mac": { "type": "boolean" }
                }
            }
        },
        {
            "name": "open_deeplink",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": true },
            "description": "Open a URL scheme or deep link on an Android device or iOS Simulator.",
            "inputSchema": {
                "type": "object",
                "required": ["platform", "device_id", "url"],
                "properties": {
                    "platform": { "type": "string", "enum": ["android", "ios"] },
                    "device_id": { "type": "string" },
                    "url": { "type": "string" }
                }
            }
        },
        {
            "name": "read_android_logs",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": true },
            "description": "Read recent Android Logcat lines with automatic crash/ANR tagging.",
            "inputSchema": {
                "type": "object",
                "required": ["device_id"],
                "properties": {
                    "device_id": { "type": "string" },
                    "limit": { "type": "integer", "default": 100 }
                }
            }
        },
        {
            "name": "take_screenshot",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": true },
            "description": "Capture a PNG screenshot from an Android device, iOS Simulator, or USB iPhone.",
            "inputSchema": {
                "type": "object",
                "required": ["platform", "device_id", "out_path"],
                "properties": {
                    "platform": { "type": "string", "enum": ["android", "ios"] },
                    "device_id": { "type": "string" },
                    "out_path": { "type": "string" },
                    "is_simulator": { "type": "boolean", "default": false }
                }
            }
        },
        {
            "name": "export_poc_bundle",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Export a portable .zip Reproduction / PoC Bundle with optional redaction of generated text evidence. Attachments are copied verbatim; inspect them for sensitive data. Existing output files may be overwritten.",
            "inputSchema": {
                "type": "object",
                "required": ["title", "device_name", "platform", "device_kind", "out_zip"],
                "properties": {
                    "title": { "type": "string" },
                    "summary": { "type": "string" },
                    "expected": { "type": "string" },
                    "actual_impact": { "type": "string" },
                    "device_name": { "type": "string" },
                    "platform": { "type": "string", "enum": ["android", "ios"] },
                    "device_kind": { "type": "string", "enum": ["emulator", "simulator", "physical"] },
                    "os_version": { "type": "string" },
                    "app_identifier": { "type": "string" },
                    "app_version": { "type": "string" },
                    "steps": { "type": "array", "items": { "type": "string" } },
                    "artifact_paths": { "type": "array", "items": { "type": "string" } },
                    "realistic_poc": { "type": "boolean", "default": true },
                    "redact_secrets": { "type": "boolean", "default": true },
                    "out_zip": { "type": "string" }
                }
            }
        },
        {
            "name": "apply_chaos_preset",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Write a 1-click Network & Chaos Lab preset (clean_realistic, slow_3g, flaky_backend_500, offline_drop) for the mitmproxy sidecar.",
            "inputSchema": {
                "type": "object",
                "required": ["preset"],
                "properties": {
                    "preset": { "type": "string", "enum": ["clean_realistic", "slow_3g", "flaky_backend_500", "offline_drop"] },
                    "rules_path": { "type": "string", "default": ".mobitether/network/rules.json" }
                }
            }
        },
        {
            "name": "read_network_events",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Read captured HTTP/HTTPS traffic and Honest TLS Pinning events emitted by the mitmproxy sidecar.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "events_path": { "type": "string", "default": ".mobitether/network/events.jsonl" },
                    "limit": { "type": "integer", "default": 100 }
                }
            }
        },
        {
            "name": "run_oracle_checks",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Run deterministic QA Oracle assertions (no crashes, no HTTP 5xx, latency budget, Realistic PoC integrity) over session logs and traffic.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "realistic_poc": { "type": "boolean", "default": true },
                    "network_mock_active": { "type": "boolean", "default": false },
                    "proxy_tampering_active": { "type": "boolean", "default": false },
                    "events_path": { "type": "string", "default": ".mobitether/network/events.jsonl" },
                    "logs": { "type": "array", "items": { "type": "object" }, "description": "Captured log entries; omitted/empty logs yield inconclusive crash checks." },
                    "max_latency_ms": { "type": "integer", "default": 2000 }
                }
            }
        },
        {
            "name": "audit_accessibility",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Run deterministic WCAG/Apple HIG/Material 3 accessibility checks (missing labels, small touch targets <44dp, duplicate IDs, offscreen controls) on a UI node array.",
            "inputSchema": {
                "type": "object",
                "required": ["nodes"],
                "properties": {
                    "nodes": { "type": "array", "items": { "type": "object" } }
                }
            }
        },
        {
            "name": "validate_recipe",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Parse and validate a portable cross-platform MobiTether test recipe JSON (checks step validity, URL schemes, and Realistic PoC vs Chaos conflicts).",
            "inputSchema": {
                "type": "object",
                "required": ["recipe_json"],
                "properties": {
                    "recipe_json": { "type": "string" }
                }
            }
        }
    ])
}

async fn dispatch_tool(name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "doctor" => serde_json::to_value(run_environment_doctor()).map_err(|e| e.to_string()),
        "list_devices" => {
            let mut devices = AndroidAdapter::list_devices().await.unwrap_or_default();
            devices.extend(IosAdapter::list_devices().await);
            if let (Some(url), Some(tok)) = (args["remote_url"].as_str(), args["remote_token"].as_str()) {
                let client = RemoteAgentClient::new(url, tok);
                if let Ok(remote_devs) = client.list_devices().await {
                    devices.extend(remote_devs);
                }
            }
            serde_json::to_value(devices).map_err(|e| e.to_string())
        }
        "evaluate_capabilities" => {
            let platform = match args["platform"].as_str() {
                Some("android") => Platform::Android,
                Some("ios") => Platform::Ios,
                _ => return Err("platform must be 'android' or 'ios'".to_string()),
            };
            let kind = match args["device_kind"].as_str() {
                Some("emulator") => DeviceKind::Emulator,
                Some("simulator") => DeviceKind::Simulator,
                Some("physical") => DeviceKind::Physical,
                _ => return Err("device_kind must be 'emulator', 'simulator', or 'physical'".to_string()),
            };
            let remote_mac = args["remote_mac"].as_bool().unwrap_or(false);
            let doctor = run_environment_doctor();
            let matrix = evaluate_capability_matrix(
                HostOs::current(),
                platform,
                kind,
                remote_mac,
                Some(&doctor),
            );
            serde_json::to_value(matrix).map_err(|e| e.to_string())
        }
        "open_deeplink" => {
            let platform = args["platform"].as_str().unwrap_or_default();
            let device_id = args["device_id"].as_str().ok_or("missing device_id")?;
            let url = args["url"].as_str().ok_or("missing url")?;
            let out = match platform {
                "android" => AndroidAdapter::open_deeplink(device_id, url)
                    .await
                    .map_err(|e| e.to_string())?,
                "ios" => IosAdapter::open_deeplink(device_id, url)
                    .await
                    .map_err(|e| e.to_string())?,
                _ => return Err("platform must be 'android' or 'ios'".to_string()),
            };
            Ok(json!({ "ok": true, "output": out }))
        }
        "read_android_logs" => {
            let device_id = args["device_id"].as_str().ok_or("missing device_id")?;
            let limit = args["limit"].as_u64().unwrap_or(100) as usize;
            let logs = AndroidAdapter::read_recent_logs(device_id, limit)
                .await
                .map_err(|e| e.to_string())?;
            serde_json::to_value(logs).map_err(|e| e.to_string())
        }
        "take_screenshot" => {
            let platform = args["platform"].as_str().unwrap_or_default();
            let device_id = args["device_id"].as_str().ok_or("missing device_id")?;
            let out_path = PathBuf::from(args["out_path"].as_str().ok_or("missing out_path")?);
            let is_sim = args["is_simulator"].as_bool().unwrap_or(false);
            let cap = match platform {
                "android" => AndroidAdapter::screenshot(device_id, &out_path)
                    .await
                    .map_err(|e| e.to_string())?,
                "ios" => IosAdapter::screenshot(device_id, &out_path, is_sim)
                    .await
                    .map_err(|e| e.to_string())?,
                _ => return Err("platform must be 'android' or 'ios'".to_string()),
            };
            serde_json::to_value(cap).map_err(|e| e.to_string())
        }
        "export_poc_bundle" => {
            let platform = match args["platform"].as_str() {
                Some("android") => Platform::Android,
                Some("ios") => Platform::Ios,
                _ => return Err("platform must be 'android' or 'ios'".to_string()),
            };
            let device_kind = match args["device_kind"].as_str() {
                Some("emulator") => DeviceKind::Emulator,
                Some("simulator") => DeviceKind::Simulator,
                Some("physical") => DeviceKind::Physical,
                _ => return Err("device_kind must be 'emulator', 'simulator', or 'physical'".to_string()),
            };
            let realistic = args["realistic_poc"].as_bool().unwrap_or(true);
            let steps = args["steps"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let artifact_paths = args["artifact_paths"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(PathBuf::from))
                        .collect()
                })
                .unwrap_or_default();
            let out_zip = PathBuf::from(args["out_zip"].as_str().ok_or("missing out_zip")?);
            let req = mobitether_repro::BundleBuildRequest {
                title: args["title"].as_str().ok_or("missing title")?.to_string(),
                summary: args["summary"].as_str().map(String::from),
                expected: args["expected"].as_str().map(String::from),
                actual_impact: args["actual_impact"].as_str().map(String::from),
                mode: if realistic {
                    mobitether_domain::SessionMode::RealisticPoc
                } else {
                    mobitether_domain::SessionMode::Standard
                },
                network_mock_active: !realistic,
                proxy_tampering_active: false,
                device_name: args["device_name"]
                    .as_str()
                    .ok_or("missing device_name")?
                    .to_string(),
                platform,
                device_kind,
                os_version: args["os_version"].as_str().map(String::from),
                app_identifier: args["app_identifier"].as_str().map(String::from),
                app_version: args["app_version"].as_str().map(String::from),
                steps,
                logs: Vec::new(),
                artifact_paths,
                redact_secrets: args["redact_secrets"].as_bool().unwrap_or(true),
            };
            let exported = mobitether_repro::export_repro_bundle(&req, &out_zip)
                .map_err(|e| e.to_string())?;
            serde_json::to_value(exported).map_err(|e| e.to_string())
        }
        "apply_chaos_preset" => {
            let preset = match args["preset"].as_str() {
                Some("clean_realistic") => mobitether_network::ChaosPreset::CleanRealistic,
                Some("slow_3g") => mobitether_network::ChaosPreset::Slow3g,
                Some("flaky_backend_500") => mobitether_network::ChaosPreset::FlakyBackend500,
                Some("offline_drop") => mobitether_network::ChaosPreset::OfflineDrop,
                _ => return Err("preset must be clean_realistic, slow_3g, flaky_backend_500, or offline_drop".to_string()),
            };
            let rules_path = PathBuf::from(
                args["rules_path"]
                    .as_str()
                    .unwrap_or(".mobitether/network/rules.json"),
            );
            let rules = preset.to_rules();
            mobitether_network::write_rules(&rules_path, &rules).map_err(|e| e.to_string())?;
            Ok(json!({ "ok": true, "rules_count": rules.len(), "rules_path": rules_path }))
        }
        "read_network_events" => {
            let events_path = PathBuf::from(
                args["events_path"]
                    .as_str()
                    .unwrap_or(".mobitether/network/events.jsonl"),
            );
            let limit = args["limit"].as_u64().unwrap_or(100) as usize;
            let events = mobitether_network::read_traffic_events(&events_path, limit)
                .map_err(|e| e.to_string())?;
            serde_json::to_value(events).map_err(|e| e.to_string())
        }
        "run_oracle_checks" => {
            let events_path = PathBuf::from(
                args["events_path"]
                    .as_str()
                    .unwrap_or(".mobitether/network/events.jsonl"),
            );
            let traffic = mobitether_network::read_traffic_events_strict(&events_path, 500)
                .map_err(|e| e.to_string())?;
            let logs = match args.get("logs") {
                Some(value) if !value.is_null() => {
                    serde_json::from_value(value.clone()).map_err(|e| e.to_string())?
                }
                _ => Vec::new(),
            };
            let realistic_poc = args["realistic_poc"].as_bool().unwrap_or(true);
            let network_mock_active = args["network_mock_active"].as_bool().unwrap_or(!realistic_poc);
            let proxy_tampering_active = args["proxy_tampering_active"].as_bool().unwrap_or(false);
            let max_latency_ms = args["max_latency_ms"].as_u64().unwrap_or(2000);
            let input = mobitether_oracle::OracleSessionInput {
                realistic_poc,
                network_mock_active,
                proxy_tampering_active,
                logs,
                traffic,
            };
            let assertions = vec![
                mobitether_oracle::OracleAssertion::NoCrashes,
                mobitether_oracle::OracleAssertion::NoHttp5xx,
                mobitether_oracle::OracleAssertion::MaxLatencyMs {
                    max_ms: max_latency_ms,
                    url_contains: None,
                },
                mobitether_oracle::OracleAssertion::RealisticPocIntegrity,
            ];
            let report = mobitether_oracle::evaluate_oracle(&input, &assertions);
            serde_json::to_value(report).map_err(|e| e.to_string())
        }
        "audit_accessibility" => {
            let nodes: Vec<mobitether_oracle::UiNode> =
                serde_json::from_value(args["nodes"].clone()).map_err(|e| e.to_string())?;
            let report = mobitether_oracle::audit_accessibility(&nodes);
            serde_json::to_value(report).map_err(|e| e.to_string())
        }
        "validate_recipe" => {
            let raw = args["recipe_json"].as_str().ok_or("missing recipe_json")?;
            let (recipe, validation) =
                mobitether_oracle::parse_and_validate_recipe(raw).map_err(|e| e.to_string())?;
            Ok(json!({ "recipe": recipe, "validation": validation }))
        }
        other => Err(format!("unknown tool: {other}")),
    }
}
