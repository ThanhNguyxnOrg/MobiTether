use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use mobitether_adapter_ios::IosAdapter;
use mobitether_core::run_environment_doctor;
use mobitether_domain::{Device, DoctorReport};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone)]
pub struct AgentState {
    pub pairing_token: Arc<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub service: String,
    pub version: String,
    pub ok: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeepLinkRequest {
    pub url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ActionResponse {
    pub ok: bool,
    pub message: String,
}

/// Builds the authenticated BYOI Remote Mac Agent HTTP router.
/// Designed to bind to private interfaces (localhost/SSH tunnel, LAN, Tailscale, WireGuard)
/// and NEVER exposed directly to the public Internet.
pub fn build_router(pairing_token: String) -> Router {
    let state = AgentState {
        pairing_token: Arc::new(pairing_token),
    };

    Router::new()
        .route("/health", get(health))
        .route("/v1/doctor", get(get_doctor))
        .route("/v1/devices", get(list_devices))
        .route("/v1/devices/{id}/boot", post(boot_device))
        .route("/v1/devices/{id}/shutdown", post(shutdown_device))
        .route("/v1/devices/{id}/deeplink", post(open_deeplink))
        .route("/v1/devices/{id}/logs", get(read_ios_logs))
        .route("/v1/devices/{id}/screenshot.png", get(stream_screenshot_png))
        .route("/v1/devices/{id}/slim", post(slim_simulator))
        .route("/v1/devices/{id}/install", post(install_app_path))
        .with_state(state)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn verify_auth(headers: &HeaderMap, expected_token: &str) -> Result<(), StatusCode> {
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let provided = auth.strip_prefix("Bearer ").ok_or(StatusCode::UNAUTHORIZED)?;
    if constant_time_eq(provided.as_bytes(), expected_token.as_bytes()) {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        service: "mobitether-agent".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        ok: true,
    })
}

async fn get_doctor(
    State(state): State<AgentState>,
    headers: HeaderMap,
) -> Result<Json<DoctorReport>, StatusCode> {
    verify_auth(&headers, &state.pairing_token)?;
    Ok(Json(run_environment_doctor()))
}

async fn list_devices(
    State(state): State<AgentState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Device>>, StatusCode> {
    verify_auth(&headers, &state.pairing_token)?;
    Ok(Json(IosAdapter::list_devices().await))
}

async fn boot_device(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ActionResponse>, (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token)
        .map_err(|s| (s, "unauthorized".to_string()))?;
    IosAdapter::boot_simulator(&id)
        .await
        .map(|msg| Json(ActionResponse { ok: true, message: msg }))
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

async fn shutdown_device(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ActionResponse>, (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token)
        .map_err(|s| (s, "unauthorized".to_string()))?;
    IosAdapter::shutdown_simulator(&id)
        .await
        .map(|msg| Json(ActionResponse { ok: true, message: msg }))
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

async fn open_deeplink(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<DeepLinkRequest>,
) -> Result<Json<ActionResponse>, (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token)
        .map_err(|s| (s, "unauthorized".to_string()))?;
    IosAdapter::open_deeplink(&id, &payload.url)
        .await
        .map(|msg| Json(ActionResponse { ok: true, message: msg }))
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

async fn read_ios_logs(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Vec<mobitether_domain::LogEntry>>, (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token)
        .map_err(|s| (s, "unauthorized".to_string()))?;
    let output = tokio::process::Command::new("xcrun")
        .args(["simctl", "spawn", &id, "log", "show", "--last", "30s", "--style", "compact"])
        .output()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("xcrun failed: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err((StatusCode::BAD_REQUEST, stderr));
    }

    let raw = String::from_utf8_lossy(&output.stdout);
    let entries: Vec<mobitether_domain::LogEntry> = raw
        .lines()
        .skip(1)
        .take(200)
        .map(|line| {
            let lower = line.to_lowercase();
            let is_crash = lower.contains("fatal") || lower.contains("exc_bad_access") || lower.contains("sigabrt");
            let level = if is_crash {
                mobitether_domain::LogLevel::Fatal
            } else if lower.contains("error") || lower.contains("fault") {
                mobitether_domain::LogLevel::Error
            } else if lower.contains("warn") {
                mobitether_domain::LogLevel::Warn
            } else {
                mobitether_domain::LogLevel::Info
            };
            mobitether_domain::LogEntry {
                timestamp: None,
                level,
                tag: "iOSUnifiedLog".to_string(),
                message: line.to_string(),
                is_crash,
            }
        })
        .collect();
    Ok(Json(entries))
}

#[derive(Deserialize)]
struct InstallAppRequest {
    app_path: String,
}

/// Captures a live PNG frame from an iOS Simulator on the Remote Mac (inspired by baguette & WSM
/// remote window streaming) so Windows/Linux clients can preview the Simulator inside Device Stage.
async fn stream_screenshot_png(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<([(axum::http::header::HeaderName, &'static str); 1], Vec<u8>), (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token)
        .map_err(|s| (s, "unauthorized".to_string()))?;
    let tmp_path = std::env::temp_dir().join(format!("mt-agent-shot-{}.png", uuid::Uuid::new_v4()));
    IosAdapter::screenshot(&id, &tmp_path, true)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let bytes = std::fs::read(&tmp_path)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let _ = std::fs::remove_file(&tmp_path);
    Ok(([(axum::http::header::CONTENT_TYPE, "image/png")], bytes))
}

/// Disables heavy non-essential iOS Simulator background daemons (inspired by MobAI-App/simslim)
/// to reduce RAM/CPU load on user-owned Mac mini / Cloud Mac workers.
async fn slim_simulator(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ActionResponse>, (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token)
        .map_err(|s| (s, "unauthorized".to_string()))?;
    let daemons = [
        "com.apple.photoanalysisd",
        "com.apple.mediaanalysisd",
        "com.apple.suggestd",
        "com.apple.parsec-fbf",
    ];
    let mut disabled = 0usize;
    for svc in daemons {
        let target = format!("system/{svc}");
        if let Ok(out) = tokio::process::Command::new("xcrun")
            .args(["simctl", "spawn", &id, "launchctl", "disable", &target])
            .output()
            .await
        {
            if out.status.success() {
                disabled += 1;
            }
        }
    }
    Ok(Json(ActionResponse {
        ok: true,
        message: format!("Slimmed simulator {id}: disabled {disabled}/{} background daemons", daemons.len()),
    }))
}

async fn install_app_path(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<InstallAppRequest>,
) -> Result<Json<ActionResponse>, (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token)
        .map_err(|s| (s, "unauthorized".to_string()))?;
    let out = tokio::process::Command::new("xcrun")
        .args(["simctl", "install", &id, &payload.app_path])
        .output()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("xcrun failed: {e}")))?;
    if !out.status.success() {
        return Err((
            StatusCode::BAD_REQUEST,
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    Ok(Json(ActionResponse {
        ok: true,
        message: format!("Installed {} onto simulator {id}", payload.app_path),
    }))
}

#[derive(Debug, Error)]
pub enum RemoteClientError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("remote agent returned status {0}: {1}")]
    Status(u16, String),
}

/// Typed client used by Windows/Linux Desktop, CLI, and MCP to talk to a user-owned Mac Agent.
pub struct RemoteAgentClient {
    base_url: String,
    token: String,
    http: reqwest::Client,
}

impl RemoteAgentClient {
    pub fn new(base_url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token: token.into(),
            http: reqwest::Client::new(),
        }
    }

    pub async fn doctor(&self) -> Result<DoctorReport, RemoteClientError> {
        let resp = self
            .http
            .get(format!("{}/v1/doctor", self.base_url))
            .bearer_auth(&self.token)
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(RemoteClientError::Status(
                resp.status().as_u16(),
                resp.text().await.unwrap_or_default(),
            ));
        }
        Ok(resp.json().await?)
    }

    pub async fn list_devices(&self) -> Result<Vec<Device>, RemoteClientError> {
        let resp = self
            .http
            .get(format!("{}/v1/devices", self.base_url))
            .bearer_auth(&self.token)
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(RemoteClientError::Status(
                resp.status().as_u16(),
                resp.text().await.unwrap_or_default(),
            ));
        }
        Ok(resp.json().await?)
    }

    pub async fn open_deeplink(
        &self,
        device_id: &str,
        url: &str,
    ) -> Result<ActionResponse, RemoteClientError> {
        let resp = self
            .http
            .post(format!("{}/v1/devices/{device_id}/deeplink", self.base_url))
            .bearer_auth(&self.token)
            .json(&DeepLinkRequest {
                url: url.to_string(),
            })
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(RemoteClientError::Status(
                resp.status().as_u16(),
                resp.text().await.unwrap_or_default(),
            ));
        }
        Ok(resp.json().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn agent_enforces_bearer_token_and_serves_doctor() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let router = build_router("secret-pairing-token".to_string());

        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });

        let base = format!("http://{addr}");
        let bad_client = RemoteAgentClient::new(&base, "wrong-token");
        assert!(bad_client.doctor().await.is_err());

        let good_client = RemoteAgentClient::new(&base, "secret-pairing-token");
        let report = good_client.doctor().await.unwrap();
        assert!(!report.checks.is_empty());
    }
}
