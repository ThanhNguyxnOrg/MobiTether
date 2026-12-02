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
        .with_state(state)
}

fn verify_auth(headers: &HeaderMap, expected_token: &str) -> Result<(), StatusCode> {
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let provided = auth
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if provided == expected_token {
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
    verify_auth(&headers, &state.pairing_token).map_err(|s| (s, "unauthorized".to_string()))?;
    IosAdapter::boot_simulator(&id)
        .await
        .map(|msg| {
            Json(ActionResponse {
                ok: true,
                message: msg,
            })
        })
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

async fn shutdown_device(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ActionResponse>, (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token).map_err(|s| (s, "unauthorized".to_string()))?;
    IosAdapter::shutdown_simulator(&id)
        .await
        .map(|msg| {
            Json(ActionResponse {
                ok: true,
                message: msg,
            })
        })
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

async fn open_deeplink(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<DeepLinkRequest>,
) -> Result<Json<ActionResponse>, (StatusCode, String)> {
    verify_auth(&headers, &state.pairing_token).map_err(|s| (s, "unauthorized".to_string()))?;
    IosAdapter::open_deeplink(&id, &payload.url)
        .await
        .map(|msg| {
            Json(ActionResponse {
                ok: true,
                message: msg,
            })
        })
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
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
