use crate::{
    auth::AuthUser,
    domain::sm2::{self, CardSchedule},
    error::AppError,
    state::AppState,
};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/subjects", get(subjects).post(create_subject))
        .route(
            "/subjects/{id}",
            axum::routing::patch(update_subject).delete(delete_subject),
        )
        .route("/notes", get(search_notes))
        .route(
            "/notes/{date}",
            get(get_note).put(put_note).delete(delete_note),
        )
        .route(
            "/flashcards",
            get(flashcards)
                .post(create_flashcard)
                .delete(delete_flashcard),
        )
        .route(
            "/flashcards/{id}/review",
            axum::routing::post(review_flashcard),
        )
        .route("/pomodoro/goals", get(goals).post(create_goal))
        .route(
            "/pomodoro/goals/{id}",
            axum::routing::patch(update_goal).delete(delete_goal),
        )
        .route("/pomodoro/stats", get(pomodoro_stats))
}

fn subject_json(row: &sqlx::postgres::PgRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id":row.try_get::<Uuid,_>("id")?,"name":row.try_get::<String,_>("name")?,"color":row.try_get::<String,_>("color")?,"targetHours":row.try_get::<i32,_>("target_hours")?,"focusMinutes":row.try_get::<i64,_>("focus_minutes")?}),
    )
}
async fn subjects(State(s): State<AppState>, u: AuthUser) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT s.id,s.name,s.color,s.target_hours,COALESCE(SUM(p.duration_minutes) FILTER (WHERE p.mode='focus'),0)::BIGINT AS focus_minutes FROM study_subjects s LEFT JOIN pomodoro_sessions p ON p.subject_id=s.id AND p.user_id=$1 WHERE s.user_id=$1 GROUP BY s.id ORDER BY s.created_at")
        .bind(u.id).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"subjects":rows.iter().map(subject_json).collect::<Result<Vec<_>,_>>()?}),
    ))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubjectInput {
    name: String,
    color: Option<String>,
    target_hours: Option<i32>,
}
async fn create_subject(
    State(s): State<AppState>,
    u: AuthUser,
    Json(i): Json<SubjectInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let name = i.name.trim();
    if name.is_empty()
        || name.len() > 100
        || i.target_hours.is_some_and(|v| !(1..=10000).contains(&v))
    {
        return Err(AppError::BadRequest("Thông tin môn học chưa hợp lệ"));
    }
    let row=sqlx::query("INSERT INTO study_subjects(user_id,name,color,target_hours) VALUES($1,$2,$3,$4) RETURNING id,name,color,target_hours,0::BIGINT AS focus_minutes").bind(u.id).bind(name).bind(i.color.unwrap_or("primary".into())).bind(i.target_hours.unwrap_or(20)).fetch_one(&s.db).await?;
    Ok((StatusCode::CREATED, Json(subject_json(&row)?)))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubjectPatch {
    name: Option<String>,
    color: Option<String>,
    target_hours: Option<i32>,
}
async fn update_subject(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
    Json(i): Json<SubjectPatch>,
) -> Result<Json<Value>, AppError> {
    if i.name
        .as_ref()
        .is_some_and(|v| v.trim().is_empty() || v.len() > 100)
        || i.target_hours.is_some_and(|v| !(1..=10000).contains(&v))
    {
        return Err(AppError::BadRequest("Thông tin môn học chưa hợp lệ"));
    }
    let row=sqlx::query("UPDATE study_subjects SET name=COALESCE($3,name),color=COALESCE($4,color),target_hours=COALESCE($5,target_hours) WHERE user_id=$1 AND id=$2 RETURNING id,name,color,target_hours,0::BIGINT AS focus_minutes").bind(u.id).bind(id).bind(i.name.map(|v|v.trim().to_owned())).bind(i.color).bind(i.target_hours).fetch_optional(&s.db).await?.ok_or(AppError::BadRequest("Không tìm thấy môn học"))?;
    Ok(Json(subject_json(&row)?))
}
async fn delete_subject(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let n = sqlx::query("DELETE FROM study_subjects WHERE user_id=$1 AND id=$2")
        .bind(u.id)
        .bind(id)
        .execute(&s.db)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::BadRequest("Không tìm thấy môn học"));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NoteQuery {
    q: Option<String>,
    tag: Option<String>,
    subject_id: Option<Uuid>,
}
async fn search_notes(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<NoteQuery>,
) -> Result<Json<Value>, AppError> {
    let rows=sqlx::query("SELECT n.id,n.date,n.title,n.content,n.tags,n.subject_id,COALESCE(s.name,'') AS subject_name,n.updated_at FROM study_notes n LEFT JOIN study_subjects s ON s.id=n.subject_id AND s.user_id=n.user_id WHERE n.user_id=$1 AND ($2::text IS NULL OR to_tsvector('simple',coalesce(n.title,'') || ' ' || coalesce(n.content,'')) @@ plainto_tsquery('simple',$2) OR n.title ILIKE '%' || $2 || '%' OR n.content ILIKE '%' || $2 || '%') AND ($3::text IS NULL OR n.tags @> jsonb_build_array($3::text)) AND ($4::uuid IS NULL OR n.subject_id=$4) ORDER BY n.date DESC LIMIT 100")
        .bind(u.id).bind(q.q.as_deref().filter(|x|!x.trim().is_empty())).bind(q.tag.as_deref().filter(|x|!x.trim().is_empty())).bind(q.subject_id).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"notes":rows.iter().map(note_json).collect::<Result<Vec<_>,_>>()?}),
    ))
}
fn note_json(r: &sqlx::postgres::PgRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id":r.try_get::<Uuid,_>("id")?,"date":r.try_get::<String,_>("date")?,"title":r.try_get::<String,_>("title")?,"content":r.try_get::<String,_>("content")?,"tags":r.try_get::<Value,_>("tags")?,"subjectId":r.try_get::<Option<Uuid>,_>("subject_id")?,"subjectName":r.try_get::<Option<String>,_>("subject_name").unwrap_or(None),"updatedAt":r.try_get::<Option<DateTime<Utc>>,_>("updated_at").unwrap_or(None)}),
    )
}
async fn get_note(
    State(s): State<AppState>,
    u: AuthUser,
    Path(date): Path<String>,
) -> Result<Json<Value>, AppError> {
    valid_date(&date)?;
    let r=sqlx::query("SELECT n.id,n.date,n.title,n.content,n.tags,n.subject_id,NULL::text AS subject_name,n.updated_at FROM study_notes n WHERE n.user_id=$1 AND n.date=$2").bind(u.id).bind(&date).fetch_optional(&s.db).await?;
    Ok(Json(r.map(|x| note_json(&x).unwrap()).unwrap_or(
        json!({"date":date,"title":"","content":"","tags":[],"subjectId":null}),
    )))
}
fn valid_date(date: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| AppError::BadRequest("Ngày phải có định dạng YYYY-MM-DD"))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NoteInput {
    title: String,
    content: String,
    tags: Option<Value>,
    subject_id: Option<Uuid>,
}
async fn put_note(
    State(s): State<AppState>,
    u: AuthUser,
    Path(date): Path<String>,
    Json(i): Json<NoteInput>,
) -> Result<Json<Value>, AppError> {
    valid_date(&date)?;
    if i.title.len() > 240 {
        return Err(AppError::BadRequest("Tiêu đề ghi chú quá dài"));
    }
    if i.subject_id.is_some() {
        let owned: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM study_subjects WHERE id=$1 AND user_id=$2)",
        )
        .bind(i.subject_id)
        .bind(u.id)
        .fetch_one(&s.db)
        .await?;
        if !owned {
            return Err(AppError::BadRequest("Không tìm thấy môn học"));
        }
    }
    let tags = i.tags.unwrap_or(json!([]));
    if !tags.is_array() {
        return Err(AppError::BadRequest("Nhãn ghi chú chưa hợp lệ"));
    }
    let r=sqlx::query("INSERT INTO study_notes(user_id,date,title,content,tags,subject_id) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(user_id,date) DO UPDATE SET title=EXCLUDED.title,content=EXCLUDED.content,tags=EXCLUDED.tags,subject_id=EXCLUDED.subject_id,updated_at=NOW() RETURNING id,date,title,content,tags,subject_id,NULL::text AS subject_name,updated_at").bind(u.id).bind(date).bind(i.title).bind(i.content).bind(tags).bind(i.subject_id).fetch_one(&s.db).await?;
    Ok(Json(note_json(&r)?))
}
async fn delete_note(
    State(s): State<AppState>,
    u: AuthUser,
    Path(date): Path<String>,
) -> Result<StatusCode, AppError> {
    valid_date(&date)?;
    sqlx::query("DELETE FROM study_notes WHERE user_id=$1 AND date=$2")
        .bind(u.id)
        .bind(date)
        .execute(&s.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlashQuery {
    subject_id: Option<Uuid>,
    tag: Option<String>,
    due_only: Option<bool>,
}
fn flashcard_json(r: &sqlx::postgres::PgRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id":r.try_get::<Uuid,_>("id")?,"subjectId":r.try_get::<Option<Uuid>,_>("subject_id")?,"front":r.try_get::<String,_>("front")?,"back":r.try_get::<String,_>("back")?,"tags":r.try_get::<Value,_>("tags")?,"easeFactor":r.try_get::<f32,_>("ease_factor")?,"intervalDays":r.try_get::<i32,_>("interval_days")?,"repetitions":r.try_get::<i32,_>("repetitions")?,"nextReviewAt":r.try_get::<DateTime<Utc>,_>("next_review_at")?}),
    )
}
async fn flashcards(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<FlashQuery>,
) -> Result<Json<Value>, AppError> {
    let rows=sqlx::query("SELECT id,subject_id,front,back,tags,ease_factor,interval_days,repetitions,next_review_at FROM flashcards WHERE user_id=$1 AND ($2::uuid IS NULL OR subject_id=$2) AND ($3::text IS NULL OR tags @> jsonb_build_array($3::text)) AND (NOT $4::bool OR next_review_at<=NOW()) ORDER BY next_review_at,created_at").bind(u.id).bind(q.subject_id).bind(q.tag.as_deref()).bind(q.due_only.unwrap_or(false)).fetch_all(&s.db).await?;
    let due:i64=sqlx::query_scalar("SELECT COUNT(*)::BIGINT FROM flashcards WHERE user_id=$1 AND next_review_at<=NOW() AND ($2::uuid IS NULL OR subject_id=$2) AND ($3::text IS NULL OR tags @> jsonb_build_array($3::text))").bind(u.id).bind(q.subject_id).bind(q.tag.as_deref()).fetch_one(&s.db).await?;
    Ok(Json(
        json!({"flashcards":rows.iter().map(flashcard_json).collect::<Result<Vec<_>,_>>()?,"dueCount":due}),
    ))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlashInput {
    front: String,
    back: String,
    subject_id: Option<Uuid>,
    tags: Option<Value>,
}
async fn create_flashcard(
    State(s): State<AppState>,
    u: AuthUser,
    Json(i): Json<FlashInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    if i.front.trim().is_empty() || i.back.trim().is_empty() {
        return Err(AppError::BadRequest("Hai mặt thẻ không được để trống"));
    }
    if i.subject_id.is_some() {
        let ok: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM study_subjects WHERE id=$1 AND user_id=$2)",
        )
        .bind(i.subject_id)
        .bind(u.id)
        .fetch_one(&s.db)
        .await?;
        if !ok {
            return Err(AppError::BadRequest("Không tìm thấy môn học"));
        }
    }
    let tags = i.tags.unwrap_or(json!([]));
    let r=sqlx::query("INSERT INTO flashcards(user_id,subject_id,front,back,tags) VALUES($1,$2,$3,$4,$5) RETURNING id,subject_id,front,back,tags,ease_factor,interval_days,repetitions,next_review_at").bind(u.id).bind(i.subject_id).bind(i.front.trim()).bind(i.back.trim()).bind(tags).fetch_one(&s.db).await?;
    Ok((StatusCode::CREATED, Json(flashcard_json(&r)?)))
}
#[derive(Deserialize)]
struct DeleteFlashQuery {
    id: Option<Uuid>,
}
async fn delete_flashcard(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<DeleteFlashQuery>,
) -> Result<StatusCode, AppError> {
    let id = q.id.ok_or(AppError::BadRequest("Thiếu mã thẻ"))?;
    let n = sqlx::query("DELETE FROM flashcards WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(u.id)
        .execute(&s.db)
        .await?
        .rows_affected();
    if n == 0 {
        return Err(AppError::BadRequest("Không tìm thấy thẻ ghi nhớ"));
    }
    Ok(StatusCode::NO_CONTENT)
}
#[derive(Deserialize)]
struct ReviewInput {
    quality: u8,
}
async fn review_flashcard(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
    Json(i): Json<ReviewInput>,
) -> Result<Json<Value>, AppError> {
    if i.quality > 5 {
        return Err(AppError::BadRequest("Mức độ ghi nhớ phải từ 0 đến 5"));
    }
    let row=sqlx::query("SELECT ease_factor,interval_days,repetitions,next_review_at FROM flashcards WHERE id=$1 AND user_id=$2").bind(id).bind(u.id).fetch_optional(&s.db).await?.ok_or(AppError::BadRequest("Không tìm thấy thẻ ghi nhớ"))?;
    let old = CardSchedule {
        ease_factor: row.try_get("ease_factor")?,
        interval_days: row.try_get::<i32, _>("interval_days")?.max(0) as u32,
        repetitions: row.try_get::<i32, _>("repetitions")?.max(0) as u32,
        next_review_at: row.try_get("next_review_at")?,
    };
    let next = sm2::review(&old, i.quality, Utc::now());
    let r=sqlx::query("UPDATE flashcards SET ease_factor=$3,interval_days=$4,repetitions=$5,next_review_at=$6 WHERE id=$1 AND user_id=$2 RETURNING id,subject_id,front,back,tags,ease_factor,interval_days,repetitions,next_review_at").bind(id).bind(u.id).bind(next.ease_factor).bind(next.interval_days as i32).bind(next.repetitions as i32).bind(next.next_review_at).fetch_one(&s.db).await?;
    Ok(Json(flashcard_json(&r)?))
}

#[derive(Deserialize)]
struct GoalQuery {
    date: Option<String>,
}
async fn goals(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<GoalQuery>,
) -> Result<Json<Value>, AppError> {
    let date = q.date.unwrap_or_else(|| {
        (Utc::now() + Duration::hours(7))
            .format("%Y-%m-%d")
            .to_string()
    });
    valid_date(&date)?;
    let rows=sqlx::query("SELECT id,date,title,is_done,sort_order FROM study_micro_goals WHERE user_id=$1 AND date=$2 ORDER BY sort_order,id").bind(u.id).bind(date).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"goals":rows.iter().map(goal_json).collect::<Result<Vec<_>,_>>()?}),
    ))
}
fn goal_json(r: &sqlx::postgres::PgRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id":r.try_get::<Uuid,_>("id")?,"date":r.try_get::<String,_>("date")?,"title":r.try_get::<String,_>("title")?,"isDone":r.try_get::<bool,_>("is_done")?,"sortOrder":r.try_get::<i32,_>("sort_order")?}),
    )
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoalInput {
    date: Option<String>,
    title: String,
    is_done: Option<bool>,
    sort_order: Option<i32>,
}
async fn create_goal(
    State(s): State<AppState>,
    u: AuthUser,
    Json(i): Json<GoalInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let date = i.date.unwrap_or_else(|| {
        (Utc::now() + Duration::hours(7))
            .format("%Y-%m-%d")
            .to_string()
    });
    valid_date(&date)?;
    if i.title.trim().is_empty() || i.title.trim().len() > 200 {
        return Err(AppError::BadRequest("Mục tiêu phiên chưa hợp lệ"));
    }
    let r=sqlx::query("INSERT INTO study_micro_goals(user_id,date,title,is_done,sort_order) VALUES($1,$2,$3,$4,$5) RETURNING id,date,title,is_done,sort_order").bind(u.id).bind(date).bind(i.title.trim()).bind(i.is_done.unwrap_or(false)).bind(i.sort_order.unwrap_or(0)).fetch_one(&s.db).await?;
    Ok((StatusCode::CREATED, Json(goal_json(&r)?)))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoalPatch {
    title: Option<String>,
    is_done: Option<bool>,
    sort_order: Option<i32>,
}
async fn update_goal(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
    Json(i): Json<GoalPatch>,
) -> Result<Json<Value>, AppError> {
    if i.title
        .as_ref()
        .is_some_and(|title| title.trim().is_empty() || title.trim().len() > 200)
    {
        return Err(AppError::BadRequest("Mục tiêu phiên chưa hợp lệ"));
    }
    let r=sqlx::query("UPDATE study_micro_goals SET title=COALESCE($3,title),is_done=COALESCE($4,is_done),sort_order=COALESCE($5,sort_order) WHERE id=$1 AND user_id=$2 RETURNING id,date,title,is_done,sort_order").bind(id).bind(u.id).bind(i.title.map(|v|v.trim().to_owned())).bind(i.is_done).bind(i.sort_order).fetch_optional(&s.db).await?.ok_or(AppError::BadRequest("Không tìm thấy mục tiêu phiên"))?;
    Ok(Json(goal_json(&r)?))
}
async fn delete_goal(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    sqlx::query("DELETE FROM study_micro_goals WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(u.id)
        .execute(&s.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct StatsQuery {
    days: Option<u32>,
}
async fn pomodoro_stats(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<StatsQuery>,
) -> Result<Json<Value>, AppError> {
    let days = q.days.unwrap_or(7).clamp(1, 90);
    let today = (Utc::now() + Duration::hours(7)).date_naive();
    let start = today - Duration::days(days as i64 - 1);
    let rows=sqlx::query("SELECT date,COALESCE(SUM(duration_minutes),0)::BIGINT AS minutes FROM pomodoro_sessions WHERE user_id=$1 AND mode='focus' AND date >= $2 AND date <= $3 GROUP BY date").bind(u.id).bind(start.format("%Y-%m-%d").to_string()).bind(today.format("%Y-%m-%d").to_string()).fetch_all(&s.db).await?;
    let values: std::collections::HashMap<String, i64> = rows
        .iter()
        .map(|r| Ok((r.try_get("date")?, r.try_get("minutes")?)))
        .collect::<Result<_, sqlx::Error>>()?;
    let mut daily = Vec::new();
    let mut date = start;
    while date <= today {
        let key = date.format("%Y-%m-%d").to_string();
        daily.push(json!({"date":key,"focusMinutes":values.get(&key).copied().unwrap_or(0)}));
        date += Duration::days(1);
    }
    let all=sqlx::query("SELECT DISTINCT date FROM pomodoro_sessions WHERE user_id=$1 AND mode='focus' AND date <= $2 ORDER BY date DESC").bind(u.id).bind(today.format("%Y-%m-%d").to_string()).fetch_all(&s.db).await?;
    let dates: std::collections::HashSet<String> = all
        .iter()
        .map(|r| r.try_get("date"))
        .collect::<Result<_, sqlx::Error>>()?;
    let mut streak = 0;
    let anchor = today.format("%Y-%m-%d").to_string();
    let yesterday = (today - Duration::days(1)).format("%Y-%m-%d").to_string();
    let mut cursor = if dates.contains(&anchor) {
        today
    } else if dates.contains(&yesterday) {
        today - Duration::days(1)
    } else {
        today + Duration::days(1)
    };
    while dates.contains(&cursor.format("%Y-%m-%d").to_string()) {
        streak += 1;
        cursor -= Duration::days(1);
    }
    Ok(Json(
        json!({"days":daily,"studyStreak":streak,"totalFocusMinutes":daily.iter().map(|d|d["focusMinutes"].as_i64().unwrap_or(0)).sum::<i64>()}),
    ))
}
