use sqlx::PgPool;

use crate::auth::dto::{LoginRequest, LoginResponse, RegisterRequest};
use crate::auth::jwt;
use crate::auth::repository;
use crate::shared::config::Config;
use crate::shared::errors::AppError;

pub async fn register(
    db: &PgPool,
    payload: RegisterRequest,
) -> Result<(), AppError> {
    let password = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)
        .expect("failed to hash password");

    repository::create_user(db, &payload.name, &payload.email, &password).await?;
    Ok(())
}

pub async fn login(
    db: &PgPool,
    config: &Config,
    payload: LoginRequest,
) -> Result<LoginResponse, AppError> {
    let user = repository::find_by_email(db, &payload.email)
        .await?
        .ok_or(AppError::Unauthorized("Invalid email or password."))?;

    let valid = bcrypt::verify(&payload.password, &user.password).unwrap_or(false);
    if !valid {
        return Err(AppError::Unauthorized("Invalid email or password."));
    }

    let (access_token, refresh_token) = jwt::issue_tokens(user.id, config);

    Ok(LoginResponse {
        access_token,
        refresh_token,
    })
}
