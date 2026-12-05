use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case")]
pub enum AssistantIntent {
    CreateExpense { amount: i64, description: String },
    CreateTask { time: String, title: String },
    CheckHabit { name: String },
    CreateFlashcard { front: String, back: String },
    PlayMusic,
    Navigate { path: String, label: String },
    GenerateWeeklyReview,
    None,
}

pub fn parse_intent(message: &str) -> AssistantIntent {
    let text = message.trim();
    let lower = text.to_lowercase();
    if lower.contains("bật nhạc") || lower.contains("mở nhạc") || lower.contains("playlist")
    {
        return AssistantIntent::PlayMusic;
    }
    if lower.contains("tổng kết tuần") || lower.contains("review tuần") {
        return AssistantIntent::GenerateWeeklyReview;
    }
    if lower.contains("chi") || lower.contains("ăn") || lower.contains("mua") {
        if let Some(amount) = first_amount(&lower) {
            return AssistantIntent::CreateExpense {
                amount,
                description: extract_description(text, amount),
            };
        }
    }
    if lower.contains("nhắc") || lower.contains("thêm lịch") || lower.contains("tạo việc")
    {
        if let Some(time) = find_time(&lower) {
            let title = text
                .split_once(char::is_whitespace)
                .map(|(_, rest)| rest.trim().to_owned())
                .unwrap_or_else(|| "Việc cần làm".into());
            return AssistantIntent::CreateTask { time, title };
        }
    }
    if lower.contains("đánh dấu") || lower.contains("hoàn thành thói quen") {
        let name = text
            .split_once("thói quen")
            .map(|(_, rest)| rest.trim().trim_start_matches([':', ' ']).to_owned())
            .unwrap_or_default();
        if !name.is_empty() {
            return AssistantIntent::CheckHabit { name };
        }
    }
    if lower.contains("tạo thẻ") || lower.contains("tạo flashcard") {
        if let Some((front, back)) = text.split_once("::") {
            return AssistantIntent::CreateFlashcard {
                front: front
                    .split_once("thẻ")
                    .map_or(front, |(_, value)| value)
                    .trim()
                    .to_owned(),
                back: back.trim().to_owned(),
            };
        }
    }
    if lower.contains("mở tài chính") || lower.contains("đến trang tài chính") {
        return AssistantIntent::Navigate {
            path: "/expenses".into(),
            label: "Mở tài chính".into(),
        };
    }
    AssistantIntent::None
}

fn first_amount(text: &str) -> Option<i64> {
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if !character.is_ascii_digit() {
            continue;
        }
        let mut digits = String::from(character);
        let mut suffix = String::new();
        while let Some(next) = chars.peek().copied() {
            if next.is_ascii_digit() || next == '.' || next == ',' {
                chars.next();
                if next.is_ascii_digit() {
                    digits.push(next);
                }
            } else {
                suffix.push(chars.next()?);
                break;
            }
        }
        let mut amount = digits.parse::<i64>().ok()?;
        if suffix.trim_start().starts_with('k') {
            amount = amount.saturating_mul(1_000);
        } else if suffix.trim_start().starts_with("tr") {
            amount = amount.saturating_mul(1_000_000);
        }
        return (amount > 0).then_some(amount);
    }
    None
}

fn extract_description(text: &str, _amount: i64) -> String {
    let lowered = text.to_lowercase();
    let value = lowered
        .split_once("mua")
        .or_else(|| lowered.split_once("ăn"))
        .or_else(|| lowered.split_once("chi"))
        .map(|(_, rest)| rest)
        .unwrap_or("chi tiêu từ trợ lý");
    let description = value
        .split_whitespace()
        .filter(|word| {
            !word.chars().any(|character| character.is_ascii_digit())
                && !["k", "tr", "₫"].contains(word)
        })
        .map(|word| word.trim_matches([',', '.', '₫']))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if description.is_empty() {
        "Chi tiêu từ trợ lý".into()
    } else {
        description.chars().take(240).collect()
    }
}

fn find_time(text: &str) -> Option<String> {
    let hour = text
        .split(|character: char| !character.is_ascii_digit())
        .find_map(|part| part.parse::<u32>().ok().filter(|value| *value <= 23))?;
    let suffix = text
        .find(&hour.to_string())
        .map(|index| &text[index + hour.to_string().len()..])
        .unwrap_or("");
    let minute = if let Some(minutes) = suffix.strip_prefix(':') {
        minutes
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse::<u32>()
            .ok()
            .filter(|value| *value < 60)
            .unwrap_or(0)
    } else {
        0
    };
    Some(format!("{hour:02}:{minute:02}"))
}

pub fn local_reply(
    message: &str,
    snapshot: &Value,
    today: NaiveDate,
    intent: &AssistantIntent,
) -> String {
    match intent {
        AssistantIntent::CreateExpense {
            amount,
            description,
        } => format!(
            "Mình đã ghi nhận khoản {} cho {} vào hôm nay. Bạn có thể xem lại trong mục Tài chính.",
            amount, description
        ),
        AssistantIntent::CreateTask { time, title } => {
            format!("Mình đã thêm “{}” vào lịch hôm nay lúc {}.", title, time)
        }
        AssistantIntent::CheckHabit { name } => {
            format!("Mình đã cập nhật thói quen “{}” cho hôm nay.", name)
        }
        AssistantIntent::CreateFlashcard { .. } => {
            "Mình đã lưu thẻ ghi nhớ vào bộ thẻ ôn tập của bạn.".into()
        }
        AssistantIntent::PlayMusic => {
            "Mình đã mở nhạc tập trung. Chúc bạn có một phiên làm việc thật êm.".into()
        }
        AssistantIntent::Navigate { label, .. } => {
            format!("Mình có thể giúp bạn tiếp tục. {}.", label)
        }
        AssistantIntent::GenerateWeeklyReview => {
            "Mình đã chuẩn bị tổng kết tuần từ dữ liệu thực tế của bạn.".into()
        }
        AssistantIntent::None => {
            let tasks = snapshot["tasks"].as_array().map_or(0, Vec::len);
            let next_tasks = snapshot["tasks"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|task| task["status"] != "done")
                .take(3)
                .filter_map(|task| task["title"].as_str())
                .collect::<Vec<_>>();
            let spent = snapshot["finance"]["spentToday"]
                .as_i64()
                .unwrap_or_default();
            let limit = snapshot["finance"]["dailyLimit"]
                .as_i64()
                .unwrap_or_default();
            let done = snapshot["habits"]["completedToday"]
                .as_i64()
                .unwrap_or_default();
            let total = snapshot["habits"]["total"].as_i64().unwrap_or_default();
            let focus = snapshot["study"]["focusMinutesToday"]
                .as_i64()
                .unwrap_or_default();
            let cards_due = snapshot["study"]["flashcardsDue"]
                .as_i64()
                .unwrap_or_default();
            let mood = snapshot["mood"]["mood"].as_str().unwrap_or("chưa ghi nhận");
            let task_summary = if next_tasks.is_empty() {
                "Lịch hôm nay đang thoáng.".to_owned()
            } else {
                format!("Việc tiếp theo: {}.", next_tasks.join(", "))
            };
            if message.to_lowercase().contains("giờ học")
                || message.to_lowercase().contains("học tốt")
            {
                format!("Hôm nay là ngày {} âm lịch, {}. Bạn đã tập trung {} phút và còn {} thẻ đến hạn ôn. Hãy chọn một phiên học 25 phút cho nội dung cần nhớ nhất, sau đó nghỉ ngắn và ôn lại thẻ đến hạn.", snapshot["lunar"]["lunarDate"].as_str().unwrap_or("âm lịch"), snapshot["lunar"]["canChiDay"].as_str().unwrap_or(""), focus, cards_due)
            } else {
                let expenses = snapshot["finance"]["expensesToday"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .take(3)
                    .filter_map(|item| {
                        Some(format!(
                            "{} {}₫",
                            item["description"].as_str()?,
                            item["amount"].as_i64()?
                        ))
                    })
                    .collect::<Vec<_>>();
                let expense_summary = if expenses.is_empty() {
                    "chưa có khoản chi nào".to_owned()
                } else {
                    expenses.join(", ")
                };
                format!("Tóm tắt ngày {} (âm lịch {}, {}): {} Trong {} mục lịch, bạn có {} thói quen hoàn thành trên {}. Chi tiêu là {}₫/{}₫ ({}). Bạn đã tập trung {} phút, còn {} thẻ cần ôn; tâm trạng hôm nay: {}. Hãy chọn một việc quan trọng, rồi dành một khoảng nghỉ ngắn.", today.format("%d/%m"), snapshot["lunar"]["lunarDate"].as_str().unwrap_or("?/?"), snapshot["lunar"]["canChiDay"].as_str().unwrap_or(""), task_summary, tasks, done, total, spent, limit, expense_summary, focus, cards_due, mood)
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WeeklyInputs {
    pub expense: i64,
    pub income: i64,
    pub tasks_done: i64,
    pub tasks_total: i64,
    pub habit_days: i64,
    pub habit_total: i64,
    pub focus_minutes: i64,
    pub cards_due: i64,
    pub mood_days: i64,
}

pub fn weekly_metrics(input: WeeklyInputs) -> Value {
    json!({
        "expense": input.expense,
        "income": input.income,
        "net": input.income - input.expense,
        "tasksDone": input.tasks_done,
        "tasksTotal": input.tasks_total,
        "taskCompletionRate": percentage(input.tasks_done, input.tasks_total),
        "habitCompletedDays": input.habit_days,
        "habitTotalDays": input.habit_total,
        "habitCompletionRate": percentage(input.habit_days, input.habit_total),
        "focusMinutes": input.focus_minutes,
        "flashcardsDue": input.cards_due,
        "moodCheckIns": input.mood_days,
    })
}

fn percentage(value: i64, total: i64) -> i64 {
    if total == 0 {
        0
    } else {
        (value * 100 / total).clamp(0, 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_expense_task_habit_and_music_intents() {
        assert_eq!(
            parse_intent("Vừa ăn phở 55k"),
            AssistantIntent::CreateExpense {
                amount: 55_000,
                description: "phở".into()
            }
        );
        assert!(
            matches!(parse_intent("Nhắc 20h ôn IELTS"), AssistantIntent::CreateTask { time, .. } if time == "20:00")
        );
        assert_eq!(
            parse_intent("Đánh dấu thói quen: đọc sách"),
            AssistantIntent::CheckHabit {
                name: "đọc sách".into()
            }
        );
        assert_eq!(
            parse_intent("Bật nhạc tập trung"),
            AssistantIntent::PlayMusic
        );
        assert_eq!(
            parse_intent("Mua sách 55.000₫"),
            AssistantIntent::CreateExpense {
                amount: 55_000,
                description: "sách".into()
            }
        );
        assert_eq!(
            parse_intent("Mua trà sữa 55k"),
            AssistantIntent::CreateExpense {
                amount: 55_000,
                description: "trà sữa".into()
            }
        );
    }

    #[test]
    fn weekly_metrics_are_grounded_and_handle_empty_denominators() {
        let metrics = weekly_metrics(WeeklyInputs {
            expense: 250_000,
            income: 1_000_000,
            tasks_done: 4,
            tasks_total: 5,
            habit_days: 12,
            habit_total: 14,
            focus_minutes: 225,
            cards_due: 3,
            mood_days: 6,
        });
        assert_eq!(metrics["net"], 750_000);
        assert_eq!(metrics["taskCompletionRate"], 80);
        assert_eq!(metrics["habitCompletionRate"], 85);
        assert_eq!(
            weekly_metrics(WeeklyInputs {
                expense: 0,
                income: 0,
                tasks_done: 0,
                tasks_total: 0,
                habit_days: 0,
                habit_total: 0,
                focus_minutes: 0,
                cards_due: 0,
                mood_days: 0
            })["taskCompletionRate"],
            0
        );
    }
}
