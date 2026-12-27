use chrono::{Days, Months, NaiveDate};

/// Dates of a repeating task in `(after, until]`. Monthly tasks clamp to the last day of short months.
pub fn occurrences(
    start: NaiveDate,
    recurrence: &str,
    after: NaiveDate,
    until: NaiveDate,
) -> Vec<NaiveDate> {
    (0u32..)
        .map_while(|step| match recurrence {
            "daily" => start.checked_add_days(Days::new(step.into())),
            "weekly" => start.checked_add_days(Days::new(u64::from(step) * 7)),
            "monthly" => start.checked_add_months(Months::new(step)),
            _ => None,
        })
        .take_while(|date| *date <= until)
        .filter(|date| *date > after)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }
    #[test]
    fn continues_after_the_last_generated_day() {
        let dates = occurrences(
            day("2026-12-01"),
            "weekly",
            day("2026-12-08"),
            day("2026-12-25"),
        );
        assert_eq!(dates, [day("2026-12-15"), day("2026-12-22")]);
    }
    #[test]
    fn monthly_clamps_to_short_months_without_drifting() {
        let dates = occurrences(
            day("2027-01-31"),
            "monthly",
            day("2027-01-31"),
            day("2027-03-31"),
        );
        assert_eq!(dates, [day("2027-02-28"), day("2027-03-31")]);
    }
    #[test]
    fn unknown_recurrence_yields_nothing() {
        assert!(occurrences(
            day("2026-12-01"),
            "none",
            day("2026-11-01"),
            day("2026-12-31")
        )
        .is_empty());
    }
}
