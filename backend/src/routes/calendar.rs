use super::{
    bank::{new_secret, secret_hash},
    lunar::event_matches,
};
use crate::{
    auth::AuthUser,
    domain::{
        ics::{render_calendar, OutgoingEvent},
        lunar,
    },
    error::AppError,
    services::{calendar_sync, schedule::extend_series},
    state::AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use chrono::{DateTime, Duration, NaiveDate, NaiveTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

const MAX_FEEDS: i64 = 10;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/agenda", get(agenda))
        .route("/calendar/feeds", get(list_feeds).post(create_feed))
        .route("/calendar/feeds/{id}", delete(delete_feed))
        .route("/calendar/feeds/{id}/sync", post(sync_feed))
        .route(
            "/calendar/share",
            get(share_status).post(create_share).delete(delete_share),
        )
        .route("/calendar/public/{file}", get(public_calendar))
}

fn today() -> NaiveDate {
    (Utc::now() + Duration::hours(7)).date_naive()
}

#[derive(Deserialize)]
struct AgendaQuery {
    date: NaiveDate,
}
/// Everything dated on one day across modules: tasks, linked calendars, bills, savings and lunar events.
async fn agenda(
    State(s): State<AppState>,
    user: AuthUser,
    Query(query): Query<AgendaQuery>,
) -> Result<Json<Value>, AppError> {
    let date = query.date.to_string();
    extend_series(&s.db, user.id, query.date).await?;
    let tasks = sqlx::query("SELECT id,title,start_time FROM schedule_tasks WHERE user_id=$1 AND date=$2 AND status='todo' ORDER BY start_time")
        .bind(user.id).bind(&date).fetch_all(&s.db).await?;
    let events = sqlx::query("SELECT e.id,e.title,e.location,e.date,e.end_date,e.start_time,e.end_time,f.name AS feed_name FROM external_events e JOIN calendar_feeds f ON f.id=e.feed_id WHERE e.user_id=$1 AND e.date <= $2 AND e.end_date >= $2 ORDER BY e.date=$2 AND e.start_time IS NOT NULL,e.start_time")
        .bind(user.id).bind(&date).fetch_all(&s.db).await?;
    // Unpaid bills stay on today's agenda until they are recorded.
    let bills = sqlx::query("SELECT id,description,amount,type,next_due_date FROM recurring_transactions WHERE user_id=$1 AND is_active AND (next_due_date=$2 OR ($3 AND next_due_date < $2)) ORDER BY next_due_date")
        .bind(user.id).bind(&date).bind(query.date == today()).fetch_all(&s.db).await?;
    let goals = sqlx::query("SELECT id,name FROM savings_goals WHERE user_id=$1 AND target_date=$2 AND current_amount < target_amount")
        .bind(user.id).bind(&date).fetch_all(&s.db).await?;
    let day = lunar::solar_to_lunar(query.date);
    let lunar_events = sqlx::query("SELECT id,title FROM lunar_events WHERE user_id=$1 AND lunar_day=$2 AND (lunar_month=$3 OR lunar_month IS NULL)")
        .bind(user.id).bind(day.day).bind(day.month).fetch_all(&s.db).await?;
    let events = events
        .iter()
        .map(|r| {
            // A multi-day event only has a start time on its first day and an end time on its last.
            let starts = r.try_get::<String, _>("date")? == date;
            let ends = r.try_get::<String, _>("end_date")? == date;
            let start = r.try_get::<Option<String>, _>("start_time")?.filter(|_| starts);
            let end = r.try_get::<Option<String>, _>("end_time")?.filter(|_| ends);
            Ok(json!({"id":r.try_get::<Uuid,_>("id")?,"title":r.try_get::<String,_>("title")?,"location":r.try_get::<Option<String>,_>("location")?,"startTime":start,"endTime":end,"feedName":r.try_get::<String,_>("feed_name")?}))
        })
        .collect::<Result<Vec<Value>, sqlx::Error>>()?;
    Ok(Json(json!({
        "date": date,
        "events": events,
        "tasks": tasks.iter().map(|r| Ok(json!({"id":r.try_get::<Uuid,_>("id")?,"title":r.try_get::<String,_>("title")?,"startTime":r.try_get::<String,_>("start_time")?}))).collect::<Result<Vec<Value>, sqlx::Error>>()?,
        "bills": bills.iter().map(|r| Ok(json!({"id":r.try_get::<Uuid,_>("id")?,"description":r.try_get::<String,_>("description")?,"amount":r.try_get::<i64,_>("amount")?,"type":r.try_get::<String,_>("type")?,"dueDate":r.try_get::<String,_>("next_due_date")?}))).collect::<Result<Vec<Value>, sqlx::Error>>()?,
        "goals": goals.iter().map(|r| Ok(json!({"id":r.try_get::<Uuid,_>("id")?,"name":r.try_get::<String,_>("name")?}))).collect::<Result<Vec<Value>, sqlx::Error>>()?,
        "lunarEvents": lunar_events.iter().map(|r| Ok(json!({"id":r.try_get::<Uuid,_>("id")?,"title":r.try_get::<String,_>("title")?}))).collect::<Result<Vec<Value>, sqlx::Error>>()?,
    })))
}

async fn list_feeds(State(s): State<AppState>, user: AuthUser) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT f.id,f.name,f.last_synced_at,f.last_error,(SELECT COUNT(*) FROM external_events e WHERE e.feed_id=f.id) AS event_count FROM calendar_feeds f WHERE f.user_id=$1 ORDER BY f.created_at")
        .bind(user.id).fetch_all(&s.db).await?;
    // The URL often grants access to a private calendar, so it is never sent back.
    let feeds = rows.iter().map(|r| Ok(json!({"id":r.try_get::<Uuid,_>("id")?,"name":r.try_get::<String,_>("name")?,"lastSyncedAt":r.try_get::<Option<DateTime<Utc>>,_>("last_synced_at")?,"lastError":r.try_get::<Option<String>,_>("last_error")?,"eventCount":r.try_get::<i64,_>("event_count")?}))).collect::<Result<Vec<Value>, sqlx::Error>>()?;
    Ok(Json(json!({ "feeds": feeds })))
}

#[derive(Deserialize)]
struct FeedInput {
    name: String,
    url: String,
}
async fn create_feed(
    State(s): State<AppState>,
    user: AuthUser,
    Json(input): Json<FeedInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(AppError::BadRequest("Tên lịch cần từ 1 đến 80 ký tự"));
    }
    let url = calendar_sync::parse_url(&input.url)?;
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM calendar_feeds WHERE user_id=$1")
        .bind(user.id)
        .fetch_one(&s.db)
        .await?;
    if count >= MAX_FEEDS {
        return Err(AppError::BadRequest(
            "Bạn chỉ có thể liên kết tối đa 10 lịch",
        ));
    }
    let events = calendar_sync::fetch_events(url.clone()).await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO calendar_feeds(user_id,name,url) VALUES($1,$2,$3) ON CONFLICT(user_id,url) DO NOTHING RETURNING id")
        .bind(user.id).bind(name).bind(url.as_str()).fetch_optional(&s.db).await?
        .ok_or(AppError::BadRequest("Lịch này đã được liên kết"))?;
    calendar_sync::store_events(&s, id, &events).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({"id":id,"eventCount":events.len()})),
    ))
}
async fn delete_feed(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    sqlx::query("DELETE FROM calendar_feeds WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .execute(&s.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn sync_feed(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let url: String =
        sqlx::query_scalar("SELECT url FROM calendar_feeds WHERE id=$1 AND user_id=$2")
            .bind(id)
            .bind(user.id)
            .fetch_optional(&s.db)
            .await?
            .ok_or(AppError::BadRequest("Không tìm thấy lịch"))?;
    calendar_sync::sync_feed(&s, id, &url).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn share_status(State(s): State<AppState>, user: AuthUser) -> Result<Json<Value>, AppError> {
    let enabled: bool =
        sqlx::query_scalar("SELECT calendar_token_hash IS NOT NULL FROM users WHERE id=$1")
            .bind(user.id)
            .fetch_one(&s.db)
            .await?;
    Ok(Json(json!({ "enabled": enabled })))
}
/// Only the hash is stored: the link is shown once and creating a new one revokes the old one.
async fn create_share(State(s): State<AppState>, user: AuthUser) -> Result<Json<Value>, AppError> {
    let token = new_secret();
    sqlx::query("UPDATE users SET calendar_token_hash=$2 WHERE id=$1")
        .bind(user.id)
        .bind(secret_hash(&token))
        .execute(&s.db)
        .await?;
    Ok(Json(
        json!({"path": format!("/api/calendar/public/{token}.ics")}),
    ))
}
async fn delete_share(State(s): State<AppState>, user: AuthUser) -> Result<StatusCode, AppError> {
    sqlx::query("UPDATE users SET calendar_token_hash=NULL WHERE id=$1")
        .bind(user.id)
        .execute(&s.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Public because calendar apps cannot log in; the secret token in the path identifies the user.
async fn public_calendar(
    State(s): State<AppState>,
    Path(file): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let token = file.strip_suffix(".ics").unwrap_or(&file);
    let user: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE calendar_token_hash=$1")
        .bind(secret_hash(token))
        .fetch_optional(&s.db)
        .await?
        .ok_or(AppError::Unauthorized)?;
    let today = today();
    extend_series(&s.db, user, today + Duration::days(90)).await?;
    let tasks = sqlx::query("SELECT id,title,date,start_time,end_time FROM schedule_tasks WHERE user_id=$1 AND date >= $2 ORDER BY date,start_time")
        .bind(user).bind((today - Duration::days(30)).to_string()).fetch_all(&s.db).await?;
    let bills = sqlx::query("SELECT id,description,next_due_date FROM recurring_transactions WHERE user_id=$1 AND is_active")
        .bind(user).fetch_all(&s.db).await?;
    let lunar_events =
        sqlx::query("SELECT id,title,lunar_day,lunar_month FROM lunar_events WHERE user_id=$1")
            .bind(user)
            .fetch_all(&s.db)
            .await?;
    let time = |value: &str| NaiveTime::parse_from_str(value, "%H:%M").ok();
    let mut events = Vec::new();
    for row in &tasks {
        let end: Option<String> = row.try_get("end_time")?;
        if let Ok(date) = row.try_get::<String, _>("date")?.parse() {
            events.push(OutgoingEvent {
                uid: row.try_get::<Uuid, _>("id")?.to_string(),
                title: row.try_get("title")?,
                date,
                times: time(row.try_get("start_time")?)
                    .map(|start| (start, end.as_deref().and_then(time))),
            });
        }
    }
    for row in &bills {
        if let Ok(date) = row.try_get::<String, _>("next_due_date")?.parse() {
            events.push(OutgoingEvent {
                uid: format!("{}-{date}", row.try_get::<Uuid, _>("id")?),
                title: format!("Đến hạn: {}", row.try_get::<String, _>("description")?),
                date,
                times: None,
            });
        }
    }
    for date in today.iter_days().take(366) {
        let day = lunar::solar_to_lunar(date);
        for row in &lunar_events {
            if event_matches(
                day.day,
                day.month,
                row.try_get("lunar_day")?,
                row.try_get("lunar_month")?,
            ) {
                events.push(OutgoingEvent {
                    uid: format!("{}-{date}", row.try_get::<Uuid, _>("id")?),
                    title: row.try_get("title")?,
                    date,
                    times: None,
                });
            }
        }
    }
    Ok((
        [
            (header::CONTENT_TYPE, "text/calendar; charset=utf-8"),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        render_calendar(&events, Utc::now()),
    ))
}
