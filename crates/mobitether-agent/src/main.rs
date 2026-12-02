use clap::Parser;
use mobitether_agent::build_router;
use tokio::net::TcpListener;
use uuid::Uuid;

#[derive(Parser)]
#[command(
    name = "mobitether-agent",
    version,
    about = "BYOI Remote Mac Worker for MobiTether — run on your own Mac (LAN / Tailscale / SSH tunnel)"
)]
struct Args {
    /// Interface and port to bind (default: 127.0.0.1:9470 for SSH tunnel; pass your LAN or Tailscale IP to share privately)
    #[arg(long, default_value = "127.0.0.1:9470")]
    bind: String,

    /// Optional pre-shared pairing token (generates a random one-time token if omitted)
    #[arg(long)]
    token: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let token = args
        .token
        .unwrap_or_else(|| format!("mt_{}", Uuid::new_v4().simple()));

    let listener = TcpListener::bind(&args.bind).await?;
    println!(
        "MobiTether BYOI Remote Agent listening on http://{}",
        args.bind
    );
    println!("Pairing Token : {token}");
    println!("Security Note : Keep this agent on localhost/SSH tunnel, LAN, Tailscale, or WireGuard — never expose directly to the public Internet.");

    let app = build_router(token);
    axum::serve(listener, app).await?;
    Ok(())
}
