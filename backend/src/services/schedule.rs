use crate::{domain::recurrence::occurrences, error::AppError};
use chrono::{Duration, NaiveDate, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// Creates the missing days of the user's repeating tasks, up to `until` and at most a year ahead.
pub async fn extend_series(db: &PgPool, user: Uuid, until: NaiveDate) -> Result<(), AppError> {
    let limit = (Utc::now() + Duration::hours(7)).date_naive() + Duration::days(366);
    let until = until.min(limit);
    let until_text = until.to_string();
    let mut tx = db.begin().await?;
    // The row lock makes concurrent requests wait, then skip series that were just extended.
    let series = sqlx::query("SELECT id,recurrence,start_date,generated_until FROM task_series WHERE user_id=$1 AND generated_until < $2 ORDER BY id FOR UPDATE")
        .bind(user).bind(&until_text).fetch_all(&mut *tx).await?;
    for row in series {
        let id: Uuid = row.try_get("id")?;
        let date = |column: &str| -> Result<NaiveDate, AppError> {
            row.try_get::<String, _>(column)?
                .parse()
                .map_err(|_| AppError::Internal)
        };
        let dates: Vec<String> = occurrences(
            date("start_date")?,
            row.try_get("recurrence")?,
            date("generated_until")?,
            until,
        )
        .iter()
        .map(NaiveDate::to_string)
        .collect();
        sqlx::query("INSERT INTO schedule_tasks(user_id,date,start_time,end_time,title,category,priority,recurrence,series_id) SELECT s.user_id,d,s.start_time,s.end_time,s.title,s.category,s.priority,s.recurrence,s.id FROM task_series s CROSS JOIN UNNEST($2::text[]) AS d WHERE s.id=$1 ON CONFLICT(series_id,date) DO NOTHING")
            .bind(id).bind(&dates).execute(&mut *tx).await?;
        sqlx::query("UPDATE task_series SET generated_until=$2 WHERE id=$1")
            .bind(id)
            .bind(&until_text)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}
