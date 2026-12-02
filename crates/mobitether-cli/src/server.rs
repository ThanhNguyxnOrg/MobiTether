use axum::{
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use mobitether_adapter_android::AndroidAdapter;
use mobitether_adapter_ios::IosAdapter;
use mobitether_core::{evaluate_capability_matrix, run_environment_doctor};
use mobitether_domain::{DeviceKind, HostOs, Platform};
use mobitether_oracle::{
    audit_accessibility, builtin_recipe_templates, evaluate_oracle, parse_and_validate_recipe,
    OracleAssertion, OracleSessionInput, UiNode,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::net::TcpListener;

#[derive(Deserialize)]
struct CapabilityQuery {
    platform: Platform,
    device_kind: DeviceKind,
    #[serde(default)]
    remote_mac: bool,
}

#[derive(Deserialize)]
struct OracleEvaluateBody {
    input: OracleSessionInput,
    assertions: Vec<OracleAssertion>,
}

#[derive(Deserialize)]
struct RecipeValidateBody {
    recipe_json: String,
}

pub fn build_local_api_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/doctor", get(doctor))
        .route("/api/v1/devices", get(devices))
        .route("/api/v1/capabilities", post(capabilities))
        .route("/api/v1/oracle/evaluate", post(oracle_evaluate))
        .route("/api/v1/oracle/audit-a11y", post(oracle_audit_a11y))
        .route("/api/v1/recipes/templates", get(recipe_templates))
        .route("/api/v1/recipes/validate", post(recipe_validate))
}

pub async fn run_local_api_server(bind: &str) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(bind).await?;
    println!("MobiTether Local REST API listening on http://{bind}");
    println!("  GET  /health");
    println!("  GET  /api/v1/doctor");
    println!("  GET  /api/v1/devices");
    println!("  POST /api/v1/capabilities");
    println!("  POST /api/v1/oracle/evaluate");
    println!("  POST /api/v1/oracle/audit-a11y");
    println!("  GET  /api/v1/recipes/templates");
    println!("  POST /api/v1/recipes/validate");
    axum::serve(listener, build_local_api_router()).await?;
    Ok(())
}

async fn health() -> Json<Value> {
    Json(json!({
        "service": "mobitether-local-api",
        "version": env!("CARGO_PKG_VERSION"),
        "status": "ok"
    }))
}

async fn doctor() -> Json<Value> {
    Json(serde_json::to_value(run_environment_doctor()).unwrap_or_else(|_| json!({})))
}

async fn devices() -> Json<Value> {
    let mut list = AndroidAdapter::list_devices().await.unwrap_or_default();
    list.extend(IosAdapter::list_devices().await);
    Json(serde_json::to_value(list).unwrap_or_else(|_| json!([])))
}

async fn capabilities(Json(q): Json<CapabilityQuery>) -> Json<Value> {
    let doc = run_environment_doctor();
    let matrix = evaluate_capability_matrix(
        HostOs::current(),
        q.platform,
        q.device_kind,
        q.remote_mac,
        Some(&doc),
    );
    Json(serde_json::to_value(matrix).unwrap_or_else(|_| json!({})))
}

async fn oracle_evaluate(Json(body): Json<OracleEvaluateBody>) -> Json<Value> {
    let report = evaluate_oracle(&body.input, &body.assertions);
    Json(serde_json::to_value(report).unwrap_or_else(|_| json!({})))
}

async fn oracle_audit_a11y(Json(nodes): Json<Vec<UiNode>>) -> Json<Value> {
    let report = audit_accessibility(&nodes);
    Json(serde_json::to_value(report).unwrap_or_else(|_| json!({})))
}

async fn recipe_templates() -> Json<Value> {
    Json(serde_json::to_value(builtin_recipe_templates()).unwrap_or_else(|_| json!([])))
}

async fn recipe_validate(
    Json(body): Json<RecipeValidateBody>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    match parse_and_validate_recipe(&body.recipe_json) {
        Ok((recipe, validation)) => Ok(Json(json!({
            "recipe": recipe,
            "validation": validation
        }))),
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": e.to_string() })),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn router_builds_cleanly() {
        let _router = build_local_api_router();
    }
}
