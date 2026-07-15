use axum::{extract::{Path, State}, http::StatusCode, response::{IntoResponse, Json}, routing::{get, post}, Router};
use std::sync::{Arc, Mutex};
use crate::manager::state::{SharedState, core::ApiStatus, types::RosterEntry};

#[derive(Clone)]
pub struct ApiState {
    shared: Arc<Mutex<SharedState>>,
    token: Option<String>,
}

async fn get_status(State(state): State<ApiState>) -> Json<ApiStatus> {
    Json(state.shared.lock().unwrap().api_status())
}

async fn get_characters(State(state): State<ApiState>) -> Json<Vec<RosterEntry>> {
    Json(state.shared.lock().unwrap().roster.values().cloned().collect())
}

async fn post_focus_character(
    State(state): State<ApiState>,
    headers: axum::http::HeaderMap,
    Path(name): Path<String>,
) -> impl IntoResponse {
    if check_auth(&state, &headers).await.is_err() {   // <- is this call present?
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match state.shared.lock().unwrap().api_focus_character(&name) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (StatusCode::NOT_FOUND, e.to_string()).into_response(),
    }
}

async fn post_switch_profile(
    State(state): State<ApiState>,
    headers: axum::http::HeaderMap,
    Path(name): Path<String>,
) -> impl IntoResponse {
    if check_auth(&state, &headers).await.is_err() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    match state.shared.lock().unwrap().api_switch_profile(&name) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (StatusCode::NOT_FOUND, e.to_string()).into_response(),
    }
}

async fn check_auth(state: &ApiState, headers: &axum::http::HeaderMap) -> Result<(), axum::http::StatusCode> {
    let Some(required) = &state.token else {
        return Ok(()); // no token configured -> trust the bind address
    };
    let provided = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    if provided == Some(required.as_str()) {
        Ok(())
    } else {
        Err(axum::http::StatusCode::UNAUTHORIZED)
    }
}

pub async fn serve(shared: Arc<Mutex<SharedState>>, config: crate::config::profile::ApiConfig) {
    let state = ApiState { shared, token: config.token };
    let app = Router::new()
        .route("/api/status", get(get_status))
        .route("/api/characters", get(get_characters))
        .route("/api/character/{name}/focus", post(post_focus_character))
        .route("/api/profile/{name}", post(post_switch_profile))
        .with_state(state);

    let addr = format!("{}:{}", config.bind, config.port);
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!(error = %e, addr = %addr, "Failed to bind control API — check bind/port in Settings");
            return;
        }
    };
    tracing::info!(addr = %addr, "Control API listening");
    axum::serve(listener, app).await.unwrap();
}