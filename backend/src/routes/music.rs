use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/music/playlists", get(list).post(create).delete(remove))
        .route("/music/playlists/{id}", axum::routing::delete(remove_by_id))
}

async fn list(State(state): State<AppState>, user: AuthUser) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT id,title,channel,youtube_id,duration_label,icon,created_at FROM music_playlists WHERE user_id=$1 ORDER BY created_at DESC")
        .bind(user.id).fetch_all(&state.db).await?;
    let playlists = rows.iter().map(|row| Ok(json!({"id":row.try_get::<Uuid,_>("id")?,"title":row.try_get::<String,_>("title")?,"channel":row.try_get::<String,_>("channel")?,"youtubeId":row.try_get::<String,_>("youtube_id")?,"durationLabel":row.try_get::<String,_>("duration_label")?,"icon":row.try_get::<String,_>("icon")?,"createdAt":row.try_get::<chrono::DateTime<chrono::Utc>,_>("created_at")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?;
    Ok(Json(json!({"playlists":playlists})))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlaylistInput {
    title: String,
    channel: Option<String>,
    youtube_id: String,
    duration_label: Option<String>,
    icon: Option<String>,
}

async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<PlaylistInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let title = input.title.trim();
    let channel = input.channel.unwrap_or_else(|| "YouTube".into());
    let video_id = input.youtube_id.trim();
    let duration_label = input.duration_label.unwrap_or_default();
    let icon = input.icon.unwrap_or_else(|| "music_note".into());
    if title.is_empty()
        || title.len() > 160
        || channel.trim().is_empty()
        || channel.len() > 120
        || video_id.is_empty()
        || video_id.len() > 32
        || duration_label.len() > 32
        || icon.is_empty()
        || icon.len() > 40
        || !video_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::BadRequest(
            "Tên danh sách hoặc mã video YouTube chưa hợp lệ",
        ));
    }
    let row = sqlx::query("INSERT INTO music_playlists(user_id,title,channel,youtube_id,duration_label,icon) VALUES($1,$2,$3,$4,$5,$6) RETURNING id,title,channel,youtube_id,duration_label,icon,created_at")
        .bind(user.id).bind(title).bind(channel).bind(video_id).bind(duration_label).bind(icon).fetch_one(&state.db).await?;
    Ok((
        StatusCode::CREATED,
        Json(
            json!({"playlist":{"id":row.try_get::<Uuid,_>("id")?,"title":row.try_get::<String,_>("title")?,"channel":row.try_get::<String,_>("channel")?,"youtubeId":row.try_get::<String,_>("youtube_id")?,"durationLabel":row.try_get::<String,_>("duration_label")?,"icon":row.try_get::<String,_>("icon")?,"createdAt":row.try_get::<chrono::DateTime<chrono::Utc>,_>("created_at")?}}),
        ),
    ))
}

async fn remove(State(state): State<AppState>, user: AuthUser) -> Result<StatusCode, AppError> {
    sqlx::query("DELETE FROM music_playlists WHERE user_id=$1")
        .bind(user.id)
        .execute(&state.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_by_id(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM music_playlists WHERE user_id=$1 AND id=$2")
        .bind(user.id)
        .bind(id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::BadRequest("Không tìm thấy danh sách phát"));
    }
    Ok(StatusCode::NO_CONTENT)
}
