use std::path::PathBuf;

use mobitether_adapter_android::AndroidAdapter;
use mobitether_adapter_ios::IosAdapter;
use mobitether_agent::RemoteAgentClient;
use mobitether_core::{evaluate_capability_matrix, run_environment_doctor};
use mobitether_domain::{
    CapabilityMatrix, Device, DeviceKind, DoctorReport, HostOs, LogEntry, Platform,
};

#[tauri::command]
fn run_doctor() -> DoctorReport {
    run_environment_doctor()
}

#[tauri::command]
fn evaluate_capabilities(
    platform: Platform,
    device_kind: DeviceKind,
    remote_mac_connected: bool,
) -> CapabilityMatrix {
    let doctor = run_environment_doctor();
    evaluate_capability_matrix(
        HostOs::current(),
        platform,
        device_kind,
        remote_mac_connected,
        Some(&doctor),
    )
}

#[tauri::command]
async fn list_devices(
    remote_url: Option<String>,
    remote_token: Option<String>,
) -> Result<Vec<Device>, String> {
    let mut devices = AndroidAdapter::list_devices().await.unwrap_or_default();
    devices.extend(IosAdapter::list_devices().await);
    if let (Some(url), Some(token)) = (remote_url, remote_token) {
        if !url.trim().is_empty() && !token.trim().is_empty() {
            let client = RemoteAgentClient::new(url, token);
            if let Ok(remote_devs) = client.list_devices().await {
                devices.extend(remote_devs);
            }
        }
    }
    Ok(devices)
}

#[tauri::command]
async fn open_deeplink(
    platform: Platform,
    device_id: String,
    url: String,
) -> Result<String, String> {
    match platform {
        Platform::Android => AndroidAdapter::open_deeplink(&device_id, &url)
            .await
            .map_err(|e| e.to_string()),
        Platform::Ios => IosAdapter::open_deeplink(&device_id, &url)
            .await
            .map_err(|e| e.to_string()),
    }
}

#[tauri::command]
fn spawn_android_mirror(
    device_id: String,
    show_touches: bool,
    record_path: Option<String>,
) -> Result<u32, String> {
    let path = record_path.filter(|p| !p.trim().is_empty()).map(PathBuf::from);
    AndroidAdapter::spawn_scrcpy(&device_id, show_touches, path.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn read_android_logs(device_id: String, limit: usize) -> Result<Vec<LogEntry>, String> {
    AndroidAdapter::read_recent_logs(&device_id, limit)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn probe_remote_agent(remote_url: String, remote_token: String) -> Result<DoctorReport, String> {
    let client = RemoteAgentClient::new(remote_url, remote_token);
    client.doctor().await.map_err(|e| e.to_string())
}

#[tauri::command]
fn export_poc_bundle(
    request: mobitether_repro::BundleBuildRequest,
    out_zip: String,
) -> Result<mobitether_repro::ExportedBundle, String> {
    mobitether_repro::export_repro_bundle(&request, &PathBuf::from(out_zip))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn apply_chaos_preset(preset: mobitether_network::ChaosPreset) -> Result<usize, String> {
    let rules = preset.to_rules();
    let count = rules.len();
    mobitether_network::write_rules(&PathBuf::from(".mobitether/network/rules.json"), &rules)
        .map_err(|e| e.to_string())?;
    Ok(count)
}

#[tauri::command]
fn read_network_events(limit: usize) -> Result<Vec<mobitether_network::TrafficEvent>, String> {
    mobitether_network::read_traffic_events(
        &PathBuf::from(".mobitether/network/events.jsonl"),
        limit,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn evaluate_oracle(
    input: mobitether_oracle::OracleSessionInput,
    assertions: Vec<mobitether_oracle::OracleAssertion>,
) -> mobitether_oracle::OracleReport {
    mobitether_oracle::evaluate_oracle(&input, &assertions)
}

#[tauri::command]
fn audit_accessibility(nodes: Vec<mobitether_oracle::UiNode>) -> mobitether_oracle::A11yAuditReport {
    mobitether_oracle::audit_accessibility(&nodes)
}

#[tauri::command]
fn list_recipe_templates() -> Vec<mobitether_oracle::Recipe> {
    mobitether_oracle::builtin_recipe_templates()
}

#[tauri::command]
fn validate_recipe(recipe_json: String) -> Result<mobitether_oracle::RecipeValidation, String> {
    mobitether_oracle::parse_and_validate_recipe(&recipe_json)
        .map(|(_, v)| v)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn start_network_proxy(port: u16) -> Result<u32, String> {
    mobitether_network::spawn_mitmdump(
        port,
        &PathBuf::from("sidecars/mitmproxy-addon/addon.py"),
        &PathBuf::from(".mobitether/network/rules.json"),
        &PathBuf::from(".mobitether/network/events.jsonl"),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn export_har_file(out_path: String, redact: bool) -> Result<usize, String> {
    let events = mobitether_network::read_traffic_events(
        &PathBuf::from(".mobitether/network/events.jsonl"),
        5000,
    )
    .map_err(|e| e.to_string())?;
    mobitether_network::export_har(&events, &PathBuf::from(out_path), redact)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_recipe(
    recipe_json: String,
    platform: Platform,
    device_id: Option<String>,
) -> Result<serde_json::Value, String> {
    let (recipe, validation) =
        mobitether_oracle::parse_and_validate_recipe(&recipe_json).map_err(|e| e.to_string())?;
    if !validation.valid {
        return Err(format!("Recipe invalid: {}", validation.errors.join("; ")));
    }

    let mut step_results = Vec::new();
    let mut captured_logs: Vec<LogEntry> = Vec::new();
    let mut captured_traffic: Vec<mobitether_network::TrafficEvent> = Vec::new();
    let mut mock_active = false;

    for (idx, step) in recipe.steps.iter().enumerate() {
        let (ok, label, detail) = match step {
            mobitether_oracle::RecipeStep::ApplyChaosPreset { preset } => {
                mock_active = *preset != mobitether_network::ChaosPreset::CleanRealistic;
                let rules = preset.to_rules();
                let res = mobitether_network::write_rules(
                    &PathBuf::from(".mobitether/network/rules.json"),
                    &rules,
                );
                match res {
                    Ok(()) => (true, format!("Step {}: apply_chaos_preset", idx + 1), format!("{:?} ({} rule(s))", preset, rules.len())),
                    Err(e) => (false, format!("Step {}: apply_chaos_preset", idx + 1), e.to_string()),
                }
            }
            mobitether_oracle::RecipeStep::OpenDeeplink { url } => {
                if let Some(ref id) = device_id {
                    let res = match platform {
                        Platform::Android => AndroidAdapter::open_deeplink(id, url).await.map_err(|e| e.to_string()),
                        Platform::Ios => IosAdapter::open_deeplink(id, url).await.map_err(|e| e.to_string()),
                    };
                    match res {
                        Ok(out) => (true, format!("Step {}: open_deeplink", idx + 1), format!("{url} ({out})")),
                        Err(e) => (false, format!("Step {}: open_deeplink", idx + 1), e),
                    }
                } else {
                    (false, format!("Step {}: open_deeplink", idx + 1), "No target device selected".to_string())
                }
            }
            mobitether_oracle::RecipeStep::WaitMs { ms } => {
                tokio::time::sleep(std::time::Duration::from_millis((*ms).min(10_000))).await;
                (true, format!("Step {}: wait_ms", idx + 1), format!("Waited {ms} ms"))
            }
            mobitether_oracle::RecipeStep::CaptureLogs { limit } => {
                if let (Platform::Android, Some(ref id)) = (platform, &device_id) {
                    match AndroidAdapter::read_recent_logs(id, *limit).await {
                        Ok(entries) => {
                            let count = entries.len();
                            captured_logs = entries;
                            (true, format!("Step {}: capture_logs", idx + 1), format!("Captured {count} log lines"))
                        }
                        Err(e) => (false, format!("Step {}: capture_logs", idx + 1), e.to_string()),
                    }
                } else {
                    (true, format!("Step {}: capture_logs", idx + 1), "Skipped (Android logcat target required)".to_string())
                }
            }
            mobitether_oracle::RecipeStep::CaptureTraffic { limit } => {
                match mobitether_network::read_traffic_events_strict(
                    &PathBuf::from(".mobitether/network/events.jsonl"),
                    *limit,
                ) {
                    Ok(events) => {
                        let count = events.len();
                        captured_traffic = events;
                        (true, format!("Step {}: capture_traffic", idx + 1), format!("Loaded {count} network event(s)"))
                    }
                    Err(e) => (false, format!("Step {}: capture_traffic", idx + 1), e.to_string()),
                }
            }
            mobitether_oracle::RecipeStep::TakeScreenshot { out_path } => {
                if let Some(ref id) = device_id {
                    let res = match platform {
                        Platform::Android => AndroidAdapter::screenshot(id, &PathBuf::from(out_path)).await.map_err(|e| e.to_string()),
                        Platform::Ios => IosAdapter::screenshot(id, &PathBuf::from(out_path), false).await.map_err(|e| e.to_string()),
                    };
                    match res {
                        Ok(_) => (true, format!("Step {}: take_screenshot", idx + 1), format!("Saved -> {out_path}")),
                        Err(e) => (false, format!("Step {}: take_screenshot", idx + 1), e),
                    }
                } else {
                    (false, format!("Step {}: take_screenshot", idx + 1), "No target device selected".to_string())
                }
            }
            mobitether_oracle::RecipeStep::ExportPocBundle { title, out_zip } => {
                let req = mobitether_repro::BundleBuildRequest {
                    title: title.clone(),
                    summary: Some(format!("Executed recipe: {}", recipe.name)),
                    expected: None,
                    actual_impact: None,
                    mode: if recipe.realistic_poc {
                        mobitether_domain::SessionMode::RealisticPoc
                    } else {
                        mobitether_domain::SessionMode::Standard
                    },
                    network_mock_active: mock_active,
                    proxy_tampering_active: false,
                    device_name: device_id.clone().unwrap_or_else(|| "Target Device".to_string()),
                    platform,
                    device_kind: DeviceKind::Emulator,
                    os_version: None,
                    app_identifier: None,
                    app_version: None,
                    steps: vec![format!("Executed recipe `{}`", recipe.name)],
                    logs: captured_logs.clone(),
                    artifact_paths: Vec::new(),
                    redact_secrets: true,
                };
                match mobitether_repro::export_repro_bundle(&req, &PathBuf::from(out_zip)) {
                    Ok(exp) => (true, format!("Step {}: export_poc_bundle", idx + 1), format!("{} ({} bytes)", exp.bundle_path, exp.bytes)),
                    Err(e) => (false, format!("Step {}: export_poc_bundle", idx + 1), e.to_string()),
                }
            }
        };
        step_results.push(serde_json::json!({ "ok": ok, "label": label, "detail": detail }));
    }

    let oracle_input = mobitether_oracle::OracleSessionInput {
        realistic_poc: recipe.realistic_poc,
        network_mock_active: mock_active,
        proxy_tampering_active: false,
        logs: captured_logs,
        traffic: captured_traffic,
    };
    let oracle = mobitether_oracle::evaluate_oracle(&oracle_input, &recipe.assertions);
    let all_steps_ok = step_results.iter().all(|s| s["ok"].as_bool().unwrap_or(false));

    Ok(serde_json::json!({
        "recipe_name": recipe.name,
        "passed": all_steps_ok && oracle.passed,
        "steps": step_results,
        "oracle": oracle,
    }))
}

#[tauri::command]
async fn attach_android_proxy(device_id: String, port: u16) -> Result<String, String> {
    AndroidAdapter::enable_reverse_proxy(&device_id, port)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn detach_android_proxy(device_id: String, port: u16) -> Result<String, String> {
    AndroidAdapter::disable_reverse_proxy(&device_id, port)
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            run_doctor,
            evaluate_capabilities,
            list_devices,
            open_deeplink,
            spawn_android_mirror,
            read_android_logs,
            probe_remote_agent,
            export_poc_bundle,
            apply_chaos_preset,
            read_network_events,
            evaluate_oracle,
            audit_accessibility,
            list_recipe_templates,
            validate_recipe,
            start_network_proxy,
            export_har_file,
            run_recipe,
            attach_android_proxy,
            detach_android_proxy,
        ])
        .run(tauri::generate_context!())
        .expect("error while running MobiTether desktop application");
}
