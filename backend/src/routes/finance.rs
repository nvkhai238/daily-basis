use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use chrono::{Datelike, NaiveDate, Timelike, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{postgres::PgRow, Row};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/wallets", get(list_wallets).post(create_wallet))
        .route("/wallets/{id}", patch(update_wallet).delete(delete_wallet))
        .route("/expenses", get(list_expenses).post(create_expense))
        .route(
            "/expenses/{id}",
            patch(update_expense).delete(delete_expense),
        )
        .route("/budgets", get(list_budgets).put(put_budgets))
        .route("/recurring", get(list_recurring).post(create_recurring))
        .route(
            "/recurring/{id}",
            patch(update_recurring).delete(delete_recurring),
        )
        .route("/recurring/{id}/record", post(record_recurring))
        .route("/savings", get(list_savings).post(create_savings))
        .route(
            "/savings/{id}",
            patch(update_savings).delete(delete_savings),
        )
        .route("/savings/{id}/contribute", post(contribute_savings))
        .route("/transfers", get(list_transfers).post(create_transfer))
        .route("/transfers/{id}", delete(delete_transfer))
        .route("/export", get(export_csv))
}

fn wallet_json(row: &PgRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id": row.try_get::<Uuid, _>("id")?, "name": row.try_get::<String, _>("name")?, "type": row.try_get::<String, _>("type")?, "balance": row.try_get::<i64, _>("balance")?, "icon": row.try_get::<Option<String>, _>("icon")?, "isDefault": row.try_get::<bool, _>("is_default")?}),
    )
}
fn transaction_json(row: &PgRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id": row.try_get::<Uuid, _>("id")?, "walletId": row.try_get::<Option<Uuid>, _>("wallet_id")?, "walletName": row.try_get::<Option<String>, _>("wallet_name")?, "type": row.try_get::<String, _>("type")?, "date": row.try_get::<String, _>("date")?, "time": row.try_get::<String, _>("time")?, "description": row.try_get::<String, _>("description")?, "amount": row.try_get::<i64, _>("amount")?, "category": row.try_get::<String, _>("category")?, "note": row.try_get::<Option<String>, _>("note")?}),
    )
}
fn row_json(row: &PgRow, table: &str) -> Result<Value, sqlx::Error> {
    match table {
        "recurring" => Ok(
            json!({"id": row.try_get::<Uuid, _>("id")?, "walletId": row.try_get::<Option<Uuid>, _>("wallet_id")?, "type": row.try_get::<String, _>("type")?, "description": row.try_get::<String, _>("description")?, "amount": row.try_get::<i64, _>("amount")?, "category": row.try_get::<String, _>("category")?, "frequency": row.try_get::<String, _>("frequency")?, "dayOfMonth": row.try_get::<Option<i32>, _>("day_of_month")?, "nextDueDate": row.try_get::<String, _>("next_due_date")?, "isActive": row.try_get::<bool, _>("is_active")?}),
        ),
        _ => Ok(
            json!({"id": row.try_get::<Uuid, _>("id")?, "name": row.try_get::<String, _>("name")?, "targetAmount": row.try_get::<i64, _>("target_amount")?, "currentAmount": row.try_get::<i64, _>("current_amount")?, "targetDate": row.try_get::<Option<String>, _>("target_date")?, "icon": row.try_get::<Option<String>, _>("icon")?}),
        ),
    }
}
fn valid_type(value: &str) -> bool {
    matches!(value, "expense" | "income")
}
fn wallet_delta(kind: &str, amount: i64) -> i64 {
    if kind == "income" {
        amount
    } else {
        -amount
    }
}
fn validate_amount(amount: i64) -> Result<(), AppError> {
    if amount <= 0 {
        Err(AppError::BadRequest("Số tiền phải lớn hơn 0"))
    } else {
        Ok(())
    }
}
fn month_start(month: &str) -> Result<NaiveDate, AppError> {
    let date = NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d")
        .map_err(|_| AppError::BadRequest("Tháng phải có định dạng YYYY-MM"))?;
    if month.len() != 7 {
        return Err(AppError::BadRequest("Tháng phải có định dạng YYYY-MM"));
    }
    Ok(date)
}
fn next_month(date: NaiveDate) -> NaiveDate {
    let (year, month) = if date.month() == 12 {
        (date.year() + 1, 1)
    } else {
        (date.year(), date.month() + 1)
    };
    NaiveDate::from_ymd_opt(year, month, 1).expect("valid month")
}
fn month_text(date: NaiveDate) -> String {
    date.format("%Y-%m").to_string()
}
fn date_text(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}
fn csv_field(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}
fn csv_document(rows: &[Vec<String>]) -> String {
    let mut output = String::from("Ngày,Giờ,Loại,Nội dung,Danh mục,Ví,Số tiền,Ghi chú\r\n");
    for row in rows {
        output.push_str(
            &row.iter()
                .map(|cell| csv_field(cell))
                .collect::<Vec<_>>()
                .join(","),
        );
        output.push_str("\r\n");
    }
    output
}
async fn list_wallets(State(s): State<AppState>, user: AuthUser) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT id,name,type,balance,icon,is_default FROM wallets WHERE user_id=$1 ORDER BY is_default DESC,created_at")
        .bind(user.id).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"wallets": rows.iter().map(wallet_json).collect::<Result<Vec<_>, _>>()?}),
    ))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WalletInput {
    name: String,
    r#type: String,
    balance: Option<i64>,
    icon: Option<String>,
    is_default: Option<bool>,
}
async fn create_wallet(
    State(s): State<AppState>,
    user: AuthUser,
    Json(input): Json<WalletInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    if input.name.trim().is_empty()
        || input.name.len() > 80
        || !["cash", "bank", "ewallet"].contains(&input.r#type.as_str())
    {
        return Err(AppError::BadRequest("Thông tin ví chưa hợp lệ"));
    }
    let balance = input.balance.unwrap_or(0);
    if balance < 0 {
        return Err(AppError::BadRequest("Số dư không thể nhỏ hơn 0"));
    }
    let mut tx = s.db.begin().await?;
    if input.is_default.unwrap_or(false) {
        sqlx::query("UPDATE wallets SET is_default=FALSE WHERE user_id=$1")
            .bind(user.id)
            .execute(&mut *tx)
            .await?;
    }
    let row = sqlx::query("INSERT INTO wallets(user_id,name,type,balance,icon,is_default) VALUES($1,$2,$3,$4,$5,$6) RETURNING id,name,type,balance,icon,is_default")
        .bind(user.id).bind(input.name.trim()).bind(input.r#type).bind(balance).bind(input.icon).bind(input.is_default.unwrap_or(false)).fetch_one(&mut *tx).await?;
    let result = wallet_json(&row)?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(result)))
}
async fn update_wallet(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<WalletInput>,
) -> Result<Json<Value>, AppError> {
    if input.name.trim().is_empty()
        || input.name.len() > 80
        || !["cash", "bank", "ewallet"].contains(&input.r#type.as_str())
    {
        return Err(AppError::BadRequest("Thông tin ví chưa hợp lệ"));
    }
    let mut tx = s.db.begin().await?;
    if input.is_default.unwrap_or(false) {
        sqlx::query("UPDATE wallets SET is_default=FALSE WHERE user_id=$1")
            .bind(user.id)
            .execute(&mut *tx)
            .await?;
    }
    let row = sqlx::query("UPDATE wallets SET name=$3,type=$4,icon=$5,is_default=$6 WHERE id=$1 AND user_id=$2 RETURNING id,name,type,balance,icon,is_default")
        .bind(id).bind(user.id).bind(input.name.trim()).bind(input.r#type).bind(input.icon).bind(input.is_default.unwrap_or(false)).fetch_optional(&mut *tx).await?.ok_or(AppError::BadRequest("Không tìm thấy ví"))?;
    let value = wallet_json(&row)?;
    tx.commit().await?;
    Ok(Json(value))
}
async fn delete_wallet(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM wallets WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .execute(&s.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::BadRequest("Không tìm thấy ví"));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Transfers live outside `transactions` so they never count as income or spending.
async fn list_transfers(
    State(s): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT t.id,t.amount,t.date,t.note,f.name AS from_name,w.name AS to_name FROM wallet_transfers t LEFT JOIN wallets f ON f.id=t.from_wallet_id LEFT JOIN wallets w ON w.id=t.to_wallet_id WHERE t.user_id=$1 ORDER BY t.created_at DESC LIMIT 10")
        .bind(user.id).fetch_all(&s.db).await?;
    let transfers = rows.iter().map(|r| Ok(json!({"id":r.try_get::<Uuid,_>("id")?,"amount":r.try_get::<i64,_>("amount")?,"date":r.try_get::<String,_>("date")?,"note":r.try_get::<Option<String>,_>("note")?,"fromName":r.try_get::<Option<String>,_>("from_name")?,"toName":r.try_get::<Option<String>,_>("to_name")?}))).collect::<Result<Vec<Value>, sqlx::Error>>()?;
    Ok(Json(json!({ "transfers": transfers })))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TransferInput {
    from_wallet_id: Uuid,
    to_wallet_id: Uuid,
    amount: i64,
    note: Option<String>,
}
/// Moves money between two wallets; `None` stands for a wallet deleted since the transfer.
async fn move_balance(
    tx: &mut sqlx::PgConnection,
    user: Uuid,
    from: Option<Uuid>,
    to: Option<Uuid>,
    amount: i64,
) -> Result<(), AppError> {
    // Locking in id order prevents deadlocks between opposite transfers.
    sqlx::query("SELECT id FROM wallets WHERE user_id=$1 AND id IN ($2,$3) ORDER BY id FOR UPDATE")
        .bind(user)
        .bind(from)
        .bind(to)
        .fetch_all(&mut *tx)
        .await?;
    for (wallet, delta) in [(from, -amount), (to, amount)] {
        let Some(wallet) = wallet else { continue };
        let updated =
            sqlx::query("UPDATE wallets SET balance=balance+$3 WHERE id=$1 AND user_id=$2")
                .bind(wallet)
                .bind(user)
                .bind(delta)
                .execute(&mut *tx)
                .await?
                .rows_affected();
        if updated == 0 {
            return Err(AppError::BadRequest("Không tìm thấy ví"));
        }
    }
    Ok(())
}
async fn create_transfer(
    State(s): State<AppState>,
    user: AuthUser,
    Json(input): Json<TransferInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    validate_amount(input.amount)?;
    if input.from_wallet_id == input.to_wallet_id {
        return Err(AppError::BadRequest("Hãy chọn hai ví khác nhau"));
    }
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty());
    if note.is_some_and(|n| n.chars().count() > 240) {
        return Err(AppError::BadRequest("Ghi chú tối đa 240 ký tự"));
    }
    let mut tx = s.db.begin().await?;
    move_balance(
        &mut tx,
        user.id,
        Some(input.from_wallet_id),
        Some(input.to_wallet_id),
        input.amount,
    )
    .await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO wallet_transfers(user_id,from_wallet_id,to_wallet_id,amount,date,note) VALUES($1,$2,$3,$4,$5,$6) RETURNING id")
        .bind(user.id).bind(input.from_wallet_id).bind(input.to_wallet_id).bind(input.amount)
        .bind(date_text((Utc::now() + chrono::Duration::hours(7)).date_naive())).bind(note)
        .fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(json!({ "id": id }))))
}
/// Undoes a transfer by moving the money back.
async fn delete_transfer(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut tx = s.db.begin().await?;
    let row = sqlx::query("DELETE FROM wallet_transfers WHERE id=$1 AND user_id=$2 RETURNING from_wallet_id,to_wallet_id,amount")
        .bind(id).bind(user.id).fetch_optional(&mut *tx).await?
        .ok_or(AppError::BadRequest("Không tìm thấy lần chuyển tiền"))?;
    move_balance(
        &mut tx,
        user.id,
        row.try_get("to_wallet_id")?,
        row.try_get("from_wallet_id")?,
        row.try_get("amount")?,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExpenseQuery {
    month: Option<String>,
    r#type: Option<String>,
    category: Option<String>,
    wallet_id: Option<Uuid>,
    q: Option<String>,
}
async fn list_expenses(
    State(s): State<AppState>,
    user: AuthUser,
    Query(query): Query<ExpenseQuery>,
) -> Result<Json<Value>, AppError> {
    let current = (Utc::now() + chrono::Duration::hours(7)).date_naive();
    let month = query.month.unwrap_or_else(|| month_text(current));
    let start = month_start(&month)?;
    let end = next_month(start);
    let prev_start = NaiveDate::from_ymd_opt(start.year(), start.month(), 1)
        .and_then(|d| d.pred_opt())
        .map(|d| NaiveDate::from_ymd_opt(d.year(), d.month(), 1).unwrap())
        .expect("valid previous month");
    let filters_valid = query.r#type.as_deref().is_none_or(valid_type);
    if !filters_valid {
        return Err(AppError::BadRequest("Loại giao dịch không hợp lệ"));
    }
    let rows = sqlx::query("SELECT t.id,t.wallet_id,w.name AS wallet_name,t.type,t.date,t.time,t.description,t.amount,t.category,t.note FROM transactions t LEFT JOIN wallets w ON w.id=t.wallet_id AND w.user_id=t.user_id WHERE t.user_id=$1 AND t.date >= $2 AND t.date < $3 AND ($4::text IS NULL OR t.type=$4) AND ($5::text IS NULL OR t.category=$5) AND ($6::uuid IS NULL OR t.wallet_id=$6) AND ($7::text IS NULL OR t.description ILIKE '%' || $7 || '%' OR COALESCE(t.note,'') ILIKE '%' || $7 || '%') ORDER BY t.date DESC,t.time DESC,t.created_at DESC")
        .bind(user.id).bind(date_text(start)).bind(date_text(end)).bind(query.r#type).bind(query.category).bind(query.wallet_id).bind(query.q.as_deref().filter(|x| !x.trim().is_empty())).fetch_all(&s.db).await?;
    let transactions = rows
        .iter()
        .map(transaction_json)
        .collect::<Result<Vec<_>, _>>()?;
    let aggregate = sqlx::query("SELECT COALESCE(SUM(amount) FILTER (WHERE type='expense'),0)::BIGINT AS spent,COALESCE(SUM(amount) FILTER (WHERE type='income'),0)::BIGINT AS income FROM transactions WHERE user_id=$1 AND date >= $2 AND date < $3")
        .bind(user.id).bind(date_text(start)).bind(date_text(end)).fetch_one(&s.db).await?;
    let previous: i64 = sqlx::query_scalar("SELECT COALESCE(SUM(amount),0)::BIGINT FROM transactions WHERE user_id=$1 AND type='expense' AND date >= $2 AND date < $3").bind(user.id).bind(date_text(prev_start)).bind(date_text(start)).fetch_one(&s.db).await?;
    let spent: i64 = aggregate.try_get("spent")?;
    let income: i64 = aggregate.try_get("income")?;
    let month_budget: i64 =
        sqlx::query_scalar("SELECT monthly_expense_limit FROM users WHERE id=$1")
            .bind(user.id)
            .fetch_one(&s.db)
            .await?;
    let daily_limit: i64 = sqlx::query_scalar("SELECT daily_expense_limit FROM users WHERE id=$1")
        .bind(user.id)
        .fetch_one(&s.db)
        .await?;
    let day_count = if start.year() == current.year() && start.month() == current.month() {
        current.day().max(1)
    } else {
        start
            .num_days_from_ce()
            .abs_diff(end.num_days_from_ce())
            .max(1)
    };
    let category_rows = sqlx::query("SELECT category,SUM(spent)::BIGINT AS spent,SUM(budget)::BIGINT AS budget FROM (SELECT category,SUM(amount)::BIGINT AS spent,0::BIGINT AS budget FROM transactions WHERE user_id=$1 AND type='expense' AND date >= $3 AND date < $4 GROUP BY category UNION ALL SELECT category,0::BIGINT AS spent,limit_amount AS budget FROM budgets WHERE user_id=$1 AND month=$2) categories GROUP BY category ORDER BY spent DESC")
        .bind(user.id).bind(&month).bind(date_text(start)).bind(date_text(end)).fetch_all(&s.db).await?;
    let category_breakdown = category_rows.iter().map(|row| Ok(json!({"category": row.try_get::<String,_>("category")?,"spent":row.try_get::<i64,_>("spent")?,"budget":row.try_get::<i64,_>("budget")?}))).collect::<Result<Vec<Value>, sqlx::Error>>()?;
    let budgets = sqlx::query(
        "SELECT category,limit_amount FROM budgets WHERE user_id=$1 AND month=$2 ORDER BY category",
    )
    .bind(user.id)
    .bind(&month)
    .fetch_all(&s.db)
    .await?;
    let mut trend = Vec::new();
    let mut trend_start = start;
    for _ in 0..5 {
        trend_start = NaiveDate::from_ymd_opt(trend_start.year(), trend_start.month(), 1)
            .and_then(|d| d.pred_opt())
            .and_then(|d| NaiveDate::from_ymd_opt(d.year(), d.month(), 1))
            .unwrap();
    }
    for _ in 0..6 {
        let next = next_month(trend_start);
        let sums = sqlx::query("SELECT COALESCE(SUM(amount) FILTER (WHERE type='income'),0)::BIGINT AS income,COALESCE(SUM(amount) FILTER (WHERE type='expense'),0)::BIGINT AS expense FROM transactions WHERE user_id=$1 AND date >= $2 AND date < $3").bind(user.id).bind(date_text(trend_start)).bind(date_text(next)).fetch_one(&s.db).await?;
        trend.push(json!({"month":month_text(trend_start),"income":sums.try_get::<i64,_>("income")?,"expense":sums.try_get::<i64,_>("expense")?}));
        trend_start = next;
    }
    Ok(Json(
        json!({"transactions":transactions,"wallets": list_wallet_values(&s,user.id).await?,"budgets":budgets.iter().map(|row| Ok(json!({"category":row.try_get::<String,_>("category")?,"limitAmount":row.try_get::<i64,_>("limit_amount")?}))).collect::<Result<Vec<Value>,sqlx::Error>>()?,"summary":{"month":month,"monthTotal":spent,"prevMonthTotal":previous,"monthIncome":income,"monthBudget":month_budget,"remainingBudget":month_budget-spent,"dailyAverage":spent/day_count as i64,"dailyLimit":daily_limit,"categoryBreakdown":category_breakdown,"cashflowTrend":trend}}),
    ))
}
async fn list_wallet_values(s: &AppState, user: Uuid) -> Result<Vec<Value>, AppError> {
    let rows = sqlx::query("SELECT id,name,type,balance,icon,is_default FROM wallets WHERE user_id=$1 ORDER BY is_default DESC,created_at").bind(user).fetch_all(&s.db).await?;
    Ok(rows
        .iter()
        .map(wallet_json)
        .collect::<Result<Vec<_>, _>>()?)
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExpenseInput {
    wallet_id: Option<Uuid>,
    description: Option<String>,
    amount: Option<i64>,
    category: Option<String>,
    r#type: Option<String>,
    date: Option<String>,
    time: Option<String>,
    note: Option<String>,
}
type ValidatedExpense = (Uuid, String, i64, String, String, String, Option<String>);

fn transaction_input(input: &ExpenseInput) -> Result<ValidatedExpense, AppError> {
    let wallet = input
        .wallet_id
        .ok_or(AppError::BadRequest("Vui lòng chọn ví"))?;
    let description = input.description.as_deref().unwrap_or("").trim();
    let amount = input
        .amount
        .ok_or(AppError::BadRequest("Số tiền phải lớn hơn 0"))?;
    let kind = input.r#type.as_deref().unwrap_or("expense");
    let category = input.category.as_deref().unwrap_or("Khác").trim();
    if description.is_empty()
        || description.len() > 240
        || category.is_empty()
        || category.len() > 40
        || !valid_type(kind)
    {
        return Err(AppError::BadRequest("Thông tin giao dịch chưa hợp lệ"));
    }
    validate_amount(amount)?;
    let date = input
        .date
        .clone()
        .unwrap_or_else(|| date_text((Utc::now() + chrono::Duration::hours(7)).date_naive()));
    NaiveDate::parse_from_str(&date, "%Y-%m-%d")
        .map_err(|_| AppError::BadRequest("Ngày phải có định dạng YYYY-MM-DD"))?;
    let time = input.time.clone().unwrap_or_else(|| {
        let now = Utc::now() + chrono::Duration::hours(7);
        format!("{:02}:{:02}", now.hour(), now.minute())
    });
    if time.len() != 5 || !time.contains(':') {
        return Err(AppError::BadRequest("Giờ phải có định dạng HH:mm"));
    }
    Ok((
        wallet,
        description.to_owned(),
        amount,
        kind.to_owned(),
        category.to_owned(),
        date,
        input.note.clone(),
    ))
}
async fn create_expense(
    State(s): State<AppState>,
    user: AuthUser,
    Json(input): Json<ExpenseInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let (wallet, description, amount, kind, category, date, note) = transaction_input(&input)?;
    let time = input.time.unwrap_or_else(|| {
        let now = Utc::now() + chrono::Duration::hours(7);
        format!("{:02}:{:02}", now.hour(), now.minute())
    });
    let mut tx = s.db.begin().await?;
    sqlx::query("SELECT id FROM wallets WHERE id=$1 AND user_id=$2 FOR UPDATE")
        .bind(wallet)
        .bind(user.id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::BadRequest("Không tìm thấy ví"))?;
    let id:Uuid=sqlx::query_scalar("INSERT INTO transactions(user_id,wallet_id,type,date,time,description,amount,category,note) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING id").bind(user.id).bind(wallet).bind(&kind).bind(date).bind(time).bind(description).bind(amount).bind(category).bind(note).fetch_one(&mut *tx).await?;
    sqlx::query("UPDATE wallets SET balance=balance+$3 WHERE id=$1 AND user_id=$2")
        .bind(wallet)
        .bind(user.id)
        .bind(wallet_delta(&kind, amount))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(json!({"id":id}))))
}
async fn update_expense(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ExpenseInput>,
) -> Result<Json<Value>, AppError> {
    let (wallet, description, amount, kind, category, date, note) = transaction_input(&input)?;
    let time = input.time.unwrap_or_else(|| {
        let now = Utc::now() + chrono::Duration::hours(7);
        format!("{:02}:{:02}", now.hour(), now.minute())
    });
    let mut tx = s.db.begin().await?;
    let old = sqlx::query(
        "SELECT wallet_id,type,amount FROM transactions WHERE id=$1 AND user_id=$2 FOR UPDATE",
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::BadRequest("Không tìm thấy giao dịch"))?;
    let old_wallet: Option<Uuid> = old.try_get("wallet_id")?;
    let old_type: String = old.try_get("type")?;
    let old_amount: i64 = old.try_get("amount")?;
    let mut wallets: Vec<Uuid> = old_wallet
        .into_iter()
        .chain(std::iter::once(wallet))
        .collect();
    wallets.sort();
    wallets.dedup();
    for wallet_id in &wallets {
        sqlx::query("SELECT id FROM wallets WHERE id=$1 AND user_id=$2 FOR UPDATE")
            .bind(wallet_id)
            .bind(user.id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(AppError::BadRequest("Không tìm thấy ví"))?;
    }
    if let Some(old_wallet) = old_wallet {
        sqlx::query("UPDATE wallets SET balance=balance-$3 WHERE id=$1 AND user_id=$2")
            .bind(old_wallet)
            .bind(user.id)
            .bind(wallet_delta(&old_type, old_amount))
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("UPDATE wallets SET balance=balance+$3 WHERE id=$1 AND user_id=$2")
        .bind(wallet)
        .bind(user.id)
        .bind(wallet_delta(&kind, amount))
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE transactions SET wallet_id=$3,type=$4,date=$5,time=$6,description=$7,amount=$8,category=$9,note=$10 WHERE id=$1 AND user_id=$2").bind(id).bind(user.id).bind(wallet).bind(kind).bind(date).bind(time).bind(description).bind(amount).bind(category).bind(note).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id,"updated":true})))
}
async fn delete_expense(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut tx = s.db.begin().await?;
    let old = sqlx::query(
        "SELECT wallet_id,type,amount FROM transactions WHERE id=$1 AND user_id=$2 FOR UPDATE",
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::BadRequest("Không tìm thấy giao dịch"))?;
    let wallet: Option<Uuid> = old.try_get("wallet_id")?;
    let kind: String = old.try_get("type")?;
    let amount: i64 = old.try_get("amount")?;
    if let Some(wallet) = wallet {
        sqlx::query("SELECT id FROM wallets WHERE id=$1 AND user_id=$2 FOR UPDATE")
            .bind(wallet)
            .bind(user.id)
            .fetch_optional(&mut *tx)
            .await?;
        sqlx::query("UPDATE wallets SET balance=balance-$3 WHERE id=$1 AND user_id=$2")
            .bind(wallet)
            .bind(user.id)
            .bind(wallet_delta(&kind, amount))
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("DELETE FROM transactions WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MonthQuery {
    month: Option<String>,
}
async fn list_budgets(
    State(s): State<AppState>,
    user: AuthUser,
    Query(query): Query<MonthQuery>,
) -> Result<Json<Value>, AppError> {
    let month = query
        .month
        .unwrap_or_else(|| month_text((Utc::now() + chrono::Duration::hours(7)).date_naive()));
    month_start(&month)?;
    let rows = sqlx::query(
        "SELECT category,limit_amount FROM budgets WHERE user_id=$1 AND month=$2 ORDER BY category",
    )
    .bind(user.id)
    .bind(&month)
    .fetch_all(&s.db)
    .await?;
    Ok(Json(
        json!({"month":month,"budgets":rows.iter().map(|r|Ok(json!({"category":r.try_get::<String,_>("category")?,"limitAmount":r.try_get::<i64,_>("limit_amount")?}))).collect::<Result<Vec<Value>,sqlx::Error>>()?}),
    ))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BudgetItem {
    category: String,
    limit_amount: i64,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BudgetInput {
    month: String,
    budgets: Vec<BudgetItem>,
}
async fn put_budgets(
    State(s): State<AppState>,
    user: AuthUser,
    Json(input): Json<BudgetInput>,
) -> Result<Json<Value>, AppError> {
    month_start(&input.month)?;
    if input
        .budgets
        .iter()
        .any(|b| b.category.trim().is_empty() || b.category.len() > 40 || b.limit_amount < 0)
    {
        return Err(AppError::BadRequest("Ngân sách chưa hợp lệ"));
    }
    let mut tx = s.db.begin().await?;
    sqlx::query("DELETE FROM budgets WHERE user_id=$1 AND month=$2")
        .bind(user.id)
        .bind(&input.month)
        .execute(&mut *tx)
        .await?;
    for budget in &input.budgets {
        sqlx::query("INSERT INTO budgets(user_id,month,category,limit_amount) VALUES($1,$2,$3,$4)")
            .bind(user.id)
            .bind(&input.month)
            .bind(budget.category.trim())
            .bind(budget.limit_amount)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Json(json!({"saved":true,"month":input.month})))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecurringInput {
    wallet_id: Option<Uuid>,
    r#type: Option<String>,
    description: Option<String>,
    amount: Option<i64>,
    category: Option<String>,
    frequency: Option<String>,
    day_of_month: Option<i32>,
    next_due_date: Option<String>,
    is_active: Option<bool>,
}
fn validate_recurring(input: &RecurringInput) -> Result<(), AppError> {
    let kind = input.r#type.as_deref().unwrap_or("expense");
    let desc = input.description.as_deref().unwrap_or("").trim();
    let frequency = input.frequency.as_deref().unwrap_or("monthly");
    let amount = input.amount.unwrap_or(0);
    if !valid_type(kind)
        || desc.is_empty()
        || desc.len() > 240
        || !matches!(frequency, "monthly" | "weekly")
        || amount <= 0
        || input
            .category
            .as_deref()
            .unwrap_or("Khác")
            .trim()
            .is_empty()
    {
        return Err(AppError::BadRequest("Khoản định kỳ chưa hợp lệ"));
    }
    let date = input.next_due_date.as_deref().unwrap_or("");
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| AppError::BadRequest("Ngày đến hạn phải có định dạng YYYY-MM-DD"))?;
    if let Some(day) = input.day_of_month {
        if !(1..=31).contains(&day) {
            return Err(AppError::BadRequest("Ngày trong tháng không hợp lệ"));
        }
    }
    Ok(())
}
async fn list_recurring(
    State(s): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let rows=sqlx::query("SELECT id,wallet_id,type,description,amount,category,frequency,day_of_month,next_due_date,is_active FROM recurring_transactions WHERE user_id=$1 ORDER BY next_due_date").bind(user.id).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"recurring":rows.iter().map(|r|row_json(r,"recurring")).collect::<Result<Vec<_>,_>>()?}),
    ))
}
async fn create_recurring(
    State(s): State<AppState>,
    user: AuthUser,
    Json(input): Json<RecurringInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    validate_recurring(&input)?;
    if let Some(wallet) = input.wallet_id {
        let ok: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM wallets WHERE id=$1 AND user_id=$2)")
                .bind(wallet)
                .bind(user.id)
                .fetch_one(&s.db)
                .await?;
        if !ok {
            return Err(AppError::BadRequest("Không tìm thấy ví"));
        }
    }
    let row=sqlx::query("INSERT INTO recurring_transactions(user_id,wallet_id,type,description,amount,category,frequency,day_of_month,next_due_date,is_active) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING id,wallet_id,type,description,amount,category,frequency,day_of_month,next_due_date,is_active").bind(user.id).bind(input.wallet_id).bind(input.r#type.unwrap_or_else(||"expense".into())).bind(input.description.unwrap_or_default().trim()).bind(input.amount.unwrap_or(0)).bind(input.category.unwrap_or_else(||"Khác".into())).bind(input.frequency.unwrap_or_else(||"monthly".into())).bind(input.day_of_month).bind(input.next_due_date).bind(input.is_active.unwrap_or(true)).fetch_one(&s.db).await?;
    Ok((StatusCode::CREATED, Json(row_json(&row, "recurring")?)))
}
async fn update_recurring(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<RecurringInput>,
) -> Result<Json<Value>, AppError> {
    validate_recurring(&input)?;
    let row=sqlx::query("UPDATE recurring_transactions SET wallet_id=$3,type=$4,description=$5,amount=$6,category=$7,frequency=$8,day_of_month=$9,next_due_date=$10,is_active=$11 WHERE id=$1 AND user_id=$2 RETURNING id,wallet_id,type,description,amount,category,frequency,day_of_month,next_due_date,is_active").bind(id).bind(user.id).bind(input.wallet_id).bind(input.r#type.unwrap_or_else(||"expense".into())).bind(input.description.unwrap_or_default().trim()).bind(input.amount.unwrap_or(0)).bind(input.category.unwrap_or_else(||"Khác".into())).bind(input.frequency.unwrap_or_else(||"monthly".into())).bind(input.day_of_month).bind(input.next_due_date).bind(input.is_active.unwrap_or(true)).fetch_optional(&s.db).await?.ok_or(AppError::BadRequest("Không tìm thấy khoản định kỳ"))?;
    Ok(Json(row_json(&row, "recurring")?))
}
async fn delete_recurring(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM recurring_transactions WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .execute(&s.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::BadRequest("Không tìm thấy khoản định kỳ"));
    }
    Ok(StatusCode::NO_CONTENT)
}
fn advance_due(date: NaiveDate, frequency: &str, day: Option<i32>) -> NaiveDate {
    if frequency == "weekly" {
        return date + chrono::Duration::weeks(1);
    }
    let next = next_month(date);
    let last_day = next_month(next).pred_opt().expect("valid month").day() as i32;
    let desired = day.unwrap_or(date.day() as i32).min(last_day);
    NaiveDate::from_ymd_opt(next.year(), next.month(), desired as u32).unwrap_or(next)
}
async fn record_recurring(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    let mut tx = s.db.begin().await?;
    let row=sqlx::query("SELECT wallet_id,type,description,amount,category,frequency,day_of_month,next_due_date FROM recurring_transactions WHERE id=$1 AND user_id=$2 AND is_active=TRUE FOR UPDATE").bind(id).bind(user.id).fetch_optional(&mut *tx).await?.ok_or(AppError::BadRequest("Không tìm thấy khoản định kỳ đang hoạt động"))?;
    let wallet: Option<Uuid> = row.try_get("wallet_id")?;
    let kind: String = row.try_get("type")?;
    let desc: String = row.try_get("description")?;
    let amount: i64 = row.try_get("amount")?;
    let category: String = row.try_get("category")?;
    let frequency: String = row.try_get("frequency")?;
    let day: Option<i32> = row.try_get("day_of_month")?;
    let due: String = row.try_get("next_due_date")?;
    let today = (Utc::now() + chrono::Duration::hours(7)).date_naive();
    let txn_date = NaiveDate::parse_from_str(&due, "%Y-%m-%d").unwrap_or(today);
    let txn_date = txn_date.min(today);
    let time = format!(
        "{:02}:{:02}",
        (Utc::now() + chrono::Duration::hours(7)).hour(),
        (Utc::now() + chrono::Duration::hours(7)).minute()
    );
    if let Some(wallet) = wallet {
        sqlx::query("SELECT id FROM wallets WHERE id=$1 AND user_id=$2 FOR UPDATE")
            .bind(wallet)
            .bind(user.id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(AppError::BadRequest("Không tìm thấy ví"))?;
    }
    let transaction:Uuid=sqlx::query_scalar("INSERT INTO transactions(user_id,wallet_id,type,date,time,description,amount,category) VALUES($1,$2,$3,$4,$5,$6,$7,$8) RETURNING id").bind(user.id).bind(wallet).bind(kind).bind(date_text(txn_date)).bind(time).bind(desc).bind(amount).bind(category).fetch_one(&mut *tx).await?;
    if let Some(wallet) = wallet {
        sqlx::query("UPDATE wallets SET balance=balance+$3 WHERE id=$1 AND user_id=$2")
            .bind(wallet)
            .bind(user.id)
            .bind(wallet_delta(&row.try_get::<String, _>("type")?, amount))
            .execute(&mut *tx)
            .await?;
    }
    let due_date = NaiveDate::parse_from_str(&due, "%Y-%m-%d").unwrap_or(today);
    let next = date_text(advance_due(due_date, &frequency, day));
    sqlx::query("UPDATE recurring_transactions SET next_due_date=$3 WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .bind(&next)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({"transactionId":transaction,"nextDueDate":next})),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavingsInput {
    name: Option<String>,
    target_amount: Option<i64>,
    current_amount: Option<i64>,
    target_date: Option<String>,
    icon: Option<String>,
}
fn validate_savings(input: &SavingsInput) -> Result<(), AppError> {
    let name = input.name.as_deref().unwrap_or("").trim();
    if name.is_empty()
        || name.len() > 120
        || input.target_amount.unwrap_or(0) <= 0
        || input.current_amount.unwrap_or(0) < 0
    {
        return Err(AppError::BadRequest("Mục tiêu tiết kiệm chưa hợp lệ"));
    }
    if let Some(date) = input.target_date.as_deref() {
        NaiveDate::parse_from_str(date, "%Y-%m-%d")
            .map_err(|_| AppError::BadRequest("Ngày mục tiêu phải có định dạng YYYY-MM-DD"))?;
    }
    Ok(())
}
async fn list_savings(State(s): State<AppState>, user: AuthUser) -> Result<Json<Value>, AppError> {
    let rows=sqlx::query("SELECT id,name,target_amount,current_amount,target_date,icon FROM savings_goals WHERE user_id=$1 ORDER BY created_at").bind(user.id).fetch_all(&s.db).await?;
    Ok(Json(
        json!({"goals":rows.iter().map(|r|row_json(r,"savings")).collect::<Result<Vec<_>,_>>()?}),
    ))
}
async fn create_savings(
    State(s): State<AppState>,
    user: AuthUser,
    Json(input): Json<SavingsInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    validate_savings(&input)?;
    let row=sqlx::query("INSERT INTO savings_goals(user_id,name,target_amount,current_amount,target_date,icon) VALUES($1,$2,$3,$4,$5,$6) RETURNING id,name,target_amount,current_amount,target_date,icon").bind(user.id).bind(input.name.unwrap_or_default().trim()).bind(input.target_amount.unwrap_or(0)).bind(input.current_amount.unwrap_or(0)).bind(input.target_date).bind(input.icon).fetch_one(&s.db).await?;
    Ok((StatusCode::CREATED, Json(row_json(&row, "savings")?)))
}
async fn update_savings(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<SavingsInput>,
) -> Result<Json<Value>, AppError> {
    validate_savings(&input)?;
    let row=sqlx::query("UPDATE savings_goals SET name=$3,target_amount=$4,target_date=$5,icon=$6 WHERE id=$1 AND user_id=$2 RETURNING id,name,target_amount,current_amount,target_date,icon").bind(id).bind(user.id).bind(input.name.unwrap_or_default().trim()).bind(input.target_amount.unwrap_or(0)).bind(input.target_date).bind(input.icon).fetch_optional(&s.db).await?.ok_or(AppError::BadRequest("Không tìm thấy mục tiêu"))?;
    Ok(Json(row_json(&row, "savings")?))
}
async fn delete_savings(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM savings_goals WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .execute(&s.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::BadRequest("Không tìm thấy mục tiêu"));
    }
    Ok(StatusCode::NO_CONTENT)
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ContributionInput {
    amount: i64,
    wallet_id: Uuid,
}
async fn contribute_savings(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ContributionInput>,
) -> Result<Json<Value>, AppError> {
    validate_amount(input.amount)?;
    let mut tx = s.db.begin().await?;
    sqlx::query("SELECT id FROM wallets WHERE id=$1 AND user_id=$2 FOR UPDATE")
        .bind(input.wallet_id)
        .bind(user.id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::BadRequest("Không tìm thấy ví"))?;
    let goal = sqlx::query("SELECT id FROM savings_goals WHERE id=$1 AND user_id=$2 FOR UPDATE")
        .bind(id)
        .bind(user.id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::BadRequest("Không tìm thấy mục tiêu"))?;
    let _ = goal;
    sqlx::query("UPDATE wallets SET balance=balance-$3 WHERE id=$1 AND user_id=$2")
        .bind(input.wallet_id)
        .bind(user.id)
        .bind(input.amount)
        .execute(&mut *tx)
        .await?;
    let row=sqlx::query("UPDATE savings_goals SET current_amount=current_amount+$3 WHERE id=$1 AND user_id=$2 RETURNING id,name,target_amount,current_amount,target_date,icon").bind(id).bind(user.id).bind(input.amount).fetch_one(&mut *tx).await?;
    let result = row_json(&row, "savings")?;
    tx.commit().await?;
    Ok(Json(result))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExportQuery {
    format: Option<String>,
    month: Option<String>,
}
async fn export_csv(
    State(s): State<AppState>,
    user: AuthUser,
    Query(query): Query<ExportQuery>,
) -> Result<Response, AppError> {
    if query.format.as_deref() == Some("json") {
        return export_json(&s, user.id).await;
    }
    if query.format.as_deref().unwrap_or("csv") != "csv" {
        return Err(AppError::BadRequest("Định dạng xuất không được hỗ trợ"));
    }
    let month = query
        .month
        .unwrap_or_else(|| month_text((Utc::now() + chrono::Duration::hours(7)).date_naive()));
    let start = month_start(&month)?;
    let end = next_month(start);
    let rows=sqlx::query("SELECT t.date,t.time,t.type,t.description,t.category,COALESCE(w.name,'') AS wallet_name,t.amount,COALESCE(t.note,'') AS note FROM transactions t LEFT JOIN wallets w ON w.id=t.wallet_id AND w.user_id=t.user_id WHERE t.user_id=$1 AND t.date >= $2 AND t.date < $3 ORDER BY t.date,t.time,t.created_at").bind(user.id).bind(date_text(start)).bind(date_text(end)).fetch_all(&s.db).await?;
    let data = rows
        .iter()
        .map(|r| {
            Ok(vec![
                r.try_get::<String, _>("date")?,
                r.try_get::<String, _>("time")?,
                r.try_get::<String, _>("type")?,
                r.try_get::<String, _>("description")?,
                r.try_get::<String, _>("category")?,
                r.try_get::<String, _>("wallet_name")?,
                r.try_get::<i64, _>("amount")?.to_string(),
                r.try_get::<String, _>("note")?,
            ])
        })
        .collect::<Result<Vec<Vec<String>>, sqlx::Error>>()?;
    let body = csv_document(&data);
    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=chi-tieu-{month}.csv")).unwrap(),
    );
    Ok(response)
}

async fn export_json(state: &AppState, user_id: Uuid) -> Result<Response, AppError> {
    let user = sqlx::query_scalar::<_, Value>(
        "SELECT to_jsonb(u)-'password_hash'-'calendar_token_hash' AS data FROM users u WHERE id=$1",
    )
    .bind(user_id)
    .fetch_one(&state.db)
    .await?;
    let mut backup = serde_json::Map::new();
    backup.insert("user".into(), camelize_json(user));
    for (name, table) in [
        ("wallets", "wallets"),
        ("transactions", "transactions"),
        ("walletTransfers", "wallet_transfers"),
        ("budgets", "budgets"),
        ("recurringTransactions", "recurring_transactions"),
        ("savingsGoals", "savings_goals"),
        ("scheduleTasks", "schedule_tasks"),
        ("taskSeries", "task_series"),
        ("lunarEvents", "lunar_events"),
        ("habits", "habits"),
        ("habitLogs", "habit_logs"),
        ("dailyWellness", "daily_wellness"),
        ("studySubjects", "study_subjects"),
        ("studyNotes", "study_notes"),
        ("flashcards", "flashcards"),
        ("pomodoroSessions", "pomodoro_sessions"),
        ("studyMicroGoals", "study_micro_goals"),
        ("musicPlaylists", "music_playlists"),
        ("assistantMessages", "assistant_messages"),
        ("weeklyReviews", "weekly_reviews"),
    ] {
        let query = format!("SELECT COALESCE(jsonb_agg(to_jsonb(row_data)), '[]'::jsonb) FROM (SELECT * FROM {table} WHERE user_id=$1) row_data");
        let value: Value = sqlx::query_scalar(&query)
            .bind(user_id)
            .fetch_one(&state.db)
            .await?;
        backup.insert(name.into(), camelize_json(value));
    }
    let mut response = Json(Value::Object(backup)).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=daily-basis-backup.json"),
    );
    Ok(response)
}

fn camelize_json(value: Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.into_iter().map(camelize_json).collect()),
        Value::Object(values) => Value::Object(
            values
                .into_iter()
                .map(|(key, value)| {
                    let mut camel = String::with_capacity(key.len());
                    let mut uppercase_next = false;
                    for character in key.chars() {
                        if character == '_' {
                            uppercase_next = true;
                        } else if uppercase_next {
                            camel.extend(character.to_uppercase());
                            uppercase_next = false;
                        } else {
                            camel.push(character);
                        }
                    }
                    (camel, camelize_json(value))
                })
                .collect(),
        ),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wallet_delta_adds_income_and_reverses_expense() {
        assert_eq!(wallet_delta("income", 125_000), 125_000);
        assert_eq!(wallet_delta("expense", 125_000), -125_000);
        let balance = 500_000 + wallet_delta("expense", 80_000) - wallet_delta("expense", 80_000);
        assert_eq!(balance, 500_000);
    }
    #[test]
    fn csv_escapes_quotes_and_separates_rows() {
        let csv = csv_document(&[vec!["2026-12-05".into(), "Cà phê, \"sữa\"".into()]]);
        assert!(csv.starts_with("Ngày,Giờ,Loại,Nội dung,Danh mục,Ví,Số tiền,Ghi chú\r\n"));
        assert!(csv.contains("\"Cà phê, \"\"sữa\"\"\""));
        assert!(csv.ends_with("\r\n"));
    }
}
