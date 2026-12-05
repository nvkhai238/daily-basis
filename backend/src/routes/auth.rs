use crate::{
    auth::{create_token, hash_password, verify_password, AuthUser, COOKIE_NAME},
    error::AppError,
    state::AppState,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct User {
    id: Uuid,
    email: String,
    display_name: String,
    avatar_initial: String,
}
#[derive(Serialize)]
struct AuthResponse {
    user: User,
    token: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Credentials {
    email: String,
    password: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegisterInput {
    email: String,
    password: String,
    display_name: String,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(me))
}

fn set_cookie(headers: &mut HeaderMap, token: &str, max_age: i64) {
    let value = format!("{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}");
    if let Ok(value) = HeaderValue::from_str(&value) {
        headers.insert(header::SET_COOKIE, value);
    }
}

fn valid_email_password(email: &str, password: &str) -> bool {
    email.len() <= 255 && email.contains('@') && password.len() >= 8 && password.len() <= 128
}

async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterInput>,
) -> Result<(StatusCode, HeaderMap, Json<AuthResponse>), AppError> {
    let email = input.email.trim().to_lowercase();
    let display_name = input.display_name.trim();
    if !valid_email_password(&email, &input.password)
        || display_name.is_empty()
        || display_name.len() > 120
    {
        return Err(AppError::BadRequest(
            "Vui lòng kiểm tra email, mật khẩu và tên hiển thị.",
        ));
    }
    let password_hash = hash_password(&input.password).map_err(|_| AppError::Internal)?;
    let row = sqlx::query_as::<_, (Uuid, String, String, String)>(
        "INSERT INTO users (email, password_hash, display_name, avatar_initial) VALUES ($1, $2, $3, $4) RETURNING id, email, display_name, avatar_initial")
        .bind(email).bind(password_hash).bind(display_name).bind(display_name.chars().next().unwrap_or('M').to_string())
        .fetch_one(&state.db).await.map_err(|error| if let sqlx::Error::Database(db_error) = &error { if db_error.code().as_deref() == Some("23505") { AppError::Conflict } else { AppError::Database(error) } } else { AppError::Database(error) })?;
    response(state, row, StatusCode::CREATED)
}

async fn login(
    State(state): State<AppState>,
    Json(input): Json<Credentials>,
) -> Result<(StatusCode, HeaderMap, Json<AuthResponse>), AppError> {
    let email = input.email.trim().to_lowercase();
    let row = sqlx::query_as::<_, (Uuid, String, String, String, String)>(
        "SELECT id, email, display_name, avatar_initial, password_hash FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::Unauthorized)?;
    if !verify_password(&input.password, &row.4) {
        return Err(AppError::Unauthorized);
    }
    response(state, (row.0, row.1, row.2, row.3), StatusCode::OK)
}

fn response(
    state: AppState,
    row: (Uuid, String, String, String),
    status: StatusCode,
) -> Result<(StatusCode, HeaderMap, Json<AuthResponse>), AppError> {
    let token = create_token(row.0, &state.config.jwt_secret).map_err(|_| AppError::Internal)?;
    let mut headers = HeaderMap::new();
    set_cookie(&mut headers, &token, 60 * 60 * 24 * 30);
    Ok((
        status,
        headers,
        Json(AuthResponse {
            user: User {
                id: row.0,
                email: row.1,
                display_name: row.2,
                avatar_initial: row.3,
            },
            token,
        }),
    ))
}

async fn logout() -> (StatusCode, HeaderMap) {
    let mut headers = HeaderMap::new();
    set_cookie(&mut headers, "", 0);
    (StatusCode::NO_CONTENT, headers)
}

async fn me(State(state): State<AppState>, user: AuthUser) -> Result<Json<User>, AppError> {
    let row = sqlx::query_as::<_, (Uuid, String, String, String)>(
        "SELECT id, email, display_name, avatar_initial FROM users WHERE id = $1",
    )
    .bind(user.id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::Unauthorized)?;
    Ok(Json(User {
        id: row.0,
        email: row.1,
        display_name: row.2,
        avatar_initial: row.3,
    }))
}
