use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    Database(sqlx::Error),
    NotFound(&'static str),
    Conflict(&'static str),
    Unauthorized(&'static str),
}

impl IntoResponse for AppError {
    // Axum calls this when a handler returns `Err(AppError)`.
    // `Result<T, E>` implements `IntoResponse` if both `T` and `E` do,
    // so the error is converted into an HTTP status + JSON body automatically.
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(message) => (StatusCode::NOT_FOUND, message),
            AppError::Conflict(message) => (StatusCode::CONFLICT, message),
            AppError::Unauthorized(message) => (StatusCode::UNAUTHORIZED, message),
            AppError::Database(err) => {
                eprintln!("database error: {err:?}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong. Please try again later.")
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        if matches!(&err, sqlx::Error::RowNotFound) {
            return AppError::NotFound("The requested record was not found.");
        }
        if let sqlx::Error::Database(db_err) = &err {
            // PostgreSQL unique_violation (e.g. duplicate email).
            if db_err.code().as_deref() == Some("23505") {
                eprintln!("database error: {err:?}");
                let message = match db_err.constraint() {
                    Some("users_email_key") => {
                        "An account with this email already exists."
                    }
                    _ => "This value is already in use.",
                };
                return AppError::Conflict(message);
            }
        }
        AppError::Database(err)
    }
}
