use mobitether_core::{evaluate_capability_matrix, run_environment_doctor};
use mobitether_domain::{CapabilityMatrix, DeviceKind, DoctorReport, HostOs, Platform};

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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![run_doctor, evaluate_capabilities])
        .run(tauri::generate_context!())
        .expect("error while running MobiTether desktop application");
}
