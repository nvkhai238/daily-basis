use crate::{
    auth::AuthUser, domain::lunar, error::AppError, services::schedule::extend_series,
    state::AppState,
};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use chrono::{Datelike, Duration, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new().route("/lunar", get(month)).route(
        "/lunar/events",
        get(events).post(create_event).delete(delete_event),
    )
}

#[derive(Deserialize)]
struct LunarQuery {
    year: Option<i32>,
    month: Option<u32>,
    date: Option<String>,
}

fn almanac_json(date: NaiveDate, events: &[Value]) -> Value {
    let day = lunar::almanac(date);
    json!({
        "date": date.format("%Y-%m-%d").to_string(),
        "solarDay": date.day(), "solarMonth": date.month(), "solarYear": date.year(),
        "lunar": {"day": day.lunar.day, "month": day.lunar.month, "year": day.lunar.year, "isLeapMonth": day.lunar.is_leap_month},
        "canChiDay": day.can_chi_day, "canChiMonth": day.can_chi_month, "canChiYear": day.can_chi_year,
        "isHoangDao": day.is_hoang_dao, "hoangDaoHours": day.hoang_dao_hours,
        "solarTerm": day.solar_term, "shouldDo": day.should_do, "avoid": day.avoid,
        "lunarEvents": events,
    })
}

pub(crate) fn event_matches(
    lunar_day: i32,
    lunar_month: i32,
    event_day: i32,
    event_month: Option<i32>,
) -> bool {
    lunar_day == event_day && event_month.is_none_or(|month| month == lunar_month)
}

async fn month(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<LunarQuery>,
) -> Result<Json<Value>, AppError> {
    let today = (Utc::now() + Duration::hours(7)).date_naive();
    let (year, month) = if let Some(date) = query.date {
        let parsed = NaiveDate::parse_from_str(&date, "%Y-%m-%d")
            .map_err(|_| AppError::BadRequest("Ngày phải có định dạng YYYY-MM-DD"))?;
        (parsed.year(), parsed.month())
    } else {
        (
            query.year.unwrap_or(today.year()),
            query.month.unwrap_or(today.month()),
        )
    };
    let first = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or(AppError::BadRequest("Tháng hoặc năm không hợp lệ"))?;
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or(AppError::BadRequest("Tháng hoặc năm không hợp lệ"))?;
    let last = next - Duration::days(1);
    let grid_start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
    let grid_end = last + Duration::days((6 - last.weekday().num_days_from_monday()) as i64);
    let ds = grid_start.format("%Y-%m-%d").to_string();
    let de = grid_end.format("%Y-%m-%d").to_string();
    let events = sqlx::query("SELECT id,title,lunar_day,lunar_month,is_recurring_yearly,note FROM lunar_events WHERE user_id=$1 ORDER BY lunar_month NULLS FIRST,lunar_day,title")
        .bind(user.id).fetch_all(&state.db).await?;
    extend_series(&state.db, user.id, grid_end).await?;
    let linked: Vec<(String, String)> = sqlx::query_as("SELECT date,end_date FROM external_events WHERE user_id=$1 AND date <= $3 AND end_date >= $2 UNION ALL SELECT next_due_date,next_due_date FROM recurring_transactions WHERE user_id=$1 AND is_active AND next_due_date BETWEEN $2 AND $3 UNION ALL SELECT target_date,target_date FROM savings_goals WHERE user_id=$1 AND current_amount < target_amount AND target_date BETWEEN $2 AND $3")
        .bind(user.id).bind(&ds).bind(&de).fetch_all(&state.db).await?;
    let tasks = sqlx::query("SELECT date,COUNT(*)::BIGINT AS count FROM schedule_tasks WHERE user_id=$1 AND date >= $2 AND date <= $3 GROUP BY date")
        .bind(user.id).bind(&ds).bind(&de).fetch_all(&state.db).await?;
    let task_counts = tasks
        .iter()
        .map(|row| {
            Ok((
                row.try_get::<String, _>("date")?,
                row.try_get::<i64, _>("count")?,
            ))
        })
        .collect::<Result<std::collections::HashMap<_, _>, sqlx::Error>>()?;
    let mut days = Vec::new();
    let mut date = grid_start;
    while date <= grid_end {
        let info = lunar::solar_to_lunar(date);
        let projected = events.iter().filter(|event| {
            event_matches(info.day, info.month, event.try_get::<i32,_>("lunar_day").unwrap_or_default(), event.try_get::<Option<i32>,_>("lunar_month").unwrap_or(None))
        }).map(|event| json!({
            "id":event.try_get::<Uuid,_>("id").unwrap(), "title":event.try_get::<String,_>("title").unwrap(),
            "lunarDay":event.try_get::<i32,_>("lunar_day").unwrap(), "lunarMonth":event.try_get::<Option<i32>,_>("lunar_month").unwrap(),
            "isRecurringYearly":event.try_get::<bool,_>("is_recurring_yearly").unwrap(), "note":event.try_get::<Option<String>,_>("note").unwrap()
        })).collect::<Vec<_>>();
        let day = almanac_json(date, &projected);
        let key = date.format("%Y-%m-%d").to_string();
        days.push(json!({"info":day,"inMonth":date.month()==month,"scheduleCount":task_counts.get(&key).copied().unwrap_or(0),"linkedCount":linked.iter().filter(|(start, end)| *start <= key && key <= *end).count()}));
        date += Duration::days(1);
    }
    Ok(Json(json!({"year":year,"month":month,"days":days})))
}

async fn events(State(state): State<AppState>, user: AuthUser) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT id,title,lunar_day,lunar_month,is_recurring_yearly,note FROM lunar_events WHERE user_id=$1 ORDER BY lunar_month NULLS FIRST,lunar_day,title")
        .bind(user.id).fetch_all(&state.db).await?;
    Ok(Json(
        json!({"events": rows.iter().map(|r| json!({"id":r.try_get::<Uuid,_>("id").unwrap(),"title":r.try_get::<String,_>("title").unwrap(),"lunarDay":r.try_get::<i32,_>("lunar_day").unwrap(),"lunarMonth":r.try_get::<Option<i32>,_>("lunar_month").unwrap(),"isRecurringYearly":r.try_get::<bool,_>("is_recurring_yearly").unwrap(),"note":r.try_get::<Option<String>,_>("note").unwrap()})).collect::<Vec<_>>()}),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EventInput {
    title: String,
    lunar_day: i32,
    lunar_month: Option<i32>,
    is_recurring_yearly: Option<bool>,
    note: Option<String>,
}
async fn create_event(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<EventInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    if input.title.trim().is_empty()
        || input.title.trim().len() > 160
        || !(1..=30).contains(&input.lunar_day)
        || input.lunar_month.is_some_and(|m| !(1..=12).contains(&m))
    {
        return Err(AppError::BadRequest(
            "Thông tin sự kiện âm lịch chưa hợp lệ",
        ));
    }
    let row = sqlx::query("INSERT INTO lunar_events(user_id,title,lunar_day,lunar_month,is_recurring_yearly,note) VALUES($1,$2,$3,$4,$5,$6) RETURNING id,title,lunar_day,lunar_month,is_recurring_yearly,note")
        .bind(user.id).bind(input.title.trim()).bind(input.lunar_day).bind(input.lunar_month).bind(input.is_recurring_yearly.unwrap_or(true)).bind(input.note).fetch_one(&state.db).await?;
    Ok((
        StatusCode::CREATED,
        Json(
            json!({"id":row.try_get::<Uuid,_>("id")?,"title":row.try_get::<String,_>("title")?,"lunarDay":row.try_get::<i32,_>("lunar_day")?,"lunarMonth":row.try_get::<Option<i32>,_>("lunar_month")?,"isRecurringYearly":row.try_get::<bool,_>("is_recurring_yearly")?,"note":row.try_get::<Option<String>,_>("note")?}),
        ),
    ))
}

#[derive(Deserialize)]
struct DeleteQuery {
    id: Option<Uuid>,
}
async fn delete_event(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<DeleteQuery>,
) -> Result<StatusCode, AppError> {
    let id = query.id.ok_or(AppError::BadRequest("Thiếu mã sự kiện"))?;
    let deleted = sqlx::query("DELETE FROM lunar_events WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await?
        .rows_affected();
    if deleted == 0 {
        return Err(AppError::BadRequest("Không tìm thấy sự kiện âm lịch"));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lunar_event_projects_to_every_matching_solar_day() {
        let new_year = NaiveDate::from_ymd_opt(2025, 1, 29).unwrap();
        let lunar_date = lunar::solar_to_lunar(new_year);
        assert_eq!((lunar_date.day, lunar_date.month), (1, 1));
        assert!(event_matches(lunar_date.day, lunar_date.month, 1, Some(1)));
        assert!(!event_matches(lunar_date.day, lunar_date.month, 1, Some(2)));
        assert!(event_matches(lunar_date.day, lunar_date.month, 1, None));
    }
}
