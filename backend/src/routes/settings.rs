use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::State, routing::get, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;

pub fn router() -> Router<AppState> {
    Router::new().route("/settings", get(get_settings).patch(update_settings))
}

async fn get_settings(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let row = sqlx::query("SELECT display_name,daily_expense_limit,monthly_expense_limit,daily_pomodoro_target,pomodoro_focus_minutes,pomodoro_short_break_minutes,pomodoro_long_break_minutes,theme_preference FROM users WHERE id=$1")
        .bind(user.id).fetch_one(&state.db).await?;
    Ok(Json(
        json!({"displayName":row.try_get::<String,_>("display_name")?,"dailyExpenseLimit":row.try_get::<i64,_>("daily_expense_limit")?,"monthlyExpenseLimit":row.try_get::<i64,_>("monthly_expense_limit")?,"dailyPomodoroTarget":row.try_get::<i32,_>("daily_pomodoro_target")?,"pomodoroFocusMinutes":row.try_get::<i32,_>("pomodoro_focus_minutes")?,"pomodoroShortBreakMinutes":row.try_get::<i32,_>("pomodoro_short_break_minutes")?,"pomodoroLongBreakMinutes":row.try_get::<i32,_>("pomodoro_long_break_minutes")?,"themePreference":row.try_get::<String,_>("theme_preference")?}),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettingsPatch {
    display_name: Option<String>,
    daily_expense_limit: Option<i64>,
    monthly_expense_limit: Option<i64>,
    daily_pomodoro_target: Option<i32>,
    pomodoro_focus_minutes: Option<i32>,
    pomodoro_short_break_minutes: Option<i32>,
    pomodoro_long_break_minutes: Option<i32>,
    theme_preference: Option<String>,
}

async fn update_settings(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<SettingsPatch>,
) -> Result<Json<Value>, AppError> {
    if input
        .display_name
        .as_ref()
        .is_some_and(|v| v.trim().is_empty() || v.len() > 120)
        || input
            .daily_expense_limit
            .is_some_and(|v| !(0..=100_000_000_000).contains(&v))
        || input
            .monthly_expense_limit
            .is_some_and(|v| !(0..=1_000_000_000_000).contains(&v))
        || input
            .daily_pomodoro_target
            .is_some_and(|v| !(1..=24).contains(&v))
        || input
            .pomodoro_focus_minutes
            .is_some_and(|v| !(1..=180).contains(&v))
        || input
            .pomodoro_short_break_minutes
            .is_some_and(|v| !(1..=60).contains(&v))
        || input
            .pomodoro_long_break_minutes
            .is_some_and(|v| !(1..=120).contains(&v))
        || input
            .theme_preference
            .as_ref()
            .is_some_and(|v| !["light", "dark", "system"].contains(&v.as_str()))
    {
        return Err(AppError::BadRequest("Tùy chọn cài đặt chưa hợp lệ"));
    }
    sqlx::query("UPDATE users SET display_name=COALESCE($2,display_name),daily_expense_limit=COALESCE($3,daily_expense_limit),monthly_expense_limit=COALESCE($4,monthly_expense_limit),daily_pomodoro_target=COALESCE($5,daily_pomodoro_target),pomodoro_focus_minutes=COALESCE($6,pomodoro_focus_minutes),pomodoro_short_break_minutes=COALESCE($7,pomodoro_short_break_minutes),pomodoro_long_break_minutes=COALESCE($8,pomodoro_long_break_minutes),theme_preference=COALESCE($9,theme_preference),updated_at=NOW() WHERE id=$1")
        .bind(user.id).bind(input.display_name.map(|v|v.trim().to_owned())).bind(input.daily_expense_limit).bind(input.monthly_expense_limit).bind(input.daily_pomodoro_target).bind(input.pomodoro_focus_minutes).bind(input.pomodoro_short_break_minutes).bind(input.pomodoro_long_break_minutes).bind(input.theme_preference).execute(&state.db).await?;
    get_settings(State(state), user).await
}
