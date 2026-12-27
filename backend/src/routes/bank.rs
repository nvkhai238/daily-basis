use crate::{
    auth::AuthUser,
    domain::bank_parser::{self, BankTemplate, CategorizationRule, ParsedBankTransaction},
    error::AppError,
    state::AppState,
};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{delete, get, patch, post},
    Json, Router,
};
use rand::{distributions::Alphanumeric, Rng};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{postgres::PgRow, Row};
use subtle::ConstantTimeEq;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/integrations/bank/connections",
            get(list_connections).post(create_connection),
        )
        .route(
            "/integrations/bank/connections/{id}",
            patch(update_connection).delete(delete_connection),
        )
        .route(
            "/integrations/bank/connections/{id}/reconcile",
            post(reconcile_balance),
        )
        .route("/integrations/bank/pending", get(list_pending))
        .route(
            "/integrations/bank/pending/{id}/approve",
            post(approve_pending),
        )
        .route(
            "/integrations/bank/pending/{id}/ignore",
            post(ignore_pending),
        )
        .route(
            "/integrations/bank/rules",
            get(list_rules).post(create_rule),
        )
        .route("/integrations/bank/rules/{id}", delete(delete_rule))
        .route("/integrations/bank/import-csv", post(preview_csv))
        .route("/integrations/bank/import-csv/commit", post(commit_csv))
        .route("/integrations/bank/webhook/{connection_id}", post(webhook))
        .route("/integrations/bank/ingest/{connection_id}", post(ingest))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateConnection {
    wallet_id: Uuid,
    provider: String,
    bank_code: String,
    account_mask: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateConnection {
    wallet_id: Option<Uuid>,
    auto_approve: Option<bool>,
    is_active: Option<bool>,
    rotate_secret: Option<bool>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApproveInput {
    category: Option<String>,
    description: Option<String>,
    create_rule: Option<bool>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReconcileInput {
    balance: i64,
    pending_id: Option<Uuid>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RuleInput {
    keyword: String,
    match_type: Option<String>,
    target_category: String,
    clean_description: Option<String>,
    priority: Option<i32>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CsvInput {
    csv: String,
    template: String,
    wallet_id: Uuid,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CsvCommitInput {
    csv: String,
    template: String,
    wallet_id: Uuid,
    selected_rows: Vec<usize>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IngestInput {
    text: String,
}

fn template(value: &str) -> Result<BankTemplate, AppError> {
    match value.to_ascii_lowercase().as_str() {
        "vcb" => Ok(BankTemplate::Vcb),
        "tcb" => Ok(BankTemplate::Tcb),
        "mb" => Ok(BankTemplate::Mb),
        "acb" => Ok(BankTemplate::Acb),
        "generic" => Ok(BankTemplate::Generic),
        _ => Err(AppError::BadRequest("Mẫu ngân hàng không hợp lệ")),
    }
}
pub(crate) fn secret_hash(secret: &str) -> String {
    use std::fmt::Write;
    let digest = Sha256::digest(secret.as_bytes());
    let mut encoded = String::with_capacity(digest.len() * 2);
    for byte in digest {
        write!(&mut encoded, "{byte:02x}").expect("writing to a String cannot fail");
    }
    encoded
}
pub(crate) fn new_secret() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(48)
        .map(char::from)
        .collect()
}
fn constant_time_equal(left: &str, right: &str) -> bool {
    left.as_bytes().ct_eq(right.as_bytes()).into()
}
fn row_json(row: &PgRow) -> Result<Value, sqlx::Error> {
    Ok(
        json!({"id": row.try_get::<Uuid, _>("id")?, "walletId": row.try_get::<Uuid, _>("wallet_id")?, "provider": row.try_get::<String, _>("provider")?, "bankCode": row.try_get::<String, _>("bank_code")?, "accountMask": row.try_get::<Option<String>, _>("account_mask")?, "autoApprove": row.try_get::<bool, _>("auto_approve")?, "lastSyncedAt": row.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("last_synced_at")?, "isActive": row.try_get::<bool, _>("is_active")?, "createdAt": row.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")? }),
    )
}

async fn list_connections(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT id,wallet_id,provider,bank_code,account_mask,auto_approve,last_synced_at,is_active,created_at FROM bank_connections WHERE user_id=$1 ORDER BY created_at DESC").bind(user.id).fetch_all(&state.db).await?;
    Ok(Json(
        json!({"connections": rows.iter().map(row_json).collect::<Result<Vec<_>,_>>()?}),
    ))
}

async fn create_connection(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<CreateConnection>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    if !matches!(
        input.provider.as_str(),
        "sepay" | "casso" | "forwarder" | "csv"
    ) || !matches!(
        input.bank_code.as_str(),
        "VCB" | "TCB" | "MB" | "ACB" | "TPB" | "VPB" | "BIDV" | "VIB" | "MOMO" | "OTHER"
    ) {
        return Err(AppError::BadRequest(
            "Nhà cung cấp hoặc ngân hàng không hợp lệ",
        ));
    }
    let owns_wallet: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM wallets WHERE id=$1 AND user_id=$2)")
            .bind(input.wallet_id)
            .bind(user.id)
            .fetch_one(&state.db)
            .await?;
    if !owns_wallet {
        return Err(AppError::BadRequest("Ví không tồn tại"));
    }
    let secret = new_secret();
    let account_mask = input
        .account_mask
        .map(|value| {
            let digits: String = value.chars().filter(char::is_ascii_digit).collect();
            let suffix: String = digits
                .chars()
                .rev()
                .take(4)
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            if suffix.is_empty() {
                String::new()
            } else {
                format!("•••• {suffix}")
            }
        })
        .filter(|value| !value.is_empty());
    let row = sqlx::query("INSERT INTO bank_connections(user_id,wallet_id,provider,bank_code,account_mask,webhook_secret_enc) VALUES($1,$2,$3,$4,$5,$6) RETURNING id,wallet_id,provider,bank_code,account_mask,auto_approve,last_synced_at,is_active,created_at")
        .bind(user.id).bind(input.wallet_id).bind(input.provider).bind(input.bank_code).bind(account_mask).bind(secret_hash(&secret)).fetch_one(&state.db).await?;
    let mut value = row_json(&row)?;
    value["webhookUrl"] = json!(format!(
        "/api/integrations/bank/webhook/{}",
        row.try_get::<Uuid, _>("id")?
    ));
    value["ingestUrl"] = json!(format!(
        "/api/integrations/bank/ingest/{}",
        row.try_get::<Uuid, _>("id")?
    ));
    value["webhookSecret"] = json!(secret);
    Ok((StatusCode::CREATED, Json(value)))
}

async fn update_connection(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateConnection>,
) -> Result<Json<Value>, AppError> {
    if let Some(wallet_id) = input.wallet_id {
        let owns: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM wallets WHERE id=$1 AND user_id=$2)")
                .bind(wallet_id)
                .bind(user.id)
                .fetch_one(&state.db)
                .await?;
        if !owns {
            return Err(AppError::BadRequest("Ví không tồn tại"));
        }
    }
    let rotated = input.rotate_secret.unwrap_or(false).then(new_secret);
    let row = sqlx::query("UPDATE bank_connections SET wallet_id=COALESCE($3,wallet_id),auto_approve=COALESCE($4,auto_approve),is_active=COALESCE($5,is_active),webhook_secret_enc=COALESCE($6,webhook_secret_enc) WHERE id=$1 AND user_id=$2 RETURNING id,wallet_id,provider,bank_code,account_mask,auto_approve,last_synced_at,is_active,created_at")
        .bind(id).bind(user.id).bind(input.wallet_id).bind(input.auto_approve).bind(input.is_active).bind(rotated.as_deref().map(secret_hash)).fetch_optional(&state.db).await?.ok_or(AppError::BadRequest("Không tìm thấy kết nối ngân hàng"))?;
    let mut value = row_json(&row)?;
    if let Some(secret) = rotated {
        value["webhookSecret"] = json!(secret);
    }
    Ok(Json(value))
}

async fn delete_connection(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM bank_connections WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::BadRequest("Không tìm thấy kết nối ngân hàng"));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn list_pending(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT p.id,p.bank_connection_id,p.wallet_id,p.external_tx_id,p.tx_type,p.amount,p.tx_date,p.tx_time,p.raw_description,p.suggested_description,p.suggested_category,p.confidence,p.balance_after,p.status,c.bank_code,c.account_mask,w.balance AS wallet_balance FROM pending_bank_transactions p JOIN bank_connections c ON c.id=p.bank_connection_id JOIN wallets w ON w.id=p.wallet_id WHERE p.user_id=$1 AND p.status='pending' ORDER BY p.created_at DESC").bind(user.id).fetch_all(&state.db).await?;
    let items = rows.iter().map(|row| Ok(json!({"id":row.try_get::<Uuid,_>("id")?,"bankConnectionId":row.try_get::<Uuid,_>("bank_connection_id")?,"walletId":row.try_get::<Uuid,_>("wallet_id")?,"externalTxId":row.try_get::<String,_>("external_tx_id")?,"type":row.try_get::<String,_>("tx_type")?,"amount":row.try_get::<i64,_>("amount")?,"date":row.try_get::<String,_>("tx_date")?,"time":row.try_get::<String,_>("tx_time")?,"rawDescription":row.try_get::<String,_>("raw_description")?,"description":row.try_get::<String,_>("suggested_description")?,"category":row.try_get::<String,_>("suggested_category")?,"confidence":row.try_get::<f32,_>("confidence")?,"balanceAfter":row.try_get::<Option<i64>,_>("balance_after")?,"walletBalance":row.try_get::<i64,_>("wallet_balance")?,"bankCode":row.try_get::<String,_>("bank_code")?,"accountMask":row.try_get::<Option<String>,_>("account_mask")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?;
    Ok(Json(json!({"pending":items})))
}

async fn approve_pending(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ApproveInput>,
) -> Result<Json<Value>, AppError> {
    let mut tx = state.db.begin().await?;
    let pending = sqlx::query("SELECT p.*,c.provider AS connection_provider FROM pending_bank_transactions p JOIN bank_connections c ON c.id=p.bank_connection_id WHERE p.id=$1 AND p.user_id=$2 AND p.status='pending' FOR UPDATE OF p").bind(id).bind(user.id).fetch_optional(&mut *tx).await?.ok_or(AppError::BadRequest("Giao dịch không còn chờ duyệt"))?;
    let wallet_id: Uuid = pending.try_get("wallet_id")?;
    let wallet = sqlx::query("SELECT id FROM wallets WHERE id=$1 AND user_id=$2 FOR UPDATE")
        .bind(wallet_id)
        .bind(user.id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::BadRequest("Ví không tồn tại"))?;
    let _ = wallet;
    let amount: i64 = pending.try_get("amount")?;
    let kind: String = pending.try_get("tx_type")?;
    let description = input
        .description
        .unwrap_or(pending.try_get("suggested_description")?);
    let category = input
        .category
        .unwrap_or(pending.try_get("suggested_category")?);
    if description.trim().is_empty()
        || description.len() > 240
        || category.trim().is_empty()
        || category.len() > 40
    {
        return Err(AppError::BadRequest(
            "Nội dung hoặc danh mục giao dịch chưa hợp lệ",
        ));
    }
    let external: String = pending.try_get("external_tx_id")?;
    let date: String = pending.try_get("tx_date")?;
    let time: String = pending.try_get("tx_time")?;
    let connection: Uuid = pending.try_get("bank_connection_id")?;
    let provider: String = pending.try_get("connection_provider")?;
    let source = match provider.as_str() {
        "sepay" => "sepay",
        "casso" => "casso",
        _ => "notification",
    };
    let inserted = sqlx::query("INSERT INTO transactions(user_id,wallet_id,type,date,time,description,amount,category,source,external_tx_id,bank_connection_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) ON CONFLICT (user_id,external_tx_id) WHERE external_tx_id IS NOT NULL DO NOTHING")
        .bind(user.id).bind(wallet_id).bind(&kind).bind(&date).bind(&time).bind(&description).bind(amount).bind(&category).bind(source).bind(&external).bind(connection).execute(&mut *tx).await?;
    if inserted.rows_affected() == 0 {
        sqlx::query("UPDATE pending_bank_transactions SET status='ignored' WHERE id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        return Ok(Json(json!({"duplicate":true})));
    }
    sqlx::query("UPDATE wallets SET balance=balance + CASE WHEN $2='income' THEN $3 ELSE -$3 END WHERE id=$1 AND user_id=$4").bind(wallet_id).bind(&kind).bind(amount).bind(user.id).execute(&mut *tx).await?;
    if input.create_rule.unwrap_or(false) {
        let keyword: String = description.chars().take(120).collect();
        sqlx::query("INSERT INTO categorization_rules(user_id,keyword,target_category,clean_description,priority) VALUES($1,$2,$3,$4,10)").bind(user.id).bind(keyword).bind(&category).bind(&description).execute(&mut *tx).await?;
    }
    sqlx::query("UPDATE pending_bank_transactions SET status='approved' WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"approved":true,"amount":amount,"type":kind})))
}

async fn ignore_pending(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("UPDATE pending_bank_transactions SET status='ignored' WHERE id=$1 AND user_id=$2 AND status='pending'").bind(id).bind(user.id).execute(&state.db).await?;
    if result.rows_affected() == 0 {
        return Err(AppError::BadRequest("Giao dịch không còn chờ duyệt"));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn reconcile_balance(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ReconcileInput>,
) -> Result<Json<Value>, AppError> {
    let mut tx = state.db.begin().await?;
    let connection = sqlx::query(
        "SELECT wallet_id,provider FROM bank_connections WHERE id=$1 AND user_id=$2 FOR UPDATE",
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::BadRequest("Không tìm thấy kết nối ngân hàng"))?;
    let wallet_id: Uuid = connection.try_get("wallet_id")?;
    let provider: String = connection.try_get("provider")?;
    if let Some(pending_id) = input.pending_id {
        let pending = sqlx::query("SELECT * FROM pending_bank_transactions WHERE id=$1 AND bank_connection_id=$2 AND user_id=$3 AND wallet_id=$4 AND status='pending' FOR UPDATE").bind(pending_id).bind(id).bind(user.id).bind(wallet_id).fetch_optional(&mut *tx).await?.ok_or(AppError::BadRequest("Giao dịch không còn chờ đối soát"))?;
        let source = if matches!(provider.as_str(), "sepay" | "casso") {
            provider.as_str()
        } else {
            "notification"
        };
        let inserted = sqlx::query("INSERT INTO transactions(user_id,wallet_id,type,date,time,description,amount,category,source,external_tx_id,bank_connection_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) ON CONFLICT(user_id,external_tx_id) WHERE external_tx_id IS NOT NULL DO NOTHING")
            .bind(user.id).bind(wallet_id).bind(pending.try_get::<String,_>("tx_type")?).bind(pending.try_get::<String,_>("tx_date")?).bind(pending.try_get::<String,_>("tx_time")?).bind(pending.try_get::<String,_>("suggested_description")?).bind(pending.try_get::<i64,_>("amount")?).bind(pending.try_get::<String,_>("suggested_category")?).bind(source).bind(pending.try_get::<String,_>("external_tx_id")?).bind(id).execute(&mut *tx).await?;
        if inserted.rows_affected() == 0 {
            return Err(AppError::Conflict);
        }
        sqlx::query("UPDATE pending_bank_transactions SET status='approved' WHERE id=$1")
            .bind(pending_id)
            .execute(&mut *tx)
            .await?;
    }
    let wallet =
        sqlx::query("UPDATE wallets SET balance=$3 WHERE id=$1 AND user_id=$2 RETURNING balance")
            .bind(wallet_id)
            .bind(user.id)
            .bind(input.balance)
            .fetch_one(&mut *tx)
            .await?;
    let balance: i64 = wallet.try_get("balance")?;
    tx.commit().await?;
    Ok(Json(
        json!({"balance":balance,"reconciled":true,"recordedPending":input.pending_id.is_some()}),
    ))
}

async fn list_rules(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query("SELECT id,keyword,match_type,target_category,clean_description,priority FROM categorization_rules WHERE user_id=$1 ORDER BY priority DESC,keyword").bind(user.id).fetch_all(&state.db).await?;
    let rules = rows.iter().map(|row| Ok(json!({"id":row.try_get::<Uuid,_>("id")?,"keyword":row.try_get::<String,_>("keyword")?,"matchType":row.try_get::<String,_>("match_type")?,"targetCategory":row.try_get::<String,_>("target_category")?,"cleanDescription":row.try_get::<Option<String>,_>("clean_description")?,"priority":row.try_get::<i32,_>("priority")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?;
    Ok(Json(json!({"rules":rules})))
}
async fn create_rule(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<RuleInput>,
) -> Result<(StatusCode, Json<Value>), AppError> {
    if input.keyword.trim().is_empty()
        || input.keyword.len() > 120
        || input.target_category.trim().is_empty()
    {
        return Err(AppError::BadRequest(
            "Từ khóa và danh mục không được để trống",
        ));
    }
    let match_type = input.match_type.unwrap_or_else(|| "contains".into());
    if !matches!(match_type.as_str(), "contains" | "regex")
        || (match_type == "regex" && regex::Regex::new(&input.keyword).is_err())
    {
        return Err(AppError::BadRequest(
            "Kiểu khớp hoặc biểu thức chính quy không hợp lệ",
        ));
    }
    let row = sqlx::query("INSERT INTO categorization_rules(user_id,keyword,match_type,target_category,clean_description,priority) VALUES($1,$2,$3,$4,$5,$6) RETURNING id,keyword,match_type,target_category,clean_description,priority").bind(user.id).bind(input.keyword).bind(match_type).bind(input.target_category).bind(input.clean_description).bind(input.priority.unwrap_or(0)).fetch_one(&state.db).await?;
    Ok((
        StatusCode::CREATED,
        Json(
            json!({"id":row.try_get::<Uuid,_>("id")?,"keyword":row.try_get::<String,_>("keyword")?,"matchType":row.try_get::<String,_>("match_type")?,"targetCategory":row.try_get::<String,_>("target_category")?,"cleanDescription":row.try_get::<Option<String>,_>("clean_description")?,"priority":row.try_get::<i32,_>("priority")?}),
        ),
    ))
}
async fn delete_rule(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM categorization_rules WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user.id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::BadRequest("Không tìm thấy quy tắc"));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn preview_csv(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<CsvInput>,
) -> Result<Json<Value>, AppError> {
    ensure_wallet(&state, user.id, input.wallet_id).await?;
    let parsed = bank_parser::parse_statement(&input.csv, template(&input.template)?)
        .map_err(|_| AppError::BadRequest("Không thể đọc sao kê CSV"))?;
    let ids: Vec<String> = parsed
        .iter()
        .map(|item| item.external_tx_id.clone())
        .collect();
    let duplicates: Vec<String> = sqlx::query_scalar(
        "SELECT external_tx_id FROM transactions WHERE user_id=$1 AND external_tx_id=ANY($2)",
    )
    .bind(user.id)
    .bind(&ids)
    .fetch_all(&state.db)
    .await?;
    let rows:Vec<Value>=parsed.into_iter().map(|item|{let duplicate=duplicates.contains(&item.external_tx_id);json!({"type":item.tx_type,"amount":item.amount,"date":item.date,"time":item.time,"description":item.clean_description,"rawDescription":item.raw_description,"category":item.suggested_category,"externalTxId":item.external_tx_id,"duplicate":duplicate})}).collect();
    Ok(Json(
        json!({"rows":rows,"duplicateCount":duplicates.len(),"importableCount":rows.iter().filter(|row|row["duplicate"]==false).count()}),
    ))
}
async fn commit_csv(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<CsvCommitInput>,
) -> Result<Json<Value>, AppError> {
    ensure_wallet(&state, user.id, input.wallet_id).await?;
    let parsed = bank_parser::parse_statement(&input.csv, template(&input.template)?)
        .map_err(|_| AppError::BadRequest("Không thể đọc sao kê CSV"))?;
    let selected: Vec<ParsedBankTransaction> = parsed
        .into_iter()
        .enumerate()
        .filter(|(index, _)| input.selected_rows.contains(index))
        .map(|(_, item)| item)
        .collect();
    let mut tx = state.db.begin().await?;
    sqlx::query("SELECT id FROM wallets WHERE id=$1 AND user_id=$2 FOR UPDATE")
        .bind(input.wallet_id)
        .bind(user.id)
        .fetch_one(&mut *tx)
        .await?;
    let mut imported = 0usize;
    for item in selected {
        imported += insert_transaction(&mut tx, user.id, input.wallet_id, None, &item, "csv_import")
            .await? as usize;
    }
    tx.commit().await?;
    Ok(Json(json!({"imported":imported})))
}

async fn ensure_wallet(state: &AppState, user: Uuid, wallet: Uuid) -> Result<(), AppError> {
    let found: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM wallets WHERE id=$1 AND user_id=$2)")
            .bind(wallet)
            .bind(user)
            .fetch_one(&state.db)
            .await?;
    if !found {
        return Err(AppError::BadRequest("Ví không tồn tại"));
    }
    Ok(())
}
async fn insert_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user: Uuid,
    wallet: Uuid,
    connection: Option<Uuid>,
    item: &ParsedBankTransaction,
    source: &str,
) -> Result<bool, AppError> {
    let result=sqlx::query("INSERT INTO transactions(user_id,wallet_id,type,date,time,description,amount,category,source,external_tx_id,bank_connection_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) ON CONFLICT(user_id,external_tx_id) WHERE external_tx_id IS NOT NULL DO NOTHING")
        .bind(user).bind(wallet).bind(&item.tx_type).bind(&item.date).bind(&item.time).bind(&item.clean_description).bind(item.amount).bind(&item.suggested_category).bind(source).bind(&item.external_tx_id).bind(connection).execute(&mut **tx).await?;
    if result.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query("UPDATE wallets SET balance=balance+CASE WHEN $2='income' THEN $3 ELSE -$3 END WHERE id=$1 AND user_id=$4").bind(wallet).bind(&item.tx_type).bind(item.amount).bind(user).execute(&mut **tx).await?;
    Ok(true)
}

async fn authenticated_connection(
    state: &AppState,
    id: Uuid,
    headers: &HeaderMap,
) -> Result<(Uuid, Uuid, bool, String), AppError> {
    let supplied = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| {
            value
                .strip_prefix("Apikey ")
                .or_else(|| value.strip_prefix("Bearer "))
        })
        .or_else(|| {
            // x-webhook-secret: custom forwarders; secure-token: Casso legacy webhook.
            ["x-webhook-secret", "secure-token"]
                .into_iter()
                .find_map(|name| headers.get(name).and_then(|value| value.to_str().ok()))
        })
        .ok_or(AppError::Unauthorized)?;
    let row=sqlx::query("SELECT user_id,wallet_id,webhook_secret_enc,auto_approve,provider FROM bank_connections WHERE id=$1 AND is_active=TRUE").bind(id).fetch_optional(&state.db).await?.ok_or(AppError::Unauthorized)?;
    let expected: String = row.try_get("webhook_secret_enc")?;
    if !constant_time_equal(&secret_hash(supplied), &expected) {
        return Err(AppError::Unauthorized);
    }
    Ok((
        row.try_get("user_id")?,
        row.try_get("wallet_id")?,
        row.try_get("auto_approve")?,
        row.try_get("provider")?,
    ))
}
async fn webhook(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, AppError> {
    let (user, wallet, auto, provider) = authenticated_connection(&state, id, &headers).await?;
    let items = bank_parser::webhook_entries(&payload)
        .into_iter()
        .map(bank_parser::normalize_webhook)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| AppError::BadRequest("Dữ liệu webhook không hợp lệ"))?;
    let source = if matches!(provider.as_str(), "sepay" | "casso") {
        provider.as_str()
    } else {
        "notification"
    };
    // Dedup by external_tx_id makes provider retries of an already stored item harmless.
    for mut item in items {
        apply_rules(&state, user, &mut item).await?;
        accept_incoming(&state, user, wallet, id, auto, item, source).await?;
    }
    sqlx::query("UPDATE bank_connections SET last_synced_at=NOW() WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user)
        .execute(&state.db)
        .await?;
    // SePay counts a delivery as failed unless the body is exactly {"success": true}.
    Ok(Json(json!({"success": true})))
}
async fn ingest(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(input): Json<IngestInput>,
) -> Result<Json<Value>, AppError> {
    let (user, wallet, auto, _) = authenticated_connection(&state, id, &headers).await?;
    let mut item = bank_parser::parse_notification(&input.text)
        .map_err(|_| AppError::BadRequest("Không thể nhận diện nội dung thông báo ngân hàng"))?;
    apply_rules(&state, user, &mut item).await?;
    let result = accept_incoming(&state, user, wallet, id, auto, item, "notification").await?;
    sqlx::query("UPDATE bank_connections SET last_synced_at=NOW() WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(user)
        .execute(&state.db)
        .await?;
    Ok(Json(result))
}
async fn apply_rules(
    state: &AppState,
    user: Uuid,
    item: &mut ParsedBankTransaction,
) -> Result<(), AppError> {
    let rows=sqlx::query("SELECT keyword,match_type,target_category,clean_description,priority FROM categorization_rules WHERE user_id=$1 ORDER BY priority DESC").bind(user).fetch_all(&state.db).await?;
    let rules: Vec<CategorizationRule> = rows
        .iter()
        .map(|row| {
            Ok(CategorizationRule {
                keyword: row.try_get("keyword")?,
                match_type: row.try_get("match_type")?,
                target_category: row.try_get("target_category")?,
                clean_description: row.try_get("clean_description")?,
                priority: row.try_get("priority")?,
            })
        })
        .collect::<Result<_, sqlx::Error>>()?;
    let has_explicit_match = rules.iter().any(|rule| {
        if rule.match_type == "regex" {
            regex::RegexBuilder::new(&rule.keyword)
                .case_insensitive(true)
                .build()
                .is_ok_and(|regex| regex.is_match(&item.raw_description.to_uppercase()))
        } else {
            item.raw_description
                .to_uppercase()
                .contains(&rule.keyword.to_uppercase())
        }
    });
    let categorized = bank_parser::categorize(&item.raw_description, &rules);
    item.suggested_category = categorized.category;
    item.clean_description = categorized.description;
    if !has_explicit_match && item.suggested_category == "Khác" {
        if let Some(api_key) = state.config.gemini_api_key.as_deref() {
            if let Some((category, merchant)) =
                guess_category_with_gemini(state, api_key, &item.clean_description).await
            {
                item.suggested_category = category;
                item.clean_description = merchant;
            }
        }
    }
    Ok(())
}

async fn guess_category_with_gemini(
    state: &AppState,
    api_key: &str,
    merchant: &str,
) -> Option<(String, String)> {
    let endpoint = format!("https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={api_key}");
    let prompt = format!("Phân loại giao dịch Việt Nam vào đúng một danh mục trong [Ăn uống, Di chuyển, Học tập, Nhà cửa, Sức khỏe, Mua sắm, Lương, Khác]. Chỉ trả JSON {{\"category\":\"...\",\"merchant\":\"tên ngắn\"}}. Tên giao dịch: {merchant}");
    let response = state.http.post(endpoint).json(&json!({"contents":[{"parts":[{"text":prompt}]}],"generationConfig":{"temperature":0,"responseMimeType":"application/json"}})).send().await.ok()?;
    let body: Value = response.json().await.ok()?;
    let text = body
        .pointer("/candidates/0/content/parts/0/text")?
        .as_str()?;
    let result: Value = serde_json::from_str(text).ok()?;
    let category = result.get("category")?.as_str()?;
    let merchant = result.get("merchant")?.as_str()?.trim();
    if ![
        "Ăn uống",
        "Di chuyển",
        "Học tập",
        "Nhà cửa",
        "Sức khỏe",
        "Mua sắm",
        "Lương",
        "Khác",
    ]
    .contains(&category)
        || merchant.is_empty()
    {
        return None;
    }
    Some((category.to_owned(), merchant.chars().take(120).collect()))
}
async fn accept_incoming(
    state: &AppState,
    user: Uuid,
    wallet: Uuid,
    connection: Uuid,
    auto: bool,
    item: ParsedBankTransaction,
    source: &str,
) -> Result<Value, AppError> {
    let mut tx = state.db.begin().await?;
    let inserted=sqlx::query("INSERT INTO pending_bank_transactions(user_id,bank_connection_id,wallet_id,external_tx_id,tx_type,amount,tx_date,tx_time,raw_description,suggested_description,suggested_category,confidence,balance_after) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13) ON CONFLICT(user_id,external_tx_id) DO NOTHING")
        .bind(user).bind(connection).bind(wallet).bind(&item.external_tx_id).bind(&item.tx_type).bind(item.amount).bind(&item.date).bind(&item.time).bind(&item.raw_description).bind(&item.clean_description).bind(&item.suggested_category).bind(0.9_f32).bind(item.balance_after).execute(&mut *tx).await?;
    if inserted.rows_affected() == 0 {
        tx.commit().await?;
        return Ok(json!({"duplicate":true}));
    }
    let pending_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM pending_bank_transactions WHERE user_id=$1 AND external_tx_id=$2",
    )
    .bind(user)
    .bind(&item.external_tx_id)
    .fetch_one(&mut *tx)
    .await?;
    let counterpart:Option<Uuid>=sqlx::query_scalar("SELECT id FROM pending_bank_transactions WHERE user_id=$1 AND wallet_id<>$2 AND amount=$3 AND tx_type<>$4 AND status='pending' AND created_at>NOW()-INTERVAL '5 minutes' AND bank_connection_id<>$5 ORDER BY created_at DESC LIMIT 1 FOR UPDATE")
        .bind(user).bind(wallet).bind(item.amount).bind(&item.tx_type).bind(connection).fetch_optional(&mut *tx).await?;
    if let Some(other) = counterpart {
        sqlx::query("UPDATE pending_bank_transactions SET status='ignored' WHERE id=ANY($1)")
            .bind(vec![pending_id, other])
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        return Ok(json!({"internalTransfer":true,"pending":false}));
    }
    if auto {
        let inserted=sqlx::query("INSERT INTO transactions(user_id,wallet_id,type,date,time,description,amount,category,source,external_tx_id,bank_connection_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11) ON CONFLICT(user_id,external_tx_id) WHERE external_tx_id IS NOT NULL DO NOTHING")
        .bind(user).bind(wallet).bind(&item.tx_type).bind(&item.date).bind(&item.time).bind(&item.clean_description).bind(item.amount).bind(&item.suggested_category).bind(source).bind(&item.external_tx_id).bind(connection).execute(&mut *tx).await?;
        if inserted.rows_affected() > 0 {
            sqlx::query("UPDATE wallets SET balance=balance+CASE WHEN $2='income' THEN $3 ELSE -$3 END WHERE id=$1 AND user_id=$4").bind(wallet).bind(&item.tx_type).bind(item.amount).bind(user).execute(&mut *tx).await?;
        }
        sqlx::query("UPDATE pending_bank_transactions SET status='approved' WHERE id=$1")
            .bind(pending_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(json!({"duplicate":false,"pending":!auto,"autoApproved":auto}))
}
