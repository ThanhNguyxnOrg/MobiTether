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
        ])
        .run(tauri::generate_context!())
        .expect("error while running MobiTether desktop application");
}
