use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use std::fmt;

#[derive(Debug)]
pub enum AppError {
    Database(sqlx::Error),
    S3Generic(String),
    Authentication,
    BadRequest(String),
    NotFound,
    Internal(String),
    #[cfg(feature = "ldap")]
    Ldap(ldap3::LdapError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Database(e) => write!(f, "Database error: {}", e),
            AppError::S3Generic(e) => write!(f, "S3 error: {}", e),
            AppError::Authentication => write!(f, "Authentication failed"),
            AppError::BadRequest(e) => write!(f, "Bad request: {}", e),
            AppError::NotFound => write!(f, "Resource not found"),
            AppError::Internal(e) => write!(f, "Internal error: {}", e),
            #[cfg(feature = "ldap")]
            AppError::Ldap(e) => write!(f, "LDAP error: {}", e),
        }
    }
}

impl std::error::Error for AppError {}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Database(e) => {
                tracing::error!("Database error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An error occurred while accessing the database.".to_string(),
                )
            }
            AppError::S3Generic(e) => {
                tracing::error!("S3 error: {}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An error occurred while accessing storage.".to_string(),
                )
            }
            AppError::Authentication => (
                StatusCode::UNAUTHORIZED,
                "Invalid username or password".to_string(),
            ),
            AppError::BadRequest(e) => (StatusCode::BAD_REQUEST, e),
            AppError::NotFound => (
                StatusCode::NOT_FOUND,
                "The requested resource was not found.".to_string(),
            ),
            AppError::Internal(e) => {
                tracing::error!("Internal error: {}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An unexpected error occurred.".to_string(),
                )
            }
            #[cfg(feature = "ldap")]
            AppError::Ldap(e) => {
                tracing::error!("LDAP error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An error occurred during authentication.".to_string(),
                )
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Database(e)
    }
}

#[cfg(feature = "ldap")]
impl From<ldap3::LdapError> for AppError {
    fn from(e: ldap3::LdapError) -> Self {
        AppError::Ldap(e)
    }
}
