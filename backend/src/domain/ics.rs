use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::Asia::Ho_Chi_Minh;
use rrule::{RRule, Tz, Unvalidated};
use std::collections::HashSet;

const MAX_OCCURRENCES_PER_EVENT: u16 = 800;
const MAX_EVENTS: usize = 10_000;

/// One occurrence of an external event, already converted to Vietnam time.
#[derive(Debug, Clone, PartialEq)]
pub struct ExternalEvent {
    pub title: String,
    pub location: Option<String>,
    pub date: NaiveDate,
    pub end_date: NaiveDate,
    /// `None` for all-day events.
    pub times: Option<(NaiveTime, NaiveTime)>,
}

#[derive(Default)]
struct RawEvent {
    uid: String,
    title: String,
    location: Option<String>,
    start: Option<(DateTime<Tz>, bool)>,
    end: Option<DateTime<Tz>>,
    rrule: Option<String>,
    exdates: Vec<DateTime<Tz>>,
    recurrence_id: Option<DateTime<Tz>>,
    cancelled: bool,
}

/// Parses an iCalendar document, returning occurrences overlapping `[from, to]`.
/// Returns `None` when the text is not a calendar.
pub fn parse_events(text: &str, from: NaiveDate, to: NaiveDate) -> Option<Vec<ExternalEvent>> {
    let raw = read_events(text)?;
    let overridden: HashSet<(&str, i64)> = raw
        .iter()
        .filter_map(|event| Some((event.uid.as_str(), event.recurrence_id?.timestamp())))
        .collect();
    let mut result = Vec::new();
    for event in raw.iter().filter(|event| !event.cancelled) {
        let Some((start, all_day)) = event.start else {
            continue;
        };
        // shortcut: DURATION is ignored, so such events show no length; parse it if a feed needs it.
        let default_length = Duration::days(i64::from(all_day));
        let length = event
            .end
            .map_or(default_length, |end| end - start)
            .max(Duration::zero());
        for occurrence in expand(event, start, all_day, length, from, to) {
            if event.recurrence_id.is_none()
                && event.rrule.is_some()
                && overridden.contains(&(event.uid.as_str(), occurrence.timestamp()))
            {
                continue;
            }
            let item = localize(event, occurrence, all_day, length);
            if item.date <= to && item.end_date >= from {
                result.push(item);
            }
            if result.len() >= MAX_EVENTS {
                return Some(result);
            }
        }
    }
    Some(result)
}

fn expand(
    event: &RawEvent,
    start: DateTime<Tz>,
    all_day: bool,
    length: Duration,
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<DateTime<Tz>> {
    let Some(rule) = &event.rrule else {
        return vec![start];
    };
    let rule = normalize_rule(rule, all_day);
    // Sub-daily rules are never real calendar events and would be expensive to expand.
    if ["SECONDLY", "MINUTELY", "HOURLY"]
        .iter()
        .any(|frequency| rule.contains(frequency))
    {
        return vec![start];
    }
    let Ok(set) = rule
        .parse::<RRule<Unvalidated>>()
        .and_then(|rule| rule.build(start))
    else {
        return vec![start];
    };
    let edge = |date: NaiveDate| Tz::UTC.from_utc_datetime(&date.and_time(NaiveTime::MIN));
    event
        .exdates
        .iter()
        .fold(set, |set, date| set.exdate(*date))
        .after(edge(from) - length - Duration::days(1))
        .before(edge(to) + Duration::days(2))
        .all(MAX_OCCURRENCES_PER_EVENT)
        .dates
}

/// The rrule crate only accepts UNTIL in UTC, while feeds also send plain dates and local times.
fn normalize_rule(rule: &str, all_day: bool) -> String {
    rule.to_ascii_uppercase()
        .split(';')
        .map(|part| match part.strip_prefix("UNTIL=") {
            Some(until) if until.len() == 8 => {
                format!(
                    "UNTIL={until}T{}Z",
                    if all_day { "000000" } else { "235959" }
                )
            }
            Some(until) if !until.ends_with('Z') => format!("UNTIL={until}Z"),
            _ => part.to_owned(),
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn localize(
    event: &RawEvent,
    start: DateTime<Tz>,
    all_day: bool,
    length: Duration,
) -> ExternalEvent {
    let local = |value: DateTime<Tz>| {
        if all_day {
            value.naive_utc()
        } else {
            value.with_timezone(&Ho_Chi_Minh).naive_local()
        }
    };
    let (begin, end) = (local(start), local(start + length));
    // The end is exclusive: an event ending at midnight does not occupy the next day.
    let last_day = (end - Duration::seconds(1)).date().max(begin.date());
    ExternalEvent {
        title: event.title.clone(),
        location: event.location.clone(),
        date: begin.date(),
        end_date: last_day,
        times: (!all_day).then(|| (begin.time(), end.time())),
    }
}

fn read_events(text: &str) -> Option<Vec<RawEvent>> {
    let unfolded = text
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    if !unfolded
        .trim_start()
        .to_ascii_uppercase()
        .starts_with("BEGIN:VCALENDAR")
    {
        return None;
    }
    let mut events = Vec::new();
    let mut current: Option<RawEvent> = None;
    // Depth of components nested in the event, such as VALARM, whose properties must be ignored.
    let mut nested = 0;
    for line in unfolded.lines() {
        let Some((name, params, value)) = split_property(line) else {
            continue;
        };
        let Some(event) = current.as_mut() else {
            if name == "BEGIN" && value.eq_ignore_ascii_case("VEVENT") {
                current = Some(RawEvent::default());
            }
            continue;
        };
        match name.as_str() {
            "BEGIN" => nested += 1,
            "END" if nested > 0 => nested -= 1,
            "END" => events.extend(current.take()),
            _ if nested > 0 => {}
            "UID" => event.uid = value.to_owned(),
            "SUMMARY" => event.title = unescape(value),
            "LOCATION" => event.location = Some(unescape(value)).filter(|text| !text.is_empty()),
            "DTSTART" => event.start = parse_time(value, params),
            "DTEND" => event.end = parse_time(value, params).map(|(time, _)| time),
            "RRULE" => event.rrule = Some(value.to_owned()),
            "EXDATE" => event.exdates.extend(
                value
                    .split(',')
                    .filter_map(|item| parse_time(item, params))
                    .map(|(time, _)| time),
            ),
            "RECURRENCE-ID" => {
                event.recurrence_id = parse_time(value, params).map(|(time, _)| time)
            }
            "STATUS" => event.cancelled = value.eq_ignore_ascii_case("CANCELLED"),
            _ => {}
        }
    }
    Some(events)
}

fn split_property(line: &str) -> Option<(String, &str, &str)> {
    let mut quoted = false;
    let colon = line.find(|c: char| {
        quoted ^= c == '"';
        c == ':' && !quoted
    })?;
    let (head, value) = (&line[..colon], &line[colon + 1..]);
    let (name, params) = head.split_once(';').unwrap_or((head, ""));
    Some((name.to_ascii_uppercase(), params, value.trim_end()))
}

fn parse_time(value: &str, params: &str) -> Option<(DateTime<Tz>, bool)> {
    let value = value.trim();
    if value.len() == 8 {
        let date = NaiveDate::parse_from_str(value, "%Y%m%d").ok()?;
        return Some((
            Tz::UTC.from_utc_datetime(&date.and_time(NaiveTime::MIN)),
            true,
        ));
    }
    let time = NaiveDateTime::parse_from_str(value.trim_end_matches('Z'), "%Y%m%dT%H%M%S").ok()?;
    // shortcut: Windows zone names (Outlook) fall back to Vietnam time; map them if users link foreign calendars.
    let zone: Tz = if value.ends_with('Z') {
        Tz::UTC
    } else {
        params
            .split(';')
            .find_map(|param| param.strip_prefix("TZID="))
            .and_then(|name| name.trim_matches('"').parse::<chrono_tz::Tz>().ok())
            .unwrap_or(Ho_Chi_Minh)
            .into()
    };
    zone.from_local_datetime(&time)
        .earliest()
        .map(|time| (time, false))
}

fn unescape(value: &str) -> String {
    let mut result = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n' | 'N') => result.push(' '),
                Some(other) => result.push(other),
                None => {}
            },
            c if c.is_control() => {}
            c => result.push(c),
        }
    }
    result.trim().to_owned()
}

/// One event of the calendar published by Daily Basis, in Vietnam time.
pub struct OutgoingEvent {
    pub uid: String,
    pub title: String,
    pub date: NaiveDate,
    /// `None` publishes an all-day event.
    pub times: Option<(NaiveTime, Option<NaiveTime>)>,
}

pub fn render_calendar(events: &[OutgoingEvent], now: DateTime<Utc>) -> String {
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".into(),
        "PRODID:-//Daily Basis//VI".into(),
        "X-WR-CALNAME:Daily Basis".into(),
    ];
    let stamp = now.format("%Y%m%dT%H%M%SZ");
    for event in events {
        lines.push("BEGIN:VEVENT".into());
        lines.push(format!("UID:{}@daily-basis", event.uid));
        lines.push(format!("DTSTAMP:{stamp}"));
        match event.times {
            Some((start, end)) => {
                let end = end
                    .filter(|end| *end > start)
                    .map_or(Duration::minutes(30), |end| end - start);
                let begin = event.date.and_time(start) - Duration::hours(7);
                lines.push(format!("DTSTART:{}Z", begin.format("%Y%m%dT%H%M%S")));
                lines.push(format!("DTEND:{}Z", (begin + end).format("%Y%m%dT%H%M%S")));
            }
            None => lines.push(format!(
                "DTSTART;VALUE=DATE:{}",
                event.date.format("%Y%m%d")
            )),
        }
        lines.push(format!("SUMMARY:{}", escape(&event.title)));
        lines.push("END:VEVENT".into());
    }
    lines.push("END:VCALENDAR".into());
    lines.iter().map(|line| fold(line) + "\r\n").collect()
}

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace(['\r', '\n'], "\\n")
}

/// RFC 5545 limits lines to 75 octets; continuation lines start with a space.
fn fold(line: &str) -> String {
    let mut result = String::with_capacity(line.len());
    let mut width = 0;
    for c in line.chars() {
        if width + c.len_utf8() > 74 {
            result.push_str("\r\n ");
            width = 1;
        }
        result.push(c);
        width += c.len_utf8();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }
    fn time(text: &str) -> NaiveTime {
        NaiveTime::parse_from_str(text, "%H:%M").unwrap()
    }
    fn parse(body: &str) -> Vec<ExternalEvent> {
        let text = format!("BEGIN:VCALENDAR\r\n{body}END:VCALENDAR\r\n");
        let mut events = parse_events(&text, day("2026-12-01"), day("2026-12-31")).unwrap();
        events.sort_by_key(|event| event.date);
        events
    }

    #[test]
    fn rejects_documents_that_are_not_calendars() {
        assert!(parse_events("<html></html>", day("2026-12-01"), day("2026-12-31")).is_none());
    }

    #[test]
    fn converts_zones_unfolds_lines_and_ignores_alarms() {
        let events = parse("BEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Họp nhóm\\, tu\r\n ần\r\nDTSTART;TZID=\"Asia/Tokyo\":20261225T010000\r\nDTEND;TZID=\"Asia/Tokyo\":20261225T020000\r\nBEGIN:VALARM\r\nSUMMARY:Sai\r\nEND:VALARM\r\nEND:VEVENT\r\n");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].title, "Họp nhóm, tuần");
        assert_eq!(events[0].date, day("2026-12-24"));
        assert_eq!(events[0].end_date, day("2026-12-24"));
        assert_eq!(events[0].times, Some((time("23:00"), time("00:00"))));
    }

    #[test]
    fn all_day_end_is_exclusive() {
        let events = parse("BEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Nghỉ\r\nDTSTART;VALUE=DATE:20261224\r\nDTEND;VALUE=DATE:20261226\r\nEND:VEVENT\r\n");
        assert_eq!(
            (events[0].date, events[0].end_date),
            (day("2026-12-24"), day("2026-12-25"))
        );
        assert_eq!(events[0].times, None);
    }

    #[test]
    fn expands_rules_with_exclusions_moves_and_cancellations() {
        let events = parse("BEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Học\r\nDTSTART;TZID=Asia/Ho_Chi_Minh:20251201T090000\r\nDTEND;TZID=Asia/Ho_Chi_Minh:20251201T100000\r\nRRULE:FREQ=WEEKLY;UNTIL=20261228\r\nEXDATE;TZID=Asia/Ho_Chi_Minh:20261207T090000\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Học bù\r\nRECURRENCE-ID;TZID=Asia/Ho_Chi_Minh:20261214T090000\r\nDTSTART;TZID=Asia/Ho_Chi_Minh:20261215T140000\r\nDTEND;TZID=Asia/Ho_Chi_Minh:20261215T150000\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nSTATUS:CANCELLED\r\nRECURRENCE-ID;TZID=Asia/Ho_Chi_Minh:20261228T090000\r\nDTSTART;TZID=Asia/Ho_Chi_Minh:20261228T090000\r\nEND:VEVENT\r\n");
        // 2025-12-01 is a Monday, so December 2026 Mondays are 7, 14, 21 and 28.
        assert_eq!(
            events
                .iter()
                .map(|event| (event.date, event.title.as_str()))
                .collect::<Vec<_>>(),
            [(day("2026-12-15"), "Học bù"), (day("2026-12-21"), "Học")]
        );
    }

    #[test]
    fn expands_yearly_all_day_rules() {
        let events = parse("BEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Sinh nhật\r\nDTSTART;VALUE=DATE:19991212\r\nRRULE:FREQ=YEARLY;UNTIL=20301212\r\nEND:VEVENT\r\n");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].date, day("2026-12-12"));
    }

    #[test]
    fn rendered_calendar_survives_a_round_trip() {
        let title = "Ôn thi; đọc chương 1, 2\nBEGIN:VEVENT và một tiêu đề đủ dài để phải ngắt dòng";
        let text = render_calendar(
            &[OutgoingEvent {
                uid: "1".into(),
                title: title.into(),
                date: day("2026-12-25"),
                times: Some((time("06:30"), None)),
            }],
            Utc::now(),
        );
        assert!(text.contains("DTSTART:20261224T233000Z"));
        assert!(text.split("\r\n").all(|line| line.len() <= 75));
        let events = parse_events(&text, day("2026-12-01"), day("2026-12-31")).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].title, title.replace('\n', " "));
        assert_eq!(events[0].date, day("2026-12-25"));
        assert_eq!(events[0].times, Some((time("06:30"), time("07:00"))));
    }
}
