use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedBankTransaction {
    pub tx_type: String,
    pub amount: i64,
    pub balance_after: Option<i64>,
    pub clean_description: String,
    pub raw_description: String,
    pub external_tx_id: String,
    pub date: String,
    pub time: String,
    pub suggested_category: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BankTemplate {
    Vcb,
    Tcb,
    Mb,
    Acb,
    Generic,
}

#[derive(Clone, Debug)]
pub struct CategorizationRule {
    pub keyword: String,
    pub match_type: String,
    pub target_category: String,
    pub clean_description: Option<String>,
    pub priority: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CategorizedDescription {
    pub category: String,
    pub description: String,
}

pub fn parse_notification(text: &str) -> Result<ParsedBankTransaction, String> {
    let upper = text.to_uppercase();
    let income_hint = text.contains('+')
        || ["NHAN", "NHẬN", "CỘNG", "INCOMING", "CREDIT"]
            .iter()
            .any(|w| upper.contains(w));
    let expense_hint = text.contains('-')
        || ["TRU", "TRỪ", "CHI", "THANH TOAN", "DEBIT", "OUTGOING"]
            .iter()
            .any(|w| upper.contains(w));
    let amount = find_labeled_amount(
        text,
        &[
            "GD",
            "GIAO DICH",
            "SỐ TIỀN",
            "SO TIEN",
            "AMOUNT",
            "TRANSFER",
        ],
    )
    .or_else(|| find_signed_amount(text))
    .or_else(|| find_first_amount(text))
    .ok_or_else(|| "Không tìm thấy số tiền giao dịch".to_owned())?;
    let balance_after = find_labeled_amount(
        text,
        &["SỐ DƯ", "SO DU", "SD:", "BALANCE", "CÒN LẠI", "CON LAI"],
    );
    let tx_type = if income_hint && !expense_hint {
        "income"
    } else {
        "expense"
    };
    let clean_description = extract_description(text).unwrap_or_else(|| text.trim().to_owned());
    let category = categorize(&clean_description, &[]).category;
    Ok(ParsedBankTransaction {
        tx_type: tx_type.into(),
        amount,
        balance_after,
        clean_description: clean_description.clone(),
        raw_description: text.trim().into(),
        external_tx_id: hash_id(text.trim()),
        date: today_vn(),
        time: current_vn_time(),
        suggested_category: category,
    })
}

pub fn parse_statement(
    input: &str,
    template: BankTemplate,
) -> Result<Vec<ParsedBankTransaction>, String> {
    let delimiter = if input
        .lines()
        .next()
        .unwrap_or_default()
        .matches(';')
        .count()
        > input
            .lines()
            .next()
            .unwrap_or_default()
            .matches(',')
            .count()
    {
        b';'
    } else if input.lines().next().unwrap_or_default().contains('\t') {
        b'\t'
    } else {
        b','
    };
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .from_reader(input.as_bytes());
    let headers = reader
        .headers()
        .map_err(|error| format!("Không đọc được tiêu đề CSV: {error}"))?
        .clone();
    let normalized: Vec<String> = headers.iter().map(normalize_header).collect();
    let date_col = find_col(
        &normalized,
        &[
            "ngaygiaodich",
            "ngayhachtoan",
            "ngay",
            "transactiondate",
            "date",
            "posteddate",
        ],
    );
    let time_col = find_col(
        &normalized,
        &["giogiaodich", "gio", "transactiontime", "time"],
    );
    let desc_col = find_col(
        &normalized,
        &[
            "diengiai",
            "noidung",
            "noidunggiaodich",
            "description",
            "content",
            "remark",
            "details",
        ],
    );
    let debit_col = find_col(
        &normalized,
        &["ghino", "sotienghino", "no", "debit", "withdrawal", "out"],
    );
    let credit_col = find_col(
        &normalized,
        &["ghico", "sotienghico", "co", "credit", "deposit", "in"],
    );
    let amount_col = find_col(&normalized, &["sotien", "amount", "transactionamount"]);
    let type_col = find_col(&normalized, &["loai", "type", "transactiontype"]);
    let balance_col = find_col(&normalized, &["sodu", "balance", "balanceafter"]);
    if desc_col.is_none() || (debit_col.is_none() && credit_col.is_none() && amount_col.is_none()) {
        return Err("Không nhận diện được cột diễn giải và số tiền trong sao kê".into());
    }
    let mut transactions = Vec::new();
    for (index, record) in reader.records().enumerate() {
        let record = record.map_err(|error| format!("Dòng {} không hợp lệ: {error}", index + 2))?;
        let value = |column: Option<usize>| {
            column
                .and_then(|position| record.get(position))
                .unwrap_or("")
                .trim()
        };
        let description = value(desc_col);
        if description.is_empty() {
            continue;
        }
        let debit = parse_money(value(debit_col));
        let credit = parse_money(value(credit_col));
        let raw_amount = parse_money(value(amount_col));
        let type_hint = value(type_col).to_lowercase();
        let (tx_type, amount) = if debit > 0 {
            ("expense", debit)
        } else if credit > 0 {
            ("income", credit)
        } else if raw_amount > 0 {
            let income = type_hint.contains("credit")
                || type_hint.contains("thu")
                || type_hint.contains("in");
            (if income { "income" } else { "expense" }, raw_amount)
        } else if raw_amount < 0 {
            ("expense", raw_amount.saturating_abs())
        } else {
            continue;
        };
        let date = normalize_date(value(date_col));
        let time = normalize_time(value(time_col));
        let row_identity = record.iter().collect::<Vec<_>>().join("\u{1f}");
        let identity = format!("{}|{}", template_name(template), row_identity);
        let categorized = categorize(description, &[]);
        transactions.push(ParsedBankTransaction {
            tx_type: tx_type.into(),
            amount,
            balance_after: positive_money(value(balance_col)),
            clean_description: categorized.description,
            raw_description: description.into(),
            external_tx_id: hash_id(&identity),
            date,
            time,
            suggested_category: categorized.category,
        });
    }
    Ok(transactions)
}

/// Splits a webhook body into transaction objects: SePay sends one flat object,
/// Casso V2 wraps one in `data`, legacy Casso sends an array in `data`.
pub fn webhook_entries(payload: &Value) -> Vec<&Value> {
    match payload.get("data") {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(data) => vec![data],
        None => vec![payload],
    }
}

pub fn normalize_webhook(payload: &Value) -> Result<ParsedBankTransaction, String> {
    let payload = payload.get("data").unwrap_or(payload);
    let get = |keys: &[&str]| {
        keys.iter()
            .find_map(|key| payload.get(*key).and_then(value_string))
    };
    let id = get(&[
        "id",
        "tid",
        "referenceCode",
        "transactionId",
        "transaction_id",
        "code",
    ])
    .ok_or("Thiếu mã giao dịch")?;
    let signed_amount = get(&["transferAmount", "amount", "transfer_amount", "money"])
        .map(|v| parse_money(&v))
        .ok_or("Số tiền giao dịch không hợp lệ")?;
    let amount = signed_amount
        .checked_abs()
        .filter(|amount| *amount > 0)
        .ok_or("Số tiền giao dịch không hợp lệ")?;
    let tx_type = match get(&["transferType", "type", "transactionType", "direction"]) {
        Some(kind) => {
            let kind = kind.to_lowercase();
            if ["in", "credit", "receive", "deposit", "thu"]
                .iter()
                .any(|hint| kind.contains(hint))
            {
                "income"
            } else {
                "expense"
            }
        }
        // Casso has no direction field: money out is a negative amount.
        None if signed_amount < 0 => "expense",
        None => "income",
    };
    let description = get(&[
        "content",
        "description",
        "transferContent",
        "transaction_content",
        "remark",
    ])
    .unwrap_or_else(|| "Giao dịch ngân hàng".into());
    let date_keys = [
        "transactionDate",
        "transactionDateTime",
        "transaction_date",
        "date",
        "when",
    ];
    let date = get(&date_keys)
        .map(|v| normalize_date(&v))
        .unwrap_or_else(today_vn);
    let time = get(&date_keys)
        .map(|v| normalize_time(&v))
        .unwrap_or_else(current_vn_time);
    let balance = get(&[
        "accumulated",
        "runningBalance",
        "cusum_balance",
        "balance",
        "balanceAfter",
        "balance_after",
    ])
        .and_then(|v| positive_money(&v));
    let categorized = categorize(&description, &[]);
    Ok(ParsedBankTransaction {
        tx_type: tx_type.into(),
        amount,
        balance_after: balance,
        clean_description: categorized.description,
        raw_description: description,
        external_tx_id: id,
        date,
        time,
        suggested_category: categorized.category,
    })
}

pub fn categorize(description: &str, rules: &[CategorizationRule]) -> CategorizedDescription {
    let upper = description.to_uppercase();
    let mut ordered: Vec<&CategorizationRule> = rules.iter().collect();
    ordered.sort_by_key(|rule| std::cmp::Reverse(rule.priority));
    for rule in ordered {
        let matches = if rule.match_type == "regex" {
            regex_matches(&upper, &rule.keyword.to_uppercase())
        } else {
            upper.contains(&rule.keyword.to_uppercase())
        };
        if matches {
            return CategorizedDescription {
                category: rule.target_category.clone(),
                description: rule
                    .clean_description
                    .clone()
                    .unwrap_or_else(|| clean_merchant(description)),
            };
        }
    }
    let category = [
        (
            &[
                "HIGHLANDS",
                "PHUC LONG",
                "PHÚC LONG",
                "GRABFOOD",
                "SHOPEEFOOD",
                "BAEMIN",
                "THE COFFEE",
                "KFC",
                "LOTTERIA",
                "RESTAURANT",
            ][..],
            "Ăn uống",
        ),
        (
            &["GRAB", "BE GROUP", "XANH SM", "TAXI", "BUS", "GSM"][..],
            "Di chuyển",
        ),
        (
            &["SHOPEE", "LAZADA", "TIKI", "TIKI", "SHOPPING"][..],
            "Mua sắm",
        ),
        (
            &[
                "TIEN DIEN",
                "TIỀN ĐIỆN",
                "EVN",
                "TIEN NUOC",
                "TIỀN NƯỚC",
                "INTERNET",
                "RENT",
            ][..],
            "Nhà cửa",
        ),
        (&["LUONG", "LƯƠNG", "SALARY", "PAYROLL"][..], "Lương"),
    ]
    .iter()
    .find(|(keywords, _)| keywords.iter().any(|keyword| upper.contains(keyword)))
    .map(|(_, category)| *category)
    .unwrap_or("Khác");
    CategorizedDescription {
        category: category.into(),
        description: clean_merchant(description),
    }
}

fn normalize_header(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .map(|ch| match ch {
            'à' | 'á' | 'ạ' | 'ả' | 'ã' | 'â' | 'ầ' | 'ấ' | 'ậ' | 'ẩ' | 'ẫ' | 'ă' | 'ằ' | 'ắ'
            | 'ặ' | 'ẳ' | 'ẵ' => 'a',
            'è' | 'é' | 'ẹ' | 'ẻ' | 'ẽ' | 'ê' | 'ề' | 'ế' | 'ệ' | 'ể' | 'ễ' => {
                'e'
            }
            'ì' | 'í' | 'ị' | 'ỉ' | 'ĩ' => 'i',
            'ò' | 'ó' | 'ọ' | 'ỏ' | 'õ' | 'ô' | 'ồ' | 'ố' | 'ộ' | 'ổ' | 'ỗ' | 'ơ' | 'ờ' | 'ớ'
            | 'ợ' | 'ở' | 'ỡ' => 'o',
            'ù' | 'ú' | 'ụ' | 'ủ' | 'ũ' | 'ư' | 'ừ' | 'ứ' | 'ự' | 'ử' | 'ữ' => {
                'u'
            }
            'ỳ' | 'ý' | 'ỵ' | 'ỷ' | 'ỹ' => 'y',
            'đ' => 'd',
            other => other,
        })
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect()
}
fn find_col(headers: &[String], choices: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|header| choices.contains(&header.as_str()))
}
fn template_name(template: BankTemplate) -> &'static str {
    match template {
        BankTemplate::Vcb => "VCB",
        BankTemplate::Tcb => "TCB",
        BankTemplate::Mb => "MB",
        BankTemplate::Acb => "ACB",
        BankTemplate::Generic => "GENERIC",
    }
}
fn parse_money(value: &str) -> i64 {
    let cleaned: String = value
        .chars()
        .filter(|ch| ch.is_ascii_digit() || *ch == '-')
        .collect();
    cleaned.parse().unwrap_or(0)
}
fn positive_money(value: &str) -> Option<i64> {
    let amount = parse_money(value);
    (amount >= 0 && value.chars().any(|ch| ch.is_ascii_digit())).then_some(amount)
}
fn find_labeled_amount(text: &str, labels: &[&str]) -> Option<i64> {
    let upper = text.to_uppercase();
    labels
        .iter()
        .filter_map(|label| upper.find(label).map(|index| index + label.len()))
        .find_map(|start| find_first_amount(&text[start..]))
}
fn find_signed_amount(text: &str) -> Option<i64> {
    for (index, ch) in text.char_indices() {
        if (ch == '+' || ch == '-')
            && text[index + ch.len_utf8()..]
                .chars()
                .next()
                .is_some_and(|next| next.is_ascii_digit())
        {
            let amount = find_first_amount(&text[index + ch.len_utf8()..])?;
            return Some(amount);
        }
    }
    None
}
fn find_first_amount(text: &str) -> Option<i64> {
    let chars: Vec<char> = text.chars().collect();
    for start in 0..chars.len() {
        if !chars[start].is_ascii_digit() {
            continue;
        }
        let mut end = start;
        while end < chars.len()
            && (chars[end].is_ascii_digit() || matches!(chars[end], ',' | '.' | ' '))
        {
            end += 1;
        }
        let amount = parse_money(&chars[start..end].iter().collect::<String>());
        if amount > 0 {
            return Some(amount);
        }
    }
    None
}
fn extract_description(text: &str) -> Option<String> {
    let upper = text.to_uppercase();
    for marker in ["ND:", "NỘI DUNG:", "NOI DUNG:", "CONTENT:", "GD:"] {
        if let Some(index) = upper.find(marker) {
            let value = text[index + marker.len()..]
                .split(['.', '\n', ';'])
                .next()?
                .trim();
            if !value.is_empty() {
                return Some(clean_merchant(value));
            }
        }
    }
    None
}
fn clean_merchant(value: &str) -> String {
    let cleaned = value
        .trim()
        .trim_matches(|ch: char| !ch.is_alphanumeric())
        .to_owned();
    for (needle, replacement) in [
        ("GRABFOOD", "GrabFood"),
        ("HIGHLANDS", "Highlands Coffee"),
        ("PHUC LONG", "Phúc Long"),
        ("SHOPEEFOOD", "ShopeeFood"),
        ("GRAB", "Grab"),
        ("XANH SM", "Xanh SM"),
    ] {
        if cleaned.to_uppercase().contains(needle) {
            return replacement.into();
        }
    }
    cleaned.chars().take(120).collect()
}
fn regex_matches(text: &str, pattern: &str) -> bool {
    regex::RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .is_ok_and(|regex| regex.is_match(text))
}
fn hash_id(value: &str) -> String {
    use std::fmt::Write;
    let digest = Sha256::digest(value.as_bytes());
    let mut encoded = String::with_capacity(digest.len() * 2);
    for byte in digest {
        write!(&mut encoded, "{byte:02x}").expect("writing to a String cannot fail");
    }
    format!("sha256:{encoded}")
}
fn value_string(value: &Value) -> Option<String> {
    value
        .as_str()
        .map(str::to_owned)
        .or_else(|| value.as_i64().map(|number| number.to_string()))
}
fn normalize_date(value: &str) -> String {
    let value = value.trim();
    for format in ["%Y-%m-%d", "%d/%m/%Y", "%d-%m-%Y", "%Y/%m/%d"] {
        if let Ok(date) =
            chrono::NaiveDate::parse_from_str(value.get(..10).unwrap_or(value), format)
        {
            return date.format("%Y-%m-%d").to_string();
        }
    }
    today_vn()
}
fn normalize_time(value: &str) -> String {
    // Accepts "HH:mm[:ss]" or a datetime such as "2026-12-20 09:15:00" / "2026-12-20T09:15".
    let value = value.trim();
    let value = value.rsplit([' ', 'T']).next().unwrap_or(value);
    value
        .get(..5)
        .filter(|time| time.as_bytes().get(2) == Some(&b':'))
        .unwrap_or("00:00")
        .into()
}
fn today_vn() -> String {
    chrono::Utc::now()
        .with_timezone(&chrono::FixedOffset::east_opt(7 * 3600).expect("UTC+7"))
        .format("%Y-%m-%d")
        .to_string()
}
fn current_vn_time() -> String {
    chrono::Utc::now()
        .with_timezone(&chrono::FixedOffset::east_opt(7 * 3600).expect("UTC+7"))
        .format("%H:%M")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vietcombank_expense_notification() {
        let tx = parse_notification(
            "VCB: TK 1234 GD -85,000 VND luc 12:30. So du: 1,234,567 VND. ND: HIGHLANDS COFFEE",
        )
        .unwrap();
        assert_eq!(tx.tx_type, "expense");
        assert_eq!(tx.amount, 85_000);
        assert_eq!(tx.balance_after, Some(1_234_567));
        assert_eq!(tx.clean_description, "Highlands Coffee");
    }

    #[test]
    fn parses_credit_momo_notification() {
        let tx = parse_notification("MoMo +250.000đ từ NGUYEN VAN A, số dư 500.000đ").unwrap();
        assert_eq!(tx.tx_type, "income");
        assert_eq!(tx.amount, 250_000);
        assert_eq!(tx.balance_after, Some(500_000));
    }

    #[test]
    fn parses_expense_notifications_from_supported_vietnamese_banks() {
        for bank in ["VCB", "TCB", "MB", "ACB", "TPBank", "VPBank"] {
            let message =
                format!("{bank}: TK 1234 GD -35,000 VND lúc 12:30. SD: 965,000 VND. ND: GRAB RIDE");
            let parsed = parse_notification(&message).unwrap();
            assert_eq!(parsed.tx_type, "expense", "{bank}");
            assert_eq!(parsed.amount, 35_000, "{bank}");
            assert_eq!(parsed.balance_after, Some(965_000), "{bank}");
            assert_eq!(parsed.clean_description, "Grab", "{bank}");
        }
    }

    #[test]
    fn csv_import_has_stable_hash_and_maps_headers() {
        let csv =
            "Ngày giao dịch,Diễn giải,Ghi nợ,Ghi có,Số dư\n2026-12-01,GRABFOOD,85000,,1000000\n";
        let first = parse_statement(csv, BankTemplate::Vcb).unwrap();
        let second = parse_statement(csv, BankTemplate::Vcb).unwrap();
        assert_eq!(first[0].external_tx_id, second[0].external_tx_id);
        assert_eq!(first[0].tx_type, "expense");
        assert_eq!(first[0].amount, 85_000);
        assert_eq!(first[0].suggested_category, "Ăn uống");
    }

    #[test]
    fn csv_parser_accepts_vietnamese_debit_and_accounting_date_headers() {
        let csv = "Ngày hạch toán,Diễn giải,Số tiền ghi nợ,Số tiền ghi có,Số dư\n05/12/2026,TIEN DIEN,125000,,875000\n";
        let parsed = parse_statement(csv, BankTemplate::Vcb).unwrap();
        assert_eq!(parsed[0].date, "2026-12-05");
        assert_eq!(parsed[0].amount, 125_000);
        assert_eq!(parsed[0].suggested_category, "Nhà cửa");
    }

    #[test]
    fn normalizes_sepay_and_casso_shapes() {
        let payload = serde_json::json!({"id": 123, "transferAmount": 120000, "content": "GRAB trip", "transactionDate": "2026-12-01 09:30:00", "transferType": "in"});
        let tx = normalize_webhook(&payload).unwrap();
        assert_eq!(tx.tx_type, "income");
        assert_eq!(tx.amount, 120_000);
        assert_eq!(tx.external_tx_id, "123");

        let casso = serde_json::json!({"data": {"tid": "casso-456", "amount": 42000, "type": "in", "description": "LUONG THANG 12", "when": "2026-12-01 09:30:00"}});
        let normalized = normalize_webhook(&casso).unwrap();
        assert_eq!(normalized.external_tx_id, "casso-456");
        assert_eq!(normalized.tx_type, "income");
        assert_eq!(normalized.amount, 42_000);
    }

    #[test]
    fn casso_payloads_use_amount_sign_and_may_batch() {
        let legacy = serde_json::json!({"error": 0, "data": [
            {"id": 1, "tid": "TF1", "description": "LUONG T12", "amount": 15000000, "cusum_balance": 20000000, "when": "2026-12-20 08:00:00"},
            {"id": 2, "tid": "TF2", "description": "GRAB 123", "amount": -55000, "when": "2026-12-20 09:15:00"}
        ]});
        let entries = webhook_entries(&legacy);
        assert_eq!(entries.len(), 2);
        let income = normalize_webhook(entries[0]).unwrap();
        let expense = normalize_webhook(entries[1]).unwrap();
        assert_eq!((income.tx_type.as_str(), income.amount, income.balance_after), ("income", 15_000_000, Some(20_000_000)));
        assert_eq!((expense.tx_type.as_str(), expense.amount), ("expense", 55_000));
        assert_eq!(expense.time, "09:15");

        let v2 = serde_json::json!({"error": 0, "data": {"id": 9, "reference": "FT9", "description": "HOC PHI", "amount": -2000000, "runningBalance": 5000000, "transactionDateTime": "2026-12-21 10:30:00"}});
        let entries = webhook_entries(&v2);
        assert_eq!(entries.len(), 1);
        let tx = normalize_webhook(entries[0]).unwrap();
        assert_eq!((tx.tx_type.as_str(), tx.amount, tx.date.as_str()), ("expense", 2_000_000, "2026-12-21"));

        let sepay = serde_json::json!({"id": 92704, "transferType": "out", "transferAmount": 5000000, "content": "x", "transactionDate": "2024-07-02 11:08:33"});
        assert_eq!(webhook_entries(&sepay).len(), 1);
        assert_eq!(normalize_webhook(&sepay).unwrap().tx_type, "expense");
    }

    #[test]
    fn matches_user_rule_before_default_keyword_mapping() {
        let rules = [CategorizationRule {
            keyword: "GRAB".into(),
            match_type: "contains".into(),
            target_category: "Di chuyển".into(),
            clean_description: Some("Grab".into()),
            priority: 10,
        }];
        let result = categorize("GRABFOOD 123", &rules);
        assert_eq!(result.category, "Di chuyển");
        assert_eq!(result.description, "Grab");
        assert_eq!(categorize("HIGHLANDS", &[]).category, "Ăn uống");

        let regex_rules = [CategorizationRule {
            keyword: "^grab$".into(),
            match_type: "regex".into(),
            target_category: "Di chuyển".into(),
            clean_description: None,
            priority: 1,
        }];
        assert_eq!(categorize("Grab", &regex_rules).category, "Di chuyển");
    }
}
