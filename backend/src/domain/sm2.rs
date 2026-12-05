use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardSchedule {
    pub ease_factor: f32,
    pub interval_days: u32,
    pub repetitions: u32,
    pub next_review_at: DateTime<Utc>,
}

impl Default for CardSchedule {
    fn default() -> Self {
        Self {
            ease_factor: 2.5,
            interval_days: 0,
            repetitions: 0,
            next_review_at: Utc::now(),
        }
    }
}

/// Updates an SM-2 schedule for a recall quality from 0 (blackout) to 5 (perfect).
pub fn review(schedule: &CardSchedule, quality: u8, reviewed_at: DateTime<Utc>) -> CardSchedule {
    let quality = quality.min(5) as f32;
    let delta = 5.0 - quality;
    let ease_factor = (schedule.ease_factor + 0.1 - delta * (0.08 + delta * 0.02)).max(1.3);
    let (repetitions, interval_days) = if quality < 3.0 {
        (0, 1)
    } else {
        let interval = match schedule.repetitions {
            0 => 1,
            1 => 6,
            _ => (schedule.interval_days as f32 * ease_factor)
                .round()
                .max(1.0) as u32,
        };
        (schedule.repetitions + 1, interval)
    };
    CardSchedule {
        ease_factor,
        interval_days,
        repetitions,
        next_review_at: reviewed_at + Duration::days(interval_days as i64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2025-01-01T00:00:00Z")
            .unwrap()
            .to_utc()
    }

    #[test]
    fn successful_reviews_follow_initial_sm2_intervals() {
        let first = review(&CardSchedule::default(), 4, at());
        assert_eq!((first.repetitions, first.interval_days), (1, 1));
        let second = review(&first, 4, at());
        assert_eq!((second.repetitions, second.interval_days), (2, 6));
        let third = review(&second, 4, at());
        assert_eq!(third.repetitions, 3);
        assert_eq!(third.interval_days, 15);
    }

    #[test]
    fn failed_recall_resets_progress_and_ease_never_drops_below_minimum() {
        let schedule = CardSchedule {
            ease_factor: 1.31,
            interval_days: 30,
            repetitions: 8,
            next_review_at: at(),
        };
        let failed = review(&schedule, 0, at());
        assert_eq!((failed.repetitions, failed.interval_days), (0, 1));
        assert_eq!(failed.ease_factor, 1.3);
    }

    #[test]
    fn quality_is_clamped_to_the_sm2_range() {
        assert_eq!(
            review(&CardSchedule::default(), 9, at()).ease_factor,
            review(&CardSchedule::default(), 5, at()).ease_factor
        );
    }
}
