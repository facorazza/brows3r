use axum::{Extension, Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use uuid::Uuid;

use crate::{
    auth::{authenticate_user, login_user, logout_user},
    error::AppError,
    models::{User, UserResponse},
    state::AppState,
};

#[derive(Serialize)]
pub struct SessionResponse {
    pub authenticated: bool,
    pub user: Option<UserResponse>,
}

pub async fn session<DB: sqlx::Database>(
    State(state): State<AppState<DB>>,
    session: Session,
) -> Result<Json<SessionResponse>, AppError>
where
    for<'c> &'c mut DB::Connection: sqlx::Executor<'c, Database = DB>,
    <DB as sqlx::Database>::Arguments: sqlx::IntoArguments<DB>,
    for<'r> User: sqlx::FromRow<'r, DB::Row>,
    for<'q> Uuid: sqlx::Encode<'q, DB> + sqlx::Type<DB>,
{
    let user_id: Option<Uuid> = session.get(crate::auth::USER_ID_KEY).await.ok().flatten();

    let user = if let Some(user_id) = user_id {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(&state.pool)
            .await?
    } else {
        None
    };

    Ok(Json(SessionResponse {
        authenticated: user.is_some(),
        user: user.map(UserResponse::from),
    }))
}

pub async fn user_list<DB: sqlx::Database>(
    State(state): State<AppState<DB>>,
    Extension(_user): Extension<User>,
) -> Result<Json<Vec<UserResponse>>, AppError>
where
    for<'c> &'c mut DB::Connection: sqlx::Executor<'c, Database = DB>,
    <DB as sqlx::Database>::Arguments: sqlx::IntoArguments<DB>,
    for<'r> User: sqlx::FromRow<'r, DB::Row>,
{
    let users = sqlx::query_as::<_, User>("SELECT * FROM users ORDER BY username")
        .fetch_all(&state.pool)
        .await?;

    Ok(Json(users.into_iter().map(UserResponse::from).collect()))
}

#[derive(Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
}

pub async fn login<DB: sqlx::Database>(
    State(state): State<AppState<DB>>,
    session: Session,
    Json(form): Json<LoginRequest>,
) -> Result<Json<UserResponse>, AppError>
where
    for<'c> &'c mut DB::Connection: sqlx::Executor<'c, Database = DB>,
    <DB as sqlx::Database>::Arguments: sqlx::IntoArguments<DB>,
    for<'r> User: sqlx::FromRow<'r, DB::Row>,
    for<'q> &'q str: sqlx::Encode<'q, DB>,
    for<'q> String: sqlx::Encode<'q, DB> + sqlx::Type<DB>,
    str: sqlx::Type<DB>,
{
    let user = authenticate_user(
        &state.pool,
        &form.username,
        &form.password,
        #[cfg(feature = "ldap")]
        &state.config,
    )
    .await;

    match user {
        Ok(user) => {
            tracing::info!("User {} logged in successfully", user.username);
            login_user(&session, user.id).await?;
            Ok(Json(UserResponse::from(user)))
        }
        Err(_) => {
            tracing::warn!("Failed login attempt for username: {}", form.username);
            Err(AppError::Authentication)
        }
    }
}

pub async fn logout(session: Session) -> Result<StatusCode, AppError> {
    logout_user(&session).await?;
    Ok(StatusCode::NO_CONTENT)
}
