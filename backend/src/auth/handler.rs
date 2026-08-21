use axum::{Json, extract::State, http::StatusCode};
use crate::{
    auth::dto::{LoginRequest, LoginResponse, RegisterRequest},
    auth::service,
    shared::errors::AppError,
    shared::state::AppState,
};

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<StatusCode, AppError> {
    service::register(&state.db, payload).await?;
    Ok(StatusCode::CREATED)
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let response = service::login(&state.db, &state.config, payload).await?;
    Ok(Json(response))
}