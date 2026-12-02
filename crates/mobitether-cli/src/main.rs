mod mcp;

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use mobitether_adapter_android::AndroidAdapter;
use mobitether_adapter_ios::IosAdapter;
use mobitether_agent::RemoteAgentClient;
use mobitether_core::{evaluate_capability_matrix, run_environment_doctor};
use mobitether_domain::{CapabilityStatus, DeviceKind, HostOs, Platform, ToolAvailability};

#[derive(Parser)]
#[command(
    name = "mobitether",
    version,
    about = "MobiTether CLI & MCP Server — local-first, BYOI Android & iOS testing workbench"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run pre-flight Environment Doctor checks on this host
    Doctor {
        #[arg(long)]
        json: bool,
    },
    /// Inspect the Honest Capability Matrix for a target platform and device kind
    Capabilities {
        #[arg(long, value_enum)]
        platform: CliPlatform,
        #[arg(long, value_enum)]
        kind: CliDeviceKind,
        #[arg(long)]
        remote_mac: bool,
        #[arg(long)]
        json: bool,
    },
    /// Discover connected Android, local/USB iOS, and BYOI Remote Mac devices
    Devices {
        #[arg(long)]
        remote_url: Option<String>,
        #[arg(long)]
        remote_token: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Open a deep link / URL scheme on a target device
    Deeplink {
        #[arg(long, value_enum)]
        platform: CliPlatform,
        #[arg(long)]
        device_id: String,
        #[arg(long)]
        url: String,
    },
    /// Capture a lossless PNG screenshot from a target device
    Screenshot {
        #[arg(long, value_enum)]
        platform: CliPlatform,
        #[arg(long)]
        device_id: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        simulator: bool,
    },
    /// Launch interactive Android screen mirror & optional PoC MP4 recording via scrcpy
    Mirror {
        #[arg(long)]
        device_id: String,
        /// Show visual touch indicators (recommended for PoC videos)
        #[arg(long, default_value_t = true)]
        show_touches: bool,
        /// Optional MP4 output path for uncut PoC recording
        #[arg(long)]
        record: Option<PathBuf>,
    },
    /// Read recent Android Logcat lines with crash/ANR highlighting
    Logs {
        #[arg(long)]
        device_id: String,
        #[arg(long, default_value_t = 100)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Start the Model Context Protocol (MCP) server over stdio for AI coding agents
    Mcp,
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Doctor { json } => {
            let report = run_environment_doctor();
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }
            println!(
                "MobiTether Environment Doctor ({})\n",
                report.host_os.label()
            );
            println!(
                "Readiness: Android={} | iOS Local={} | iOS USB(No-Mac)={} | Network Lab={} | Remote Tether={}\n",
                yes_no(report.android_ready),
                yes_no(report.ios_local_ready),
                yes_no(report.ios_usb_ready),
                yes_no(report.network_lab_ready),
                yes_no(report.remote_tether_ready),
            );
            for check in &report.checks {
                let badge = match check.status {
                    ToolAvailability::Available => "[OK]  ",
                    ToolAvailability::Missing => "[MISS]",
                    ToolAvailability::NotApplicable => "[N/A] ",
                };
                println!("{} {:<45} ({})", badge, check.name, check.category);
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
                println!("{}", serde_json::to_string_pretty(&matrix)?);
                return Ok(());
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
        Commands::Devices {
            remote_url,
            remote_token,
            json,
        } => {
            let mut devices = AndroidAdapter::list_devices().await.unwrap_or_default();
            devices.extend(IosAdapter::list_devices().await);
            if let (Some(url), Some(tok)) = (remote_url, remote_token) {
                let client = RemoteAgentClient::new(url, tok);
                match client.list_devices().await {
                    Ok(remote_devs) => devices.extend(remote_devs),
                    Err(e) => eprintln!("warning: remote agent unreachable: {e}"),
                }
            }
            if json {
                println!("{}", serde_json::to_string_pretty(&devices)?);
                return Ok(());
            }
            if devices.is_empty() {
                println!("No connected Android or iOS devices found. Run `mobitether doctor` to inspect your environment.");
            } else {
                for d in &devices {
                    println!(
                        "[{:?} {:?}] {} ({}) — online={} transport={:?}",
                        d.platform, d.kind, d.name, d.id, d.online, d.transport
                    );
                }
            }
        }
        Commands::Deeplink {
            platform,
            device_id,
            url,
        } => {
            let out = match platform {
                CliPlatform::Android => AndroidAdapter::open_deeplink(&device_id, &url).await?,
                CliPlatform::Ios => IosAdapter::open_deeplink(&device_id, &url).await?,
            };
            println!("Deep link dispatched: {}", out.trim());
        }
        Commands::Screenshot {
            platform,
            device_id,
            out,
            simulator,
        } => {
            let cap = match platform {
                CliPlatform::Android => AndroidAdapter::screenshot(&device_id, &out).await?,
                CliPlatform::Ios => IosAdapter::screenshot(&device_id, &out, simulator).await?,
            };
            println!("Saved screenshot ({} bytes) -> {}", cap.bytes, cap.path);
        }
        Commands::Mirror {
            device_id,
            show_touches,
            record,
        } => {
            let pid = AndroidAdapter::spawn_scrcpy(&device_id, show_touches, record.as_deref())?;
            println!("Started scrcpy mirror/control (pid={pid}) for {device_id}");
        }
        Commands::Logs {
            device_id,
            limit,
            json,
        } => {
            let logs = AndroidAdapter::read_recent_logs(&device_id, limit).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&logs)?);
                return Ok(());
            }
            for entry in &logs {
                let flag = if entry.is_crash { "[CRASH] " } else { "" };
                println!(
                    "{}{:?}/{}: {}",
                    flag, entry.level, entry.tag, entry.message
                );
            }
        }
        Commands::Mcp => {
            mcp::run_mcp_stdio_server().await?;
        }
    }

    Ok(())
}

fn yes_no(v: bool) -> &'static str {
    if v {
        "YES"
    } else {
        "NO"
    }
}
