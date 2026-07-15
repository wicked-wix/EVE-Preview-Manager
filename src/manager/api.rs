use axum::{extract::{Path, State}, http::StatusCode, response::{IntoResponse, Json}, routing::{get, post}, Router};
use std::sync::{Arc, Mutex};
use crate::manager::state::{SharedState, core::ApiStatus, types::RosterEntry};

async fn get_status(State(state): State<Arc<Mutex<SharedState>>>) -> Json<ApiStatus> {
    Json(state.lock().unwrap().api_status())
}

async fn get_characters(State(state): State<Arc<Mutex<SharedState>>>) -> Json<Vec<RosterEntry>> {
    Json(state.lock().unwrap().roster.values().cloned().collect())
}

async fn post_focus_character(
    State(state): State<Arc<Mutex<SharedState>>>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    match state.lock().unwrap().api_focus_character(&name) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (StatusCode::NOT_FOUND, e.to_string()).into_response(),
    }
}

async fn post_switch_profile(
    State(state): State<Arc<Mutex<SharedState>>>,
    Path(name): Path<String>,
) -> impl IntoResponse {
    match state.lock().unwrap().api_switch_profile(&name) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (StatusCode::NOT_FOUND, e.to_string()).into_response(),
    }
}

pub async fn serve(state: Arc<Mutex<SharedState>>) {
    println!("SERVE FN ENTERED"); // Debugging output to confirm function entry
    let app = Router::new()
        .route("/api/status", get(get_status))
        .route("/api/characters", get(get_characters))
        .route("/api/character/:name/focus", post(post_focus_character))
        .route("/api/profile/:name", post(post_switch_profile))
        .with_state(state);

    println!("ROUTER BUILT, BINDING"); // Debugging output to confirm router setup before binding

    // TODO: pull bind/port/token from config.global (add an ApiConfig section as
    // discussed earlier) instead of hardcoding — left simple here to get it running first.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:7890").await.unwrap();
    println!("BOUND, SERVING"); // Debugging output to confirm successful binding before serving
    axum::serve(listener, app).await.unwrap();
}