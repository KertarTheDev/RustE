//! Authored bounded Retry-After parsing: RFC 9110 §§5.6.7, 10.2.3.
//! No ambient timezone, new dependency, provider text or credential retention.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use ureq::http::HeaderMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum RetryDelay {
    #[default]
    Absent,
    Wait(Duration),
    Invalid,
}
impl RetryDelay {
    pub(crate) fn hint(self) -> Option<Duration> {
        if let Self::Wait(value) = self {
            Some(value)
        } else {
            None
        }
    }
}
pub(crate) fn delay(headers: &HeaderMap, now: SystemTime) -> RetryDelay {
    let (key, scale) = if headers.contains_key("retry-after-ms") {
        ("retry-after-ms", 1)
    } else {
        ("retry-after", 1000)
    };
    let mut values = headers.get_all(key).iter();
    let Some(value) = values.next() else {
        return RetryDelay::Absent;
    };
    if values.next().is_some() {
        return RetryDelay::Invalid;
    }
    let Some(value) = value.to_str().ok().map(|s| s.trim_matches([' ', '\t'])) else {
        return RetryDelay::Invalid;
    };
    if value.len() > 128 || value.is_empty() {
        return RetryDelay::Invalid;
    }
    if let Some(ms) = decimal_ms(value, scale) {
        return RetryDelay::Wait(Duration::from_millis(ms));
    }
    if key == "retry-after-ms" {
        return RetryDelay::Invalid;
    }
    let Some(now_ms) = unix_ms(now) else {
        return RetryDelay::Invalid;
    };
    let Some(date) = http_date(value, now_ms.div_euclid(1000)) else {
        return RetryDelay::Invalid;
    };
    let ms = (i128::from(date) * 1000 - now_ms).max(0);
    match u64::try_from(ms) {
        Ok(ms) => RetryDelay::Wait(Duration::from_millis(ms)),
        Err(_) => RetryDelay::Invalid,
    }
}
fn decimal_ms(value: &str, scale: u64) -> Option<u64> {
    let (whole, fraction) = value.split_once('.').map_or((value, ""), |(a, b)| (a, b));
    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || !fraction.bytes().all(|b| b.is_ascii_digit())
        || value.ends_with('.')
    {
        return None;
    }
    let mut ms = whole.parse::<u64>().ok()?.checked_mul(scale)?;
    let digits = if scale == 1000 { 3 } else { 0 };
    for index in 0..digits {
        ms = ms.checked_add(
            u64::from(fraction.as_bytes().get(index).copied().unwrap_or(b'0') - b'0')
                * 10_u64.pow((digits - index - 1) as u32),
        )?;
    }
    if fraction
        .as_bytes()
        .get(digits..)
        .is_some_and(|tail| tail.iter().any(|b| *b != b'0'))
    {
        ms = ms.checked_add(1)?;
    }
    Some(ms)
}
fn unix_ms(now: SystemTime) -> Option<i128> {
    match now.duration_since(UNIX_EPOCH) {
        Ok(d) => i128::try_from(d.as_millis()).ok(),
        Err(e) => i128::try_from(e.duration().as_millis())
            .ok()
            .map(|n| -n - i128::from(e.duration().subsec_nanos() % 1_000_000 != 0)),
    }
}
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const LONG_DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
fn month_days(year: i64, month: i64) -> i64 {
    match month {
        2 => {
            if leap(year) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
fn year_days(year: i64) -> i64 {
    if leap(year) { 366 } else { 365 }
}
fn start_year(year: i64) -> i64 {
    let n = year - 1;
    let before = n * 365 + n / 4 - n / 100 + n / 400;
    // Gregorian days before 1970-01-01.
    before - 719162
}
fn calendar(seconds: i128) -> Option<(i64, i64, i64, i64, i64, i64)> {
    let days = i64::try_from(seconds.div_euclid(86400)).ok()?;
    if days < start_year(1) || days >= start_year(10000) {
        return None;
    }
    let mut year = 1970;
    while days < start_year(year) {
        year -= 1;
    }
    while days >= start_year(year) + year_days(year) {
        year += 1;
    }
    let mut day = days - start_year(year);
    let mut month = 1;
    while day >= month_days(year, month) {
        day -= month_days(year, month);
        month += 1;
    }
    let time = seconds.rem_euclid(86400) as i64;
    Some((year, month, day + 1, time / 3600, time / 60 % 60, time % 60))
}
fn number(text: &str) -> Option<i64> {
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}
fn time(text: &str) -> Option<(i64, i64, i64)> {
    if text.len() != 8 || &text[2..3] != ":" || &text[5..6] != ":" {
        return None;
    }
    let (hour, minute, second) = (
        number(&text[..2])?,
        number(&text[3..5])?,
        number(&text[6..])?,
    );
    (hour < 24 && minute < 60 && second <= 60).then_some((hour, minute, second))
}
fn month(text: &str) -> Option<i64> {
    MONTHS.iter().position(|m| *m == text).map(|n| n as i64 + 1)
}
fn http_date(text: &str, now: i128) -> Option<i64> {
    if !text.is_ascii() {
        return None;
    }
    let (weekday, year, month, day, clock) = if text.len() == 29
        && &text[3..5] == ", "
        && &text[7..8] == " "
        && &text[11..12] == " "
        && &text[16..17] == " "
        && &text[25..] == " GMT"
    {
        (
            DAYS.iter().position(|d| *d == &text[..3])?,
            number(&text[12..16])?,
            month(&text[8..11])?,
            number(&text[5..7])?,
            time(&text[17..25])?,
        )
    } else if let Some((weekday, rest)) = text.split_once(", ") {
        if rest.len() != 22
            || &rest[2..3] != "-"
            || &rest[6..7] != "-"
            || &rest[9..10] != " "
            || &rest[18..] != " GMT"
        {
            return None;
        }
        let weekday = LONG_DAYS.iter().position(|d| *d == weekday)?;
        let month = month(&rest[3..6])?;
        let day = number(&rest[..2])?;
        let clock = time(&rest[10..18])?;
        let current = calendar(now)?;
        let boundary = (
            current.0 + 50,
            current.1,
            current.2,
            current.3,
            current.4,
            current.5,
        );
        let mut year = (boundary.0 / 100) * 100 + number(&rest[7..9])?;
        if (year, month, day, clock.0, clock.1, clock.2) > boundary {
            year -= 100;
        }
        (weekday, year, month, day, clock)
    } else {
        if text.len() != 24
            || &text[3..4] != " "
            || &text[7..8] != " "
            || &text[10..11] != " "
            || &text[19..20] != " "
        {
            return None;
        }
        (
            DAYS.iter().position(|d| *d == &text[..3])?,
            number(&text[20..])?,
            month(&text[4..7])?,
            number(text[8..10].strip_prefix(' ').unwrap_or(&text[8..10]))?,
            time(&text[11..19])?,
        )
    };
    if !(1900..=9999).contains(&year) || day < 1 || day > month_days(year, month) {
        return None;
    }
    let days = start_year(year) + (1..month).map(|m| month_days(year, m)).sum::<i64>() + day - 1;
    if (days + 4).rem_euclid(7) != weekday as i64 {
        return None;
    }
    Some(days * 86400 + clock.0 * 3600 + clock.1 * 60 + clock.2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_calendar_vectors_cover_leap_centuries_old_dates_and_the_rfc850_horizon() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/http_retry_dates.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let offset = case["now_ms"].as_i64().unwrap();
            let now = if offset >= 0 {
                UNIX_EPOCH + Duration::from_millis(offset as u64)
            } else {
                UNIX_EPOCH - Duration::from_millis(offset.unsigned_abs())
            };
            let mut headers = HeaderMap::new();
            headers.insert(
                "retry-after",
                case["header"].as_str().unwrap().parse().unwrap(),
            );
            assert_eq!(
                delay(&headers, now),
                RetryDelay::Wait(Duration::from_millis(case["expected_ms"].as_u64().unwrap())),
                "{case}"
            );
        }
        let mut headers = HeaderMap::new();
        headers.insert(
            "retry-after",
            "Thu, 01 Jan 1970 00:00:00 GMT".parse().unwrap(),
        );
        assert_eq!(
            delay(&headers, UNIX_EPOCH - Duration::from_micros(1)),
            RetryDelay::Wait(Duration::from_millis(1))
        );
    }
    fn hint(key: &str, value: &str, now: u64) -> RetryDelay {
        let mut h = HeaderMap::new();
        h.insert(
            key.parse::<ureq::http::HeaderName>().unwrap(),
            value.parse().unwrap(),
        );
        delay(&h, UNIX_EPOCH + Duration::from_secs(now))
    }
    #[test]
    fn retry_delays_round_up_and_never_truncate_large_or_invalid_hints() {
        for (key, text, ms) in [
            ("retry-after", "0", 0),
            ("retry-after", "1.0001", 1001),
            ("retry-after-ms", "0.1", 1),
            ("retry-after-ms", "150.01", 151),
            ("retry-after", "120", 120000),
        ] {
            assert_eq!(
                hint(key, text, 0),
                RetryDelay::Wait(Duration::from_millis(ms))
            );
        }
        for text in [
            "",
            "-1",
            "NaN",
            "inf",
            "1second",
            ".5",
            "1.",
            "1e2",
            "999999999999999999999999999",
        ] {
            assert_eq!(hint("retry-after", text, 0), RetryDelay::Invalid, "{text}");
        }
        let mut h = HeaderMap::new();
        h.append("retry-after", "0".parse().unwrap());
        h.append("retry-after", "60".parse().unwrap());
        assert_eq!(delay(&h, UNIX_EPOCH), RetryDelay::Invalid);
        h.clear();
        h.insert("retry-after", "2".parse().unwrap());
        h.insert("retry-after-ms", "25.1".parse().unwrap());
        assert_eq!(
            delay(&h, UNIX_EPOCH),
            RetryDelay::Wait(Duration::from_millis(26))
        );
    }
    #[test]
    fn http_date_formats_share_utc_and_validate_calendar_weekday_and_future_century() {
        let when = 784111777;
        for text in [
            "Sun, 06 Nov 1994 08:49:37 GMT",
            "Sunday, 06-Nov-94 08:49:37 GMT",
            "Sun Nov  6 08:49:37 1994",
        ] {
            assert_eq!(
                hint("retry-after", text, when - 1),
                RetryDelay::Wait(Duration::from_secs(1)),
                "{text}"
            );
            assert_eq!(
                hint("retry-after", text, when + 1),
                RetryDelay::Wait(Duration::ZERO)
            );
        }
        for text in [
            "Mon, 06 Nov 1994 08:49:37 GMT",
            "Sun, 31 Feb 1994 08:49:37 GMT",
            "Sun, 06 Nov 1994 24:00:00 GMT",
            "Sun, 06 Nov 1994 08:49:37 UTC",
            "Sun, 06 Nov 1994 08:49:37 GMT extra",
            "💻, 06 Nov 1994 08:49:37 GMT",
            "Mon, 01 Jan 0001 12:00:00 GMT",
            "Mon Jan  1 12:00:00 0001",
        ] {
            assert_eq!(
                hint("retry-after", text, when),
                RetryDelay::Invalid,
                "{text}"
            );
        }
        assert_eq!(
            http_date("Friday, 06-Nov-26 08:49:37 GMT", i128::from(when)),
            http_date("Fri, 06 Nov 2026 08:49:37 GMT", i128::from(when))
        );
        assert_eq!(calendar(0), Some((1970, 1, 1, 0, 0, 0)));
        assert_eq!(calendar(-1), Some((1969, 12, 31, 23, 59, 59)));
    }
}
