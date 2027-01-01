const MILLIS_PER_SECOND: i64 = 1_000;
const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_DAY: i64 = 86_400;
const MIN_EPOCH_MILLIS: f64 = 1.0e12;
const MAX_EPOCH_MILLIS: f64 = 1.0e14;
const DAYS_FROM_CIVIL_ORIGIN: i64 = 719_468;
const DAYS_PER_ERA: i64 = 146_097;
const YEARS_PER_ERA: i64 = 400;

pub fn is_epoch_millis(value: f64) -> bool {
    (MIN_EPOCH_MILLIS..MAX_EPOCH_MILLIS).contains(&value)
}

fn civil_date(days_since_epoch: i64) -> (i64, i64, i64) {
    let shifted = days_since_epoch + DAYS_FROM_CIVIL_ORIGIN;
    let era = shifted.div_euclid(DAYS_PER_ERA);
    let day_of_era = shifted.rem_euclid(DAYS_PER_ERA);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * YEARS_PER_ERA + i64::from(month <= 2);
    (year, month, day)
}

pub fn utc_minute(epoch_millis: f64) -> String {
    let seconds = epoch_millis as i64 / MILLIS_PER_SECOND;
    let (year, month, day) = civil_date(seconds.div_euclid(SECONDS_PER_DAY));
    let second_of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    let hour = second_of_day / SECONDS_PER_HOUR;
    let minute = second_of_day % SECONDS_PER_HOUR / SECONDS_PER_MINUTE;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

pub fn readable_span(span_millis: f64) -> String {
    let hours = span_millis / (MILLIS_PER_SECOND * SECONDS_PER_HOUR) as f64;
    if hours < 48.0 {
        return format!("{hours:.1} hours");
    }
    format!("{:.1} days", hours / 24.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_epoch_millis_as_utc() {
        assert_eq!(utc_minute(1_798_785_720_000.0), "2027-01-01 06:42 UTC");
        assert_eq!(utc_minute(951_782_400_000.0), "2000-02-29 00:00 UTC");
        assert!(is_epoch_millis(1_798_788_120_000.0));
        assert!(!is_epoch_millis(59_831.3));
        assert_eq!(readable_span(8.0 * 3_600_000.0), "8.0 hours");
        assert_eq!(readable_span(72.0 * 3_600_000.0), "3.0 days");
    }
}
