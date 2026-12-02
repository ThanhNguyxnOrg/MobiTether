use clap::{Parser, Subcommand, ValueEnum};
use mobitether_core::{evaluate_capability_matrix, run_environment_doctor};
use mobitether_domain::{CapabilityStatus, DeviceKind, HostOs, Platform, ToolAvailability};

#[derive(Parser)]
#[command(
    name = "mobitether",
    version,
    about = "MobiTether CLI — local-first, BYOI mobile testing & debugging workbench"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run pre-flight Environment Doctor checks on this host
    Doctor {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Inspect the Honest Capability Matrix for a target platform and device kind
    Capabilities {
        #[arg(long, value_enum)]
        platform: CliPlatform,
        #[arg(long, value_enum)]
        kind: CliDeviceKind,
        /// Simulate a connected BYOI Remote Mac Agent
        #[arg(long)]
        remote_mac: bool,
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum CliPlatform {
    Android,
    Ios,
}

#[derive(Clone, Copy, ValueEnum)]
enum CliDeviceKind {
    Emulator,
    Simulator,
    Physical,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Doctor { json } => {
            let report = run_environment_doctor();
            if json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
                return;
            }
            println!(
                "MobiTether Environment Doctor ({})\n",
                report.host_os.label()
            );
            println!(
                "Readiness: Android={} | iOS Local={} | Network Lab={} | Remote Tether={}\n",
                yes_no(report.android_ready),
                yes_no(report.ios_local_ready),
                yes_no(report.network_lab_ready),
                yes_no(report.remote_tether_ready),
            );
            for check in &report.checks {
                let badge = match check.status {
                    ToolAvailability::Available => "[OK]  ",
                    ToolAvailability::Missing => "[MISS]",
                    ToolAvailability::NotApplicable => "[N/A] ",
                };
                println!("{} {:<42} ({})", badge, check.name, check.category);
                if let Some(ver) = &check.version {
                    println!("       version: {}", ver);
                }
                if let Some(rem) = &check.remediation {
                    println!("       hint: {}", rem);
                }
            }
        }
        Commands::Capabilities {
            platform,
            kind,
            remote_mac,
            json,
        } => {
            let doctor = run_environment_doctor();
            let platform = match platform {
                CliPlatform::Android => Platform::Android,
                CliPlatform::Ios => Platform::Ios,
            };
            let kind = match kind {
                CliDeviceKind::Emulator => DeviceKind::Emulator,
                CliDeviceKind::Simulator => DeviceKind::Simulator,
                CliDeviceKind::Physical => DeviceKind::Physical,
            };
            let matrix = evaluate_capability_matrix(
                HostOs::current(),
                platform,
                kind,
                remote_mac,
                Some(&doctor),
            );
            if json {
                println!("{}", serde_json::to_string_pretty(&matrix).unwrap());
                return;
            }
            println!(
                "Honest Capability Matrix — Host: {} | Target: {:?} {:?} | Remote Mac: {}\n",
                matrix.host_os.label(),
                matrix.platform,
                matrix.device_kind,
                yes_no(matrix.remote_mac_connected)
            );
            for entry in &matrix.entries {
                let badge = match entry.status {
                    CapabilityStatus::Supported => "SUPPORTED          ",
                    CapabilityStatus::Partial => "PARTIAL            ",
                    CapabilityStatus::RemoteMacRequired => "REMOTE_MAC_REQUIRED",
                    CapabilityStatus::RequiresDebugBuild => "REQUIRES_DEBUG     ",
                    CapabilityStatus::MissingToolchain => "MISSING_TOOLCHAIN  ",
                    CapabilityStatus::Unsupported => "UNSUPPORTED        ",
                };
                println!("{} | {}", badge, entry.label);
                println!("                    └─ {}", entry.reason);
            }
        }
    }
}

fn yes_no(v: bool) -> &'static str {
    if v {
        "YES"
    } else {
        "NO"
    }
}
