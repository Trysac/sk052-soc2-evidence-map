//! Calendar dates as day counts, with no clock access.

use crate::Error;

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        _ => 28,
    }
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn digits(part: &str) -> Result<i64, Error> {
    if !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::InvalidDate);
    }
    part.parse::<i64>().map_err(|_| Error::InvalidDate)
}

/// Parses a `YYYY-MM-DD` date into days since 1970-01-01.
///
/// # Errors
///
/// Returns [`Error::InvalidDate`] for any other shape, a year outside 1970-9999 or a date that
/// does not exist.
pub fn parse_days(text: &str) -> Result<i64, Error> {
    let bytes = text.as_bytes();
    if !text.is_ascii() || bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(Error::InvalidDate);
    }
    let year = digits(&text[0..4])?;
    let month = digits(&text[5..7])?;
    let day = digits(&text[8..10])?;
    if !(1970..=9999).contains(&year) || !(1..=12).contains(&month) {
        return Err(Error::InvalidDate);
    }
    if !(1..=days_in_month(year, month)).contains(&day) {
        return Err(Error::InvalidDate);
    }
    Ok(days_from_civil(year, month, day))
}

/// Converts Unix seconds into days since 1970-01-01.
#[must_use]
pub fn today_from_unix(secs: u64) -> i64 {
    i64::try_from(secs / 86_400).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_neighbours() {
        assert_eq!(parse_days("1970-01-01"), Ok(0));
        let a = parse_days("2026-12-03").unwrap();
        let b = parse_days("2026-12-04").unwrap();
        assert_eq!(b - a, 1);
        assert_eq!(today_from_unix(86_400), 1);
    }

    #[test]
    fn leap_years() {
        assert!(parse_days("2028-02-29").is_ok());
        assert!(parse_days("2027-02-29").is_err());
        assert!(parse_days("2000-02-29").is_ok());
        assert!(parse_days("2100-02-29").is_err());
    }

    #[test]
    fn rejects_bad_shapes() {
        for text in [
            "",
            "2026-1-01",
            "abcd-ef-gh",
            "2026-13-01",
            "1969-12-31",
            "2026/12/03",
        ] {
            assert_eq!(parse_days(text), Err(Error::InvalidDate), "{text}");
        }
        assert_eq!(parse_days("２０２６-12-03"), Err(Error::InvalidDate));
    }
}
