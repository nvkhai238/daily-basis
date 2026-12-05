use daily_basis::{auth::hash_password, config::AppConfig};
use sqlx::{postgres::PgPoolOptions, PgPool};
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let config = AppConfig::from_env()?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    seed(&pool).await?;
    println!("Đã chuẩn bị dữ liệu demo cho minh@dailybasis.vn.");
    Ok(())
}

async fn seed(pool: &PgPool) -> Result<(), Box<dyn std::error::Error>> {
    let password_hash = hash_password("dailybasis123")
        .map_err(|error| format!("Không thể tạo mật khẩu demo: {error}"))?;
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users(email, password_hash, display_name, avatar_initial) VALUES ('minh@dailybasis.vn', $1, 'Minh', 'M') ON CONFLICT(email) DO UPDATE SET email = EXCLUDED.email RETURNING id")
        .bind(password_hash).fetch_one(pool).await?;
    let today = (chrono::Utc::now() + chrono::Duration::hours(7)).date_naive();
    let two_days_ago = today - chrono::Duration::days(2);
    let existing: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM wallets WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await?;
    if existing >= 3 {
        let note_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM study_notes WHERE user_id = $1")
                .bind(user_id)
                .fetch_one(pool)
                .await?;
        if note_count < 3 {
            let subject_id: Uuid = sqlx::query_scalar(
                "SELECT id FROM study_subjects WHERE user_id = $1 ORDER BY created_at LIMIT 1",
            )
            .bind(user_id)
            .fetch_one(pool)
            .await?;
            sqlx::query("INSERT INTO study_notes(user_id,subject_id,date,title,content,tags) VALUES($1,$2,$3,'Ghi chú đọc sách','Ghi lại ý chính và điều muốn áp dụng.','[\"học tập\"]'::jsonb) ON CONFLICT(user_id,date) DO NOTHING")
                .bind(user_id)
                .bind(subject_id)
                .bind(two_days_ago.format("%Y-%m-%d").to_string())
                .execute(pool)
                .await?;
        }
        return Ok(());
    }

    let cash = wallet(
        pool,
        user_id,
        "Tiền mặt",
        "cash",
        1_850_000,
        "payments",
        true,
    )
    .await?;
    let bank = wallet(
        pool,
        user_id,
        "Ngân hàng Vietcombank",
        "bank",
        18_400_000,
        "account_balance",
        false,
    )
    .await?;
    let momo = wallet(
        pool,
        user_id,
        "Ví MoMo",
        "ewallet",
        920_000,
        "account_balance_wallet",
        false,
    )
    .await?;
    let yesterday = today.pred_opt().unwrap_or(today);
    let two_days_ago_s = two_days_ago.format("%Y-%m-%d").to_string();
    let today_s = today.format("%Y-%m-%d").to_string();
    let yesterday_s = yesterday.format("%Y-%m-%d").to_string();
    for (wallet, kind, date, time, title, amount, category) in [
        (
            cash,
            "expense",
            &today_s,
            "08:10",
            "Cà phê sáng",
            45000_i64,
            "Ăn uống",
        ),
        (
            momo,
            "expense",
            &today_s,
            "12:15",
            "Bữa trưa",
            65000,
            "Ăn uống",
        ),
        (
            bank,
            "expense",
            &yesterday_s,
            "18:30",
            "Mua sách",
            180000,
            "Học tập",
        ),
        (
            bank,
            "income",
            &today_s,
            "09:00",
            "Thu nhập tháng",
            18000000,
            "Lương",
        ),
    ] {
        sqlx::query("INSERT INTO transactions(user_id,wallet_id,type,date,time,description,amount,category) VALUES($1,$2,$3,$4,$5,$6,$7,$8)")
            .bind(user_id).bind(wallet).bind(kind).bind(date).bind(time).bind(title).bind(amount).bind(category).execute(pool).await?;
    }
    for (month, category, amount) in [
        (today.format("%Y-%m").to_string(), "Ăn uống", 3_000_000_i64),
        (today.format("%Y-%m").to_string(), "Học tập", 1_000_000),
    ] {
        sqlx::query("INSERT INTO budgets(user_id,month,category,limit_amount) VALUES($1,$2,$3,$4) ON CONFLICT(user_id,month,category) DO NOTHING").bind(user_id).bind(month).bind(category).bind(amount).execute(pool).await?;
    }
    sqlx::query("INSERT INTO recurring_transactions(user_id,wallet_id,type,description,amount,category,frequency,day_of_month,next_due_date) VALUES($1,$2,'expense','Tiền nhà',6500000,'Nhà cửa','monthly',1,$3)")
        .bind(user_id).bind(bank).bind(&today_s).execute(pool).await?;
    sqlx::query("INSERT INTO savings_goals(user_id,name,target_amount,current_amount,target_date,icon) VALUES($1,'Du lịch Đà Lạt',12000000,3500000,NULL,'flight')").bind(user_id).execute(pool).await?;

    let task_titles = [
        ("08:00", "09:00", "Ôn từ vựng tiếng Anh", "Học tập"),
        ("10:00", "11:00", "Hoàn thành báo cáo", "Công việc"),
        ("14:00", "15:00", "Đi bộ thư giãn", "Sức khỏe"),
        ("20:00", "21:00", "Đọc sách 20 phút", "Cá nhân"),
    ];
    for (index, (start, end, title, category)) in task_titles.into_iter().enumerate() {
        sqlx::query("INSERT INTO schedule_tasks(user_id,date,start_time,end_time,title,category,priority,sort_order) VALUES($1,$2,$3,$4,$5,$6,$7,$8)")
            .bind(user_id).bind(&today_s).bind(start).bind(end).bind(title).bind(category).bind(if index == 0 {"high"} else {"medium"}).bind(index as i32).execute(pool).await?;
    }
    let mut habit_ids = Vec::new();
    for (name, icon) in [
        ("Uống đủ nước", "water_drop"),
        ("Đọc sách", "menu_book"),
        ("Vận động nhẹ", "directions_walk"),
        ("Học tiếng Anh", "language"),
    ] {
        let id: Uuid = sqlx::query_scalar("INSERT INTO habits(user_id,name,icon,target_days_per_week) VALUES($1,$2,$3,5) RETURNING id").bind(user_id).bind(name).bind(icon).fetch_one(pool).await?;
        habit_ids.push(id);
    }
    for offset in 0..7 {
        let day = today - chrono::Duration::days(offset);
        for id in &habit_ids {
            sqlx::query("INSERT INTO habit_logs(habit_id,user_id,date,completed) VALUES($1,$2,$3,true) ON CONFLICT(habit_id,date) DO NOTHING").bind(id).bind(user_id).bind(day.format("%Y-%m-%d").to_string()).execute(pool).await?;
        }
    }
    sqlx::query("INSERT INTO daily_wellness(user_id,date,mood,energy_level,water_glasses,sleep_hours,reflection) VALUES($1,$2,'Ổn định',4,6,7.5,'Một ngày nhẹ nhàng và có nhịp độ tốt.') ON CONFLICT(user_id,date) DO NOTHING").bind(user_id).bind(&today_s).execute(pool).await?;
    for (title, day, month) in [("Ngày rằm", 15, 1), ("Ngày mùng một", 1, 2)] {
        sqlx::query("INSERT INTO lunar_events(user_id,title,lunar_day,lunar_month,is_recurring_yearly) VALUES($1,$2,$3,$4,true)").bind(user_id).bind(title).bind(day).bind(month).execute(pool).await?;
    }
    let mut subject_ids = Vec::new();
    for name in ["Tiếng Anh giao tiếp", "Thiết kế hệ thống", "Đọc sách"] {
        let id: Uuid = sqlx::query_scalar("INSERT INTO study_subjects(user_id,name,color,target_hours) VALUES($1,$2,'primary',20) RETURNING id")
            .bind(user_id).bind(name).fetch_one(pool).await?;
        subject_ids.push(id);
    }
    for (date, title, content, subject) in [
        (
            &today_s,
            "Nhịp học hôm nay",
            "Ôn từ mới và luyện nghe chủ động.",
            subject_ids[0],
        ),
        (
            &yesterday_s,
            "Ghi chú thiết kế",
            "Tách trách nhiệm giữa giao diện và dịch vụ.",
            subject_ids[1],
        ),
        (
            &two_days_ago_s,
            "Một trang sách",
            "Ghi lại ý chính và điều muốn áp dụng.",
            subject_ids[2],
        ),
    ] {
        sqlx::query("INSERT INTO study_notes(user_id,subject_id,date,title,content,tags) VALUES($1,$2,$3,$4,$5,'[\"học tập\"]'::jsonb) ON CONFLICT(user_id,date) DO NOTHING")
            .bind(user_id).bind(subject).bind(date).bind(title).bind(content).execute(pool).await?;
    }
    for index in 0..5 {
        sqlx::query("INSERT INTO flashcards(user_id,subject_id,front,back,tags,next_review_at) VALUES($1,$2,$3,$4,'[\"ôn tập\"]'::jsonb,NOW() - INTERVAL '1 day')")
            .bind(user_id).bind(subject_ids[0]).bind(format!("Từ vựng số {}", index + 1)).bind(format!("Nghĩa và ví dụ cho từ số {}.", index + 1)).execute(pool).await?;
    }
    for (subject, tag) in [
        (subject_ids[0], "Từ vựng"),
        (subject_ids[1], "Đọc tài liệu"),
    ] {
        sqlx::query("INSERT INTO pomodoro_sessions(user_id,subject_id,date,mode,duration_minutes,tag,completed_at) VALUES($1,$2,$3,'focus',25,$4,NOW())")
            .bind(user_id).bind(subject).bind(&today_s).bind(tag).execute(pool).await?;
    }
    for (index, title) in ["Ôn lại từ mới", "Đọc một chương sách", "Đi ngủ đúng giờ"]
        .into_iter()
        .enumerate()
    {
        sqlx::query("INSERT INTO study_micro_goals(user_id,date,title,is_done,sort_order) VALUES($1,$2,$3,$4,$5)")
            .bind(user_id).bind(&today_s).bind(title).bind(index == 0).bind(index as i32).execute(pool).await?;
    }
    for (title, channel, youtube_id, duration, icon) in [
        (
            "Nhạc piano tập trung",
            "Daily Basis",
            "jfKfPfyJRdk",
            "Trực tiếp",
            "piano",
        ),
        (
            "Tiếng mưa nhẹ",
            "Daily Basis",
            "mPZkdNFkNps",
            "3 giờ",
            "rainy",
        ),
        (
            "Nhạc lo-fi",
            "Daily Basis",
            "5qap5aO4i9A",
            "Trực tiếp",
            "headphones",
        ),
    ] {
        sqlx::query("INSERT INTO music_playlists(user_id,title,channel,youtube_id,duration_label,icon) VALUES($1,$2,$3,$4,$5,$6)")
            .bind(user_id).bind(title).bind(channel).bind(youtube_id).bind(duration).bind(icon).execute(pool).await?;
    }
    sqlx::query("INSERT INTO assistant_messages(user_id,role,content,actions) VALUES($1,'assistant','Chào Minh, mình sẵn sàng giúp bạn sắp xếp ngày hôm nay.','[]'::jsonb)")
        .bind(user_id).execute(pool).await?;
    sqlx::query("INSERT INTO weekly_reviews(user_id,week_start,week_end,summary_markdown,metrics) VALUES($1,$2,$3,'Tuần này bạn đã duy trì nhịp học và chăm sóc bản thân. Hãy tiếp tục với những bước nhỏ.','{}'::jsonb)")
        .bind(user_id).bind(today.format("%Y-%m-%d").to_string()).bind(today.format("%Y-%m-%d").to_string()).execute(pool).await?;
    Ok(())
}

async fn wallet(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    kind: &str,
    balance: i64,
    icon: &str,
    default: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO wallets(user_id,name,type,balance,icon,is_default) VALUES($1,$2,$3,$4,$5,$6) RETURNING id")
        .bind(user_id).bind(name).bind(kind).bind(balance).bind(icon).bind(default).fetch_one(pool).await
}
