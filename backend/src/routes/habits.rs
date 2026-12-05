use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use chrono::{Datelike, Duration, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new().route("/habits/heatmap", get(heatmap))
}

#[derive(Deserialize)]
struct HeatmapQuery {
    weeks: Option<u32>,
}

pub fn streak_metrics(
    dates: &HashSet<NaiveDate>,
    today: NaiveDate,
    weekly_target: i32,
) -> (u32, u32, u32) {
    let current_anchor = if dates.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    let mut current = 0;
    let mut cursor = current_anchor;
    while dates.contains(&cursor) {
        current += 1;
        cursor -= Duration::days(1);
    }
    let mut longest = 0;
    let mut run = 0;
    let mut ordered: Vec<_> = dates.iter().copied().collect();
    ordered.sort();
    let mut previous = None;
    for date in ordered {
        if previous.is_some_and(|prev| date == prev + Duration::days(1)) {
            run += 1;
        } else {
            run = 1;
        }
        longest = longest.max(run);
        previous = Some(date);
    }
    let week_start = today - Duration::days(6);
    let count = dates
        .iter()
        .filter(|date| **date >= week_start && **date <= today)
        .count() as u32;
    let rate = if weekly_target <= 0 {
        0
    } else {
        (count * 100 / weekly_target as u32).min(100)
    };
    (current, longest, rate)
}

async fn heatmap(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<HeatmapQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let weeks = query.weeks.unwrap_or(12).clamp(1, 52);
    let today = (Utc::now() + Duration::hours(7)).date_naive();
    let current_week = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let start = current_week - Duration::weeks((weeks - 1) as i64);
    let end = current_week + Duration::days(6);
    let start_text = start.format("%Y-%m-%d").to_string();
    let end_text = end.format("%Y-%m-%d").to_string();
    let rows = sqlx::query("SELECT id,name,icon,target_days_per_week,is_archived FROM habits WHERE user_id=$1 ORDER BY is_archived,created_at")
        .bind(user.id).fetch_all(&state.db).await?;
    let mut totals: HashMap<String, i64> = HashMap::new();
    let log_rows =
        sqlx::query("SELECT habit_id,date FROM habit_logs WHERE user_id=$1 AND completed")
            .bind(user.id)
            .fetch_all(&state.db)
            .await?;
    let mut completions: HashMap<Uuid, HashSet<NaiveDate>> = HashMap::new();
    for log in log_rows {
        let id: Uuid = log.try_get("habit_id")?;
        let value: String = log.try_get("date")?;
        if let Ok(date) = NaiveDate::parse_from_str(&value, "%Y-%m-%d") {
            completions.entry(id).or_default().insert(date);
            if date >= start && date <= end {
                *totals.entry(value).or_default() += 1;
            }
        }
    }
    let mut habits = Vec::new();
    for row in rows {
        let id: Uuid = row.try_get("id")?;
        let dates = completions.get(&id).cloned().unwrap_or_default();
        let date_strings: Vec<String> = dates
            .iter()
            .copied()
            .filter(|date| *date >= start && *date <= end)
            .map(|date| date.format("%Y-%m-%d").to_string())
            .collect();
        let (current_streak, longest_streak, weekly_rate) =
            streak_metrics(&dates, today, row.try_get("target_days_per_week")?);
        habits.push(json!({"id":id,"name":row.try_get::<String,_>("name")?,"icon":row.try_get::<String,_>("icon")?,"targetDaysPerWeek":row.try_get::<i32,_>("target_days_per_week")?,"isArchived":row.try_get::<bool,_>("is_archived")?,"currentStreak":current_streak,"longestStreak":longest_streak,"weeklyRate":weekly_rate,"completedDates":date_strings}));
    }
    let mut days = Vec::new();
    let mut date = start;
    while date <= end {
        let key = date.format("%Y-%m-%d").to_string();
        days.push(json!({"date":key,"count":totals.get(&key).copied().unwrap_or(0)}));
        date += Duration::days(1);
    }
    Ok(Json(
        json!({"startDate":start_text,"endDate":end_text,"weeks":weeks,"days":days,"habits":habits}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2025, 1, day).unwrap()
    }
    #[test]
    fn computes_current_longest_and_weekly_rate() {
        let dates = [date(1), date(2), date(3), date(7), date(8)]
            .into_iter()
            .collect();
        let (current, longest, rate) = streak_metrics(&dates, date(8), 5);
        assert_eq!((current, longest, rate), (2, 3, 80));
    }
    #[test]
    fn current_streak_can_continue_from_yesterday() {
        let dates = [date(6), date(7)].into_iter().collect();
        assert_eq!(streak_metrics(&dates, date(8), 7).0, 2);
    }
}
