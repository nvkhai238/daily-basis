use chrono::{Datelike, NaiveDate};

const PI: f64 = std::f64::consts::PI;
const TIME_ZONE: f64 = 7.0;
const CAN: [&str; 10] = [
    "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý",
];
const CHI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];
const SOLAR_TERMS: [&str; 24] = [
    "Xuân phân",
    "Thanh minh",
    "Cốc vũ",
    "Lập hạ",
    "Tiểu mãn",
    "Mang chủng",
    "Hạ chí",
    "Tiểu thử",
    "Đại thử",
    "Lập thu",
    "Xử thử",
    "Bạch lộ",
    "Thu phân",
    "Hàn lộ",
    "Sương giáng",
    "Lập đông",
    "Tiểu tuyết",
    "Đại tuyết",
    "Đông chí",
    "Tiểu hàn",
    "Đại hàn",
    "Lập xuân",
    "Vũ thủy",
    "Kinh trập",
];
const HOURS: [&str; 12] = [
    "Tý (23:00–01:00)",
    "Sửu (01:00–03:00)",
    "Dần (03:00–05:00)",
    "Mão (05:00–07:00)",
    "Thìn (07:00–09:00)",
    "Tỵ (09:00–11:00)",
    "Ngọ (11:00–13:00)",
    "Mùi (13:00–15:00)",
    "Thân (15:00–17:00)",
    "Dậu (17:00–19:00)",
    "Tuất (19:00–21:00)",
    "Hợi (21:00–23:00)",
];
const GOOD_HOURS: [[usize; 6]; 6] = [
    [0, 1, 3, 6, 8, 9],
    [2, 3, 5, 8, 10, 11],
    [0, 1, 4, 5, 7, 10],
    [0, 2, 3, 6, 7, 9],
    [2, 4, 5, 8, 9, 11],
    [1, 3, 4, 7, 10, 11],
];
const GOOD_DAY_CHI: [[usize; 6]; 6] = [
    [0, 1, 3, 6, 8, 9],
    [2, 3, 5, 8, 10, 11],
    [0, 1, 4, 5, 7, 10],
    [2, 3, 6, 7, 9, 0],
    [4, 5, 8, 9, 11, 2],
    [0, 1, 7, 8, 10, 11],
];

#[derive(Clone, Debug, PartialEq)]
pub struct LunarDate {
    pub day: i32,
    pub month: i32,
    pub year: i32,
    pub is_leap_month: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AlmanacDay {
    pub solar_date: NaiveDate,
    pub lunar: LunarDate,
    pub can_chi_day: String,
    pub can_chi_month: String,
    pub can_chi_year: String,
    pub is_hoang_dao: bool,
    pub hoang_dao_hours: Vec<&'static str>,
    pub solar_term: &'static str,
    pub should_do: Vec<&'static str>,
    pub avoid: Vec<&'static str>,
}

pub fn solar_to_lunar(date: NaiveDate) -> LunarDate {
    let day_number = jd_from_date(date.day() as i32, date.month() as i32, date.year());
    let k = ((day_number as f64 - 2415021.076998695) / 29.530588853).floor() as i32;
    let mut month_start = new_moon_day(k + 1);
    if month_start > day_number {
        month_start = new_moon_day(k);
    }
    let mut a11 = lunar_month_11(date.year(), TIME_ZONE);
    let mut b11 = a11;
    let lunar_year;
    if a11 >= month_start {
        lunar_year = date.year();
        a11 = lunar_month_11(date.year() - 1, TIME_ZONE);
    } else {
        lunar_year = date.year() + 1;
        b11 = lunar_month_11(date.year() + 1, TIME_ZONE);
    }
    let lunar_day = day_number - month_start + 1;
    let diff = ((month_start - a11) as f64 / 29.0).floor() as i32;
    let mut lunar_month = diff + 11;
    let mut is_leap = false;
    if b11 - a11 > 365 {
        let leap_diff = leap_month_offset(a11, TIME_ZONE);
        if diff >= leap_diff {
            lunar_month = diff + 10;
            if diff == leap_diff {
                is_leap = true;
            }
        }
    }
    let year = if lunar_month > 12 {
        lunar_month -= 12;
        lunar_year
    } else if lunar_month >= 11 && diff < 4 {
        lunar_year - 1
    } else {
        lunar_year
    };
    LunarDate {
        day: lunar_day,
        month: lunar_month,
        year,
        is_leap_month: is_leap,
    }
}

pub fn lunar_to_solar(day: i32, month: i32, year: i32, is_leap_month: bool) -> Option<NaiveDate> {
    if !(1..=30).contains(&day) || !(1..=12).contains(&month) {
        return None;
    }
    let (a11, b11) = if month < 11 {
        (
            lunar_month_11(year - 1, TIME_ZONE),
            lunar_month_11(year, TIME_ZONE),
        )
    } else {
        (
            lunar_month_11(year, TIME_ZONE),
            lunar_month_11(year + 1, TIME_ZONE),
        )
    };
    let k = ((a11 as f64 - 2415021.076998695) / 29.530588853 + 0.5).floor() as i32;
    let mut off = month - 11;
    if off < 0 {
        off += 12;
    }
    let mut leap_off = 0;
    if b11 - a11 > 365 {
        let leap_off_found = leap_month_offset(a11, TIME_ZONE);
        let leap_month = leap_off_found - 2;
        let leap_month = if leap_month < 0 {
            leap_month + 12
        } else {
            leap_month
        };
        if is_leap_month && month != leap_month {
            return None;
        }
        if is_leap_month || off >= leap_off_found {
            leap_off = 1;
        }
    } else if is_leap_month {
        return None;
    }
    let month_start = new_moon_day(k + off + leap_off);
    date_from_jd(month_start + day - 1)
}

pub fn almanac(date: NaiveDate) -> AlmanacDay {
    let lunar = solar_to_lunar(date);
    let jd = jd_from_date(date.day() as i32, date.month() as i32, date.year());
    let day_can = (jd + 9).rem_euclid(10) as usize;
    let day_chi = (jd + 1).rem_euclid(12) as usize;
    let month_can = (lunar.year * 12 + lunar.month + 3).rem_euclid(10) as usize;
    let month_chi = (lunar.month + 1).rem_euclid(12) as usize;
    let year_can = (lunar.year + 6).rem_euclid(10) as usize;
    let year_chi = (lunar.year + 8).rem_euclid(12) as usize;
    let month_group = (lunar.month - 1).rem_euclid(6) as usize;
    let auspicious = GOOD_DAY_CHI[month_group].contains(&day_chi);
    let hours = GOOD_HOURS[day_chi % 6]
        .iter()
        .map(|hour| HOURS[*hour])
        .collect();
    let longitude = sun_longitude(jd as f64 - 0.5 - TIME_ZONE / 24.0);
    let term_index = (longitude / 15.0).floor() as usize;
    AlmanacDay {
        solar_date: date,
        lunar,
        can_chi_day: format!("{} {}", CAN[day_can], CHI[day_chi]),
        can_chi_month: format!("{} {}", CAN[month_can], CHI[month_chi]),
        can_chi_year: format!("{} {}", CAN[year_can], CHI[year_chi]),
        is_hoang_dao: auspicious,
        hoang_dao_hours: hours,
        solar_term: SOLAR_TERMS[term_index],
        should_do: if auspicious {
            vec!["Gặp gỡ", "Cầu an", "Khởi sự"]
        } else {
            vec!["Sắp xếp công việc", "Nghỉ ngơi"]
        },
        avoid: if auspicious {
            vec!["Nóng vội", "Quá sức"]
        } else {
            vec!["Việc trọng đại", "Tranh luận"]
        },
    }
}

fn jd_from_date(day: i32, month: i32, year: i32) -> i32 {
    let a = (14 - month) / 12;
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;
    let mut jd = day + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045;
    if jd < 2299161 {
        jd = day + (153 * m + 2) / 5 + 365 * y + y / 4 - 32083;
    }
    jd
}
fn date_from_jd(jd: i32) -> Option<NaiveDate> {
    let a = if jd >= 2299161 {
        jd + 32044
    } else {
        jd + 32082
    };
    let c = if jd >= 2299161 {
        (4 * a + 3) / 146097
    } else {
        0
    };
    let d = a - (146097 * c) / 4;
    let e = (4 * d + 3) / 1461;
    let f = d - (1461 * e) / 4;
    let g = (5 * f + 2) / 153;
    let day = f - (153 * g + 2) / 5 + 1;
    let month = g + 3 - 12 * (g / 10);
    let year = 100 * c + e - 4800 + g / 10;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32)
}
fn new_moon_day(k: i32) -> i32 {
    (new_moon(k) + 0.5 + TIME_ZONE / 24.0).floor() as i32
}
fn new_moon(k: i32) -> f64 {
    let t = k as f64 / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;
    let jd1 = 2415020.75933 + 29.53058868 * k as f64 + 0.0001178 * t2 - 0.000000155 * t3
        + 0.00033 * (166.56 + 132.87 * t - 0.009173 * t2) * dr;
    let m = 359.2242 + 29.10535608 * k as f64 - 0.0000333 * t2 - 0.00000347 * t3;
    let mp = 306.0253 + 385.81691806 * k as f64 + 0.0107306 * t2 + 0.00001236 * t3;
    let f = 21.2964 + 390.67050646 * k as f64 - 0.0016528 * t2 - 0.00000239 * t3;
    let c1 = (0.1734 - 0.000393 * t) * (m * dr).sin() + 0.0021 * (2.0 * m * dr).sin()
        - 0.4068 * (mp * dr).sin()
        + 0.0161 * (2.0 * mp * dr).sin()
        - 0.0004 * (3.0 * mp * dr).sin()
        + 0.0104 * (2.0 * f * dr).sin()
        - 0.0051 * ((m + mp) * dr).sin()
        - 0.0074 * ((m - mp) * dr).sin()
        + 0.0004 * ((2.0 * f + m) * dr).sin()
        - 0.0004 * ((2.0 * f - m) * dr).sin()
        - 0.0006 * ((2.0 * f + mp) * dr).sin()
        + 0.0010 * ((2.0 * f - mp) * dr).sin()
        + 0.0005 * ((2.0 * mp + m) * dr).sin();
    let delta = if t < -11.0 {
        0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3
    } else {
        -0.000278 + 0.000265 * t + 0.000262 * t2
    };
    jd1 + c1 - delta
}
fn sun_longitude(jdn: f64) -> f64 {
    let t = (jdn - 2451545.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.52910 + 35999.05030 * t - 0.0001559 * t2 - 0.00000048 * t * t2;
    let l0 = 280.46645 + 36000.76983 * t + 0.0003032 * t2;
    let dl = (1.914600 - 0.004817 * t - 0.000014 * t2) * (m * dr).sin()
        + (0.019993 - 0.000101 * t) * (2.0 * m * dr).sin()
        + 0.000290 * (3.0 * m * dr).sin();
    (l0 + dl).rem_euclid(360.0)
}
fn get_sun_longitude(day_number: i32, time_zone: f64) -> i32 {
    (sun_longitude(day_number as f64 - 0.5 - time_zone / 24.0) / 30.0).floor() as i32
}
fn lunar_month_11(year: i32, time_zone: f64) -> i32 {
    let off = jd_from_date(31, 12, year) - 2415021;
    let k = (off as f64 / 29.530588853).floor() as i32;
    let mut nm = new_moon_day(k);
    let sun = get_sun_longitude(nm, time_zone);
    if sun >= 9 {
        nm = new_moon_day(k - 1);
    }
    nm
}
fn leap_month_offset(a11: i32, time_zone: f64) -> i32 {
    let k = ((a11 as f64 - 2415021.076998695) / 29.530588853 + 0.5).floor() as i32;
    let mut i = 1;
    let mut arc = get_sun_longitude(new_moon_day(k + i), time_zone);
    loop {
        let last = arc;
        i += 1;
        arc = get_sun_longitude(new_moon_day(k + i), time_zone);
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_vietnamese_lunar_dates_round_trip() {
        let tet = NaiveDate::from_ymd_opt(2024, 2, 10).unwrap();
        assert_eq!(
            solar_to_lunar(tet),
            LunarDate {
                day: 1,
                month: 1,
                year: 2024,
                is_leap_month: false
            }
        );
        assert_eq!(lunar_to_solar(1, 1, 2024, false), Some(tet));
        assert_eq!(
            solar_to_lunar(NaiveDate::from_ymd_opt(2023, 1, 22).unwrap()).day,
            1
        );
    }
    #[test]
    fn leap_month_is_detected_and_converts_back() {
        let lunar = solar_to_lunar(NaiveDate::from_ymd_opt(2023, 3, 22).unwrap());
        assert_eq!(
            (lunar.day, lunar.month, lunar.year, lunar.is_leap_month),
            (1, 2, 2023, true)
        );
        assert_eq!(
            lunar_to_solar(1, 2, 2023, true),
            Some(NaiveDate::from_ymd_opt(2023, 3, 22).unwrap())
        );
    }
    #[test]
    fn solar_lunar_conversion_round_trips_all_days_across_leap_cycles() {
        for year in 2000..=2030 {
            let mut date = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
            while date.year() == year {
                let lunar = solar_to_lunar(date);
                assert_eq!(
                    lunar_to_solar(lunar.day, lunar.month, lunar.year, lunar.is_leap_month),
                    Some(date),
                    "failed conversion for {date}"
                );
                date = match date.succ_opt() {
                    Some(next) => next,
                    None => break,
                };
            }
        }
    }

    #[test]
    fn rejects_invalid_lunar_dates_and_nonexistent_leap_months() {
        assert_eq!(lunar_to_solar(0, 1, 2024, false), None);
        assert_eq!(lunar_to_solar(1, 13, 2024, false), None);
        assert_eq!(lunar_to_solar(1, 1, 2024, true), None);
    }

    #[test]
    fn almanac_has_can_chi_hours_and_solar_term() {
        let data = almanac(NaiveDate::from_ymd_opt(2024, 2, 10).unwrap());
        assert_eq!(data.can_chi_year, "Giáp Thìn");
        assert_eq!(data.hoang_dao_hours.len(), 6);
        assert!(!data.solar_term.is_empty());
        assert!(!data.should_do.is_empty() && !data.avoid.is_empty());
    }
}
