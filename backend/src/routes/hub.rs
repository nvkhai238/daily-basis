use crate::{auth::AuthUser, domain::lunar, error::AppError, state::AppState};
use axum::{
    extract::{Path, Query, State},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{NaiveDate, Timelike, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/today", get(today))
        .route("/tasks", get(tasks).post(create_task))
        .route("/tasks/{id}", patch(update_task).delete(delete_task))
        .route("/habits", get(habits).post(create_habit))
        .route("/habits/{id}", patch(update_habit).delete(delete_habit))
        .route("/habits/{id}/toggle", post(toggle_habit))
        .route("/wellness", get(get_wellness).put(put_wellness))
        .route("/expenses", post(create_expense))
        .route("/notes/{date}", get(get_note).put(put_note))
        .route("/pomodoro", get(get_pomodoro).post(create_pomodoro))
        .route("/lunar", get(get_lunar))
}
#[derive(Deserialize)]
struct DateQuery {
    date: Option<String>,
}
fn requested_date(date: Option<String>) -> Result<NaiveDate, AppError> {
    let value = date.unwrap_or_else(|| {
        (Utc::now() + chrono::Duration::hours(7))
            .format("%Y-%m-%d")
            .to_string()
    });
    NaiveDate::parse_from_str(&value, "%Y-%m-%d")
        .map_err(|_| AppError::BadRequest("Ngày phải có định dạng YYYY-MM-DD"))
}
fn date_str(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

async fn today(
    State(s): State<AppState>,
    user: AuthUser,
    Query(q): Query<DateQuery>,
) -> Result<Json<Value>, AppError> {
    let d = requested_date(q.date)?;
    let ds = date_str(d);
    let u=sqlx::query("SELECT id,email,display_name,avatar_initial,daily_expense_limit,daily_pomodoro_target FROM users WHERE id=$1").bind(user.id).fetch_one(&s.db).await?;
    let task_rows=sqlx::query("SELECT id,date,start_time,end_time,title,category,priority,status,recurrence,sort_order FROM schedule_tasks WHERE user_id=$1 AND date=$2 ORDER BY start_time,sort_order").bind(user.id).bind(&ds).fetch_all(&s.db).await?;
    let habit_rows=sqlx::query("SELECT h.id,h.name,h.icon,h.target_days_per_week,EXISTS(SELECT 1 FROM habit_logs l WHERE l.habit_id=h.id AND l.user_id=$1 AND l.date=$2 AND l.completed) completed FROM habits h WHERE h.user_id=$1 AND NOT h.is_archived ORDER BY h.created_at").bind(user.id).bind(&ds).fetch_all(&s.db).await?;
    let streak_start = date_str(d - chrono::Duration::days(365));
    let logs=sqlx::query("SELECT habit_id,date FROM habit_logs WHERE user_id=$1 AND completed AND date >= $2 AND date <= $3")
     .bind(user.id).bind(streak_start).bind(&ds).fetch_all(&s.db).await?;
    let mut completed_dates: std::collections::HashMap<Uuid, std::collections::HashSet<String>> =
        std::collections::HashMap::new();
    for log in logs {
        completed_dates
            .entry(log.try_get("habit_id")?)
            .or_default()
            .insert(log.try_get("date")?);
    }
    let mut hab = Vec::new();
    for r in habit_rows {
        let id: Uuid = r.try_get("id")?;
        let dates = completed_dates.get(&id);
        let mut streak = 0;
        for offset in 0..366 {
            let check = date_str(d - chrono::Duration::days(offset));
            if dates.is_some_and(|days| days.contains(&check)) {
                streak += 1
            } else {
                break;
            }
        }
        hab.push(json!({"id":id,"name":r.try_get::<String,_>("name")?,"icon":r.try_get::<String,_>("icon")?,"targetDaysPerWeek":r.try_get::<i32,_>("target_days_per_week")?,"completed":r.try_get::<bool,_>("completed")?,"currentStreak":streak}));
    }
    let wellness=sqlx::query("SELECT mood,energy_level,water_glasses,sleep_hours,reflection FROM daily_wellness WHERE user_id=$1 AND date=$2").bind(user.id).bind(&ds).fetch_optional(&s.db).await?;
    let note=sqlx::query("SELECT id,date,title,content,tags,subject_id FROM study_notes WHERE user_id=$1 AND date=$2").bind(user.id).bind(&ds).fetch_optional(&s.db).await?;
    let wallets=sqlx::query("SELECT id,name,type,balance,icon,is_default FROM wallets WHERE user_id=$1 ORDER BY is_default DESC,created_at").bind(user.id).fetch_all(&s.db).await?;
    let expenses=sqlx::query("SELECT id,wallet_id,time,description,amount,category FROM transactions WHERE user_id=$1 AND date=$2 AND type='expense' ORDER BY time DESC,created_at DESC").bind(user.id).bind(&ds).fetch_all(&s.db).await?;
    let total:i64=sqlx::query_scalar("SELECT COALESCE(SUM(amount),0)::BIGINT FROM transactions WHERE user_id=$1 AND date=$2 AND type='expense'").bind(user.id).bind(&ds).fetch_one(&s.db).await?;
    let sessions=sqlx::query("SELECT id,task_id,mode,duration_minutes,tag,completed_at FROM pomodoro_sessions WHERE user_id=$1 AND date=$2 ORDER BY completed_at DESC").bind(user.id).bind(&ds).fetch_all(&s.db).await?;
    let almanac = lunar::almanac(d);
    let events=sqlx::query("SELECT id,title,lunar_day,lunar_month,note FROM lunar_events WHERE user_id=$1 AND lunar_day=$2 AND (lunar_month=$3 OR lunar_month IS NULL)").bind(user.id).bind(almanac.lunar.day).bind(almanac.lunar.month).fetch_all(&s.db).await?;
    let task_json:Vec<Value>=task_rows.iter().map(|r|json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"date":r.try_get::<String,_>("date").unwrap(),"startTime":r.try_get::<String,_>("start_time").unwrap(),"endTime":r.try_get::<Option<String>,_>("end_time").unwrap(),"title":r.try_get::<String,_>("title").unwrap(),"category":r.try_get::<String,_>("category").unwrap(),"priority":r.try_get::<String,_>("priority").unwrap(),"status":r.try_get::<String,_>("status").unwrap(),"recurrence":r.try_get::<String,_>("recurrence").unwrap(),"sortOrder":r.try_get::<i32,_>("sort_order").unwrap()})).collect();
    let maprows = |rows: Vec<sqlx::postgres::PgRow>, kind: &str| -> Vec<Value> {
        rows.iter().map(|r| if kind=="wallet" {json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"name":r.try_get::<String,_>("name").unwrap(),"type":r.try_get::<String,_>("type").unwrap(),"balance":r.try_get::<i64,_>("balance").unwrap(),"icon":r.try_get::<Option<String>,_>("icon").unwrap(),"isDefault":r.try_get::<bool,_>("is_default").unwrap()})}else{json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"walletId":r.try_get::<Option<Uuid>,_>("wallet_id").unwrap(),"time":r.try_get::<String,_>("time").unwrap(),"description":r.try_get::<String,_>("description").unwrap(),"amount":r.try_get::<i64,_>("amount").unwrap(),"category":r.try_get::<String,_>("category").unwrap()})}).collect()
    };
    let wellness=wellness.map(|r|json!({"mood":r.try_get::<String,_>("mood").unwrap(),"energyLevel":r.try_get::<Option<i32>,_>("energy_level").unwrap(),"waterGlasses":r.try_get::<i32,_>("water_glasses").unwrap(),"sleepHours":r.try_get::<Option<f32>,_>("sleep_hours").unwrap(),"reflection":r.try_get::<Option<String>,_>("reflection").unwrap()}));
    let note=note.map(|r|json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"date":r.try_get::<String,_>("date").unwrap(),"title":r.try_get::<String,_>("title").unwrap(),"content":r.try_get::<String,_>("content").unwrap(),"tags":r.try_get::<Value,_>("tags").unwrap(),"subjectId":r.try_get::<Option<Uuid>,_>("subject_id").unwrap()}));
    let sessions:Vec<Value>=sessions.iter().map(|r|json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"taskId":r.try_get::<Option<Uuid>,_>("task_id").unwrap(),"mode":r.try_get::<String,_>("mode").unwrap(),"durationMinutes":r.try_get::<i32,_>("duration_minutes").unwrap(),"tag":r.try_get::<Option<String>,_>("tag").unwrap(),"completedAt":r.try_get::<Option<chrono::DateTime<chrono::Utc>>,_>("completed_at").unwrap()})).collect();
    Ok(Json(
        json!({"user":{"id":u.try_get::<Uuid,_>("id")?,"email":u.try_get::<String,_>("email")?,"displayName":u.try_get::<String,_>("display_name")?,"avatarInitial":u.try_get::<String,_>("avatar_initial")?},"date":ds,"lunar":{"day":almanac.lunar.day,"month":almanac.lunar.month,"year":almanac.lunar.year,"isLeapMonth":almanac.lunar.is_leap_month,"canChiDay":almanac.can_chi_day,"canChiMonth":almanac.can_chi_month,"canChiYear":almanac.can_chi_year,"isHoangDao":almanac.is_hoang_dao,"hoangDaoHours":almanac.hoang_dao_hours,"solarTerm":almanac.solar_term,"shouldDo":almanac.should_do,"avoid":almanac.avoid},"lunarEvents":events.iter().map(|r|json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"title":r.try_get::<String,_>("title").unwrap(),"lunarDay":r.try_get::<i32,_>("lunar_day").unwrap(),"lunarMonth":r.try_get::<Option<i32>,_>("lunar_month").unwrap(),"note":r.try_get::<Option<String>,_>("note").unwrap()})).collect::<Vec<_>>(),"tasks":task_json,"habits":hab,"wellness":wellness,"note":note,"wallets":maprows(wallets,"wallet"),"expenses":maprows(expenses,"expense"),"dailyExpenseTotal":total,"dailyExpenseLimit":u.try_get::<i64,_>("daily_expense_limit")?,"pomodoroStats":{"completedSessions":sessions.iter().filter(|x|x["mode"]=="focus").count(),"focusMinutes":sessions.iter().filter(|x|x["mode"]=="focus").map(|x|x["durationMinutes"].as_i64().unwrap_or(0)).sum::<i64>(),"target":u.try_get::<i32,_>("daily_pomodoro_target")?,"sessions":sessions}}),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TaskInput {
    date: Option<String>,
    start_time: String,
    end_time: Option<String>,
    title: String,
    category: Option<String>,
    priority: Option<String>,
    status: Option<String>,
    recurrence: Option<String>,
    sort_order: Option<i32>,
}
async fn tasks(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<DateQuery>,
) -> Result<Json<Value>, AppError> {
    let has_date = q.date.is_some();
    let d = date_str(requested_date(q.date)?);
    let rows=sqlx::query("SELECT id,date,start_time,end_time,title,category,priority,status,recurrence,sort_order FROM schedule_tasks WHERE user_id=$1 AND ($2::bool=false OR date=$3) ORDER BY date,start_time").bind(u.id).bind(has_date).bind(d).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"tasks":rows.iter().map(|r|json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"date":r.try_get::<String,_>("date").unwrap(),"startTime":r.try_get::<String,_>("start_time").unwrap(),"endTime":r.try_get::<Option<String>,_>("end_time").unwrap(),"title":r.try_get::<String,_>("title").unwrap(),"category":r.try_get::<String,_>("category").unwrap(),"priority":r.try_get::<String,_>("priority").unwrap(),"status":r.try_get::<String,_>("status").unwrap(),"recurrence":r.try_get::<String,_>("recurrence").unwrap(),"sortOrder":r.try_get::<i32,_>("sort_order").unwrap()})).collect::<Vec<_>>()}),
    ))
}
async fn create_task(
    State(s): State<AppState>,
    u: AuthUser,
    Json(i): Json<TaskInput>,
) -> Result<(axum::http::StatusCode, Json<Value>), AppError> {
    let d = date_str(requested_date(i.date)?);
    if i.title.trim().is_empty() {
        return Err(AppError::BadRequest("Tên công việc không được để trống"));
    }
    let id:Uuid=sqlx::query_scalar("INSERT INTO schedule_tasks(user_id,date,start_time,end_time,title,category,priority,status,recurrence,sort_order) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING id").bind(u.id).bind(d).bind(i.start_time).bind(i.end_time).bind(i.title.trim()).bind(i.category.unwrap_or("Học tập".into())).bind(i.priority.unwrap_or("medium".into())).bind(i.status.unwrap_or("todo".into())).bind(i.recurrence.unwrap_or("none".into())).bind(i.sort_order.unwrap_or(0)).fetch_one(&s.db).await?;
    Ok((axum::http::StatusCode::CREATED, Json(json!({"id":id}))))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TaskPatch {
    title: Option<String>,
    start_time: Option<String>,
    end_time: Option<String>,
    category: Option<String>,
    priority: Option<String>,
    status: Option<String>,
    sort_order: Option<i32>,
}
async fn update_task(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
    Json(i): Json<TaskPatch>,
) -> Result<Json<Value>, AppError> {
    let n=sqlx::query("UPDATE schedule_tasks SET title=COALESCE($3,title),start_time=COALESCE($4,start_time),end_time=COALESCE($5,end_time),category=COALESCE($6,category),priority=COALESCE($7,priority),status=COALESCE($8,status),sort_order=COALESCE($9,sort_order) WHERE user_id=$1 AND id=$2").bind(u.id).bind(id).bind(i.title).bind(i.start_time).bind(i.end_time).bind(i.category).bind(i.priority).bind(i.status).bind(i.sort_order).execute(&s.db).await?.rows_affected();
    if n == 0 {
        return Err(AppError::BadRequest("Không tìm thấy công việc"));
    }
    Ok(Json(json!({"updated":true})))
}
async fn delete_task(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    sqlx::query("DELETE FROM schedule_tasks WHERE user_id=$1 AND id=$2")
        .bind(u.id)
        .bind(id)
        .execute(&s.db)
        .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HabitInput {
    name: String,
    icon: Option<String>,
    target_days_per_week: Option<i32>,
}
async fn habits(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<DateQuery>,
) -> Result<Json<Value>, AppError> {
    let d = date_str(requested_date(q.date)?);
    let rows=sqlx::query("SELECT h.id,h.name,h.icon,h.target_days_per_week,EXISTS(SELECT 1 FROM habit_logs l WHERE l.habit_id=h.id AND l.user_id=$1 AND l.date=$2 AND completed) completed FROM habits h WHERE h.user_id=$1 AND NOT h.is_archived ORDER BY h.created_at").bind(u.id).bind(d).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"habits":rows.iter().map(|r|json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"name":r.try_get::<String,_>("name").unwrap(),"icon":r.try_get::<String,_>("icon").unwrap(),"targetDaysPerWeek":r.try_get::<i32,_>("target_days_per_week").unwrap(),"completed":r.try_get::<bool,_>("completed").unwrap()})).collect::<Vec<_>>()}),
    ))
}
async fn create_habit(
    State(s): State<AppState>,
    u: AuthUser,
    Json(i): Json<HabitInput>,
) -> Result<(axum::http::StatusCode, Json<Value>), AppError> {
    if i.name.trim().is_empty() {
        return Err(AppError::BadRequest("Tên thói quen không được để trống"));
    }
    let id:Uuid=sqlx::query_scalar("INSERT INTO habits(user_id,name,icon,target_days_per_week) VALUES($1,$2,$3,$4) RETURNING id").bind(u.id).bind(i.name.trim()).bind(i.icon.unwrap_or("check_circle".into())).bind(i.target_days_per_week.unwrap_or(7).clamp(1,7)).fetch_one(&s.db).await?;
    Ok((axum::http::StatusCode::CREATED, Json(json!({"id":id}))))
}
async fn update_habit(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
    Json(i): Json<HabitInput>,
) -> Result<Json<Value>, AppError> {
    let n=sqlx::query("UPDATE habits SET name=COALESCE($3,name),icon=COALESCE($4,icon),target_days_per_week=COALESCE($5,target_days_per_week) WHERE user_id=$1 AND id=$2").bind(u.id).bind(id).bind(i.name).bind(i.icon).bind(i.target_days_per_week.map(|x|x.clamp(1,7))).execute(&s.db).await?.rows_affected();
    if n == 0 {
        return Err(AppError::BadRequest("Không tìm thấy thói quen"));
    }
    Ok(Json(json!({"updated":true})))
}
async fn delete_habit(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    sqlx::query("DELETE FROM habits WHERE user_id=$1 AND id=$2")
        .bind(u.id)
        .bind(id)
        .execute(&s.db)
        .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
async fn toggle_habit(
    State(s): State<AppState>,
    u: AuthUser,
    Path(id): Path<Uuid>,
    Query(q): Query<DateQuery>,
) -> Result<Json<Value>, AppError> {
    let d = date_str(requested_date(q.date)?);
    let done:bool=sqlx::query_scalar("INSERT INTO habit_logs(user_id,habit_id,date,completed) SELECT $1,id,$3,TRUE FROM habits WHERE user_id=$1 AND id=$2 ON CONFLICT(habit_id,date) DO UPDATE SET completed=NOT habit_logs.completed RETURNING completed").bind(u.id).bind(id).bind(d).fetch_optional(&s.db).await?.ok_or(AppError::BadRequest("Không tìm thấy thói quen"))?;
    Ok(Json(json!({"completed":done})))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WellnessInput {
    date: Option<String>,
    mood: String,
    energy_level: Option<i32>,
    water_glasses: Option<i32>,
    sleep_hours: Option<f32>,
    reflection: Option<String>,
}
async fn get_wellness(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<DateQuery>,
) -> Result<Json<Value>, AppError> {
    let d = date_str(requested_date(q.date)?);
    let r=sqlx::query("SELECT mood,energy_level,water_glasses,sleep_hours,reflection FROM daily_wellness WHERE user_id=$1 AND date=$2").bind(u.id).bind(d).fetch_optional(&s.db).await?;
    Ok(Json(r.map(|x|json!({"mood":x.try_get::<String,_>("mood").unwrap(),"energyLevel":x.try_get::<Option<i32>,_>("energy_level").unwrap(),"waterGlasses":x.try_get::<i32,_>("water_glasses").unwrap(),"sleepHours":x.try_get::<Option<f32>,_>("sleep_hours").unwrap(),"reflection":x.try_get::<Option<String>,_>("reflection").unwrap()})).unwrap_or(json!({"mood":"","waterGlasses":0}))))
}
async fn put_wellness(
    State(s): State<AppState>,
    u: AuthUser,
    Json(i): Json<WellnessInput>,
) -> Result<Json<Value>, AppError> {
    let d = date_str(requested_date(i.date)?);
    if i.mood.len() > 20 {
        return Err(AppError::BadRequest("Tâm trạng không hợp lệ"));
    }
    sqlx::query("INSERT INTO daily_wellness(user_id,date,mood,energy_level,water_glasses,sleep_hours,reflection) VALUES($1,$2,$3,$4,$5,$6,$7) ON CONFLICT(user_id,date) DO UPDATE SET mood=EXCLUDED.mood,energy_level=EXCLUDED.energy_level,water_glasses=EXCLUDED.water_glasses,sleep_hours=EXCLUDED.sleep_hours,reflection=EXCLUDED.reflection").bind(u.id).bind(d).bind(i.mood).bind(i.energy_level).bind(i.water_glasses.unwrap_or(0).max(0)).bind(i.sleep_hours).bind(i.reflection).execute(&s.db).await?;
    Ok(Json(json!({"saved":true})))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExpenseInput {
    wallet_id: Uuid,
    description: String,
    amount: i64,
    category: String,
    date: Option<String>,
    time: Option<String>,
    note: Option<String>,
}
async fn create_expense(
    State(s): State<AppState>,
    u: AuthUser,
    Json(i): Json<ExpenseInput>,
) -> Result<(axum::http::StatusCode, Json<Value>), AppError> {
    if i.amount <= 0 || i.description.trim().is_empty() {
        return Err(AppError::BadRequest(
            "Mô tả không được trống và số tiền phải lớn hơn 0",
        ));
    }
    let d = date_str(requested_date(i.date)?);
    let time = i.time.unwrap_or_else(|| {
        let now = Utc::now() + chrono::Duration::hours(7);
        format!("{:02}:{:02}", now.hour(), now.minute())
    });
    let mut tx = s.db.begin().await?;
    let wallet = sqlx::query("SELECT id FROM wallets WHERE id=$1 AND user_id=$2 FOR UPDATE")
        .bind(i.wallet_id)
        .bind(u.id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::BadRequest("Không tìm thấy ví"))?;
    let _ = wallet;
    let id:Uuid=sqlx::query_scalar("INSERT INTO transactions(user_id,wallet_id,type,date,time,description,amount,category,note) VALUES($1,$2,'expense',$3,$4,$5,$6,$7,$8) RETURNING id").bind(u.id).bind(i.wallet_id).bind(d).bind(time).bind(i.description.trim()).bind(i.amount).bind(i.category).bind(i.note).fetch_one(&mut *tx).await?;
    sqlx::query("UPDATE wallets SET balance=balance-$3 WHERE id=$1 AND user_id=$2")
        .bind(i.wallet_id)
        .bind(u.id)
        .bind(i.amount)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((axum::http::StatusCode::CREATED, Json(json!({"id":id}))))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NoteInput {
    title: String,
    content: String,
    tags: Option<Value>,
    subject_id: Option<Uuid>,
}
async fn get_note(
    State(s): State<AppState>,
    u: AuthUser,
    Path(date): Path<String>,
) -> Result<Json<Value>, AppError> {
    let d = date_str(requested_date(Some(date))?);
    let r=sqlx::query("SELECT id,date,title,content,tags,subject_id FROM study_notes WHERE user_id=$1 AND date=$2").bind(u.id).bind(&d).fetch_optional(&s.db).await?;
    Ok(Json(r.map(|x|json!({"id":x.try_get::<Uuid,_>("id").unwrap(),"date":x.try_get::<String,_>("date").unwrap(),"title":x.try_get::<String,_>("title").unwrap(),"content":x.try_get::<String,_>("content").unwrap(),"tags":x.try_get::<Value,_>("tags").unwrap(),"subjectId":x.try_get::<Option<Uuid>,_>("subject_id").unwrap()})).unwrap_or(json!({"date":d,"title":"","content":"","tags":[]}))))
}
async fn put_note(
    State(s): State<AppState>,
    u: AuthUser,
    Path(date): Path<String>,
    Json(i): Json<NoteInput>,
) -> Result<Json<Value>, AppError> {
    let d = date_str(requested_date(Some(date))?);
    let tags = i.tags.unwrap_or(json!([]));
    let id:Uuid=sqlx::query_scalar("INSERT INTO study_notes(user_id,date,title,content,tags,subject_id) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(user_id,date) DO UPDATE SET title=EXCLUDED.title,content=EXCLUDED.content,tags=EXCLUDED.tags,subject_id=EXCLUDED.subject_id,updated_at=NOW() RETURNING id").bind(u.id).bind(d).bind(i.title).bind(i.content).bind(tags).bind(i.subject_id).fetch_one(&s.db).await?;
    Ok(Json(json!({"id":id,"saved":true})))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PomodoroInput {
    task_id: Option<Uuid>,
    subject_id: Option<Uuid>,
    date: Option<String>,
    mode: String,
    duration_minutes: i32,
    tag: Option<String>,
}
async fn get_pomodoro(
    State(s): State<AppState>,
    u: AuthUser,
    Query(q): Query<DateQuery>,
) -> Result<Json<Value>, AppError> {
    let d = date_str(requested_date(q.date)?);
    let rows=sqlx::query("SELECT id,task_id,subject_id,date,mode,duration_minutes,tag,completed_at FROM pomodoro_sessions WHERE user_id=$1 AND date=$2 ORDER BY completed_at DESC").bind(u.id).bind(d).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"sessions":rows.iter().map(|r|json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"taskId":r.try_get::<Option<Uuid>,_>("task_id").unwrap(),"subjectId":r.try_get::<Option<Uuid>,_>("subject_id").unwrap(),"date":r.try_get::<String,_>("date").unwrap(),"mode":r.try_get::<String,_>("mode").unwrap(),"durationMinutes":r.try_get::<i32,_>("duration_minutes").unwrap(),"tag":r.try_get::<Option<String>,_>("tag").unwrap(),"completedAt":r.try_get::<Option<chrono::DateTime<chrono::Utc>>,_>("completed_at").unwrap()})).collect::<Vec<_>>()}),
    ))
}
async fn create_pomodoro(
    State(s): State<AppState>,
    u: AuthUser,
    Json(i): Json<PomodoroInput>,
) -> Result<(axum::http::StatusCode, Json<Value>), AppError> {
    if !["focus", "shortBreak", "longBreak"].contains(&i.mode.as_str())
        || i.duration_minutes < 1
        || i.duration_minutes > 240
    {
        return Err(AppError::BadRequest("Phiên tập trung không hợp lệ"));
    }
    let d = date_str(requested_date(i.date)?);
    if let Some(task_id) = i.task_id {
        let owns_task: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM schedule_tasks WHERE id=$1 AND user_id=$2)",
        )
        .bind(task_id)
        .bind(u.id)
        .fetch_one(&s.db)
        .await?;
        if !owns_task {
            return Err(AppError::BadRequest("Không tìm thấy công việc đã chọn"));
        }
    }
    if let Some(subject_id) = i.subject_id {
        let owns_subject: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM study_subjects WHERE id=$1 AND user_id=$2)",
        )
        .bind(subject_id)
        .bind(u.id)
        .fetch_one(&s.db)
        .await?;
        if !owns_subject {
            return Err(AppError::BadRequest("Không tìm thấy môn học đã chọn"));
        }
    }
    let id:Uuid=sqlx::query_scalar("INSERT INTO pomodoro_sessions(user_id,task_id,subject_id,date,mode,duration_minutes,tag,completed_at) VALUES($1,$2,$3,$4,$5,$6,$7,NOW()) RETURNING id").bind(u.id).bind(i.task_id).bind(i.subject_id).bind(d).bind(i.mode).bind(i.duration_minutes).bind(i.tag).fetch_one(&s.db).await?;
    Ok((axum::http::StatusCode::CREATED, Json(json!({"id":id}))))
}
async fn get_lunar(_user: AuthUser, Query(q): Query<DateQuery>) -> Result<Json<Value>, AppError> {
    let d = requested_date(q.date)?;
    let a = lunar::almanac(d);
    Ok(Json(
        json!({"date":date_str(d),"lunar":{"day":a.lunar.day,"month":a.lunar.month,"year":a.lunar.year,"isLeapMonth":a.lunar.is_leap_month},"canChiDay":a.can_chi_day,"canChiMonth":a.can_chi_month,"canChiYear":a.can_chi_year,"isHoangDao":a.is_hoang_dao,"hoangDaoHours":a.hoang_dao_hours,"solarTerm":a.solar_term,"shouldDo":a.should_do,"avoid":a.avoid}),
    ))
}
