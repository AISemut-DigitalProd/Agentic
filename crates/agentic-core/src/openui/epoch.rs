const SECONDS_EPOCH_MIN: f64 = 946_684_800.0;
const SECONDS_EPOCH_MAX: f64 = 4_102_444_800.0;
const MILLIS_PER_SECOND: f64 = 1000.0;
const SECONDS_PER_DAY: i64 = 86_400;
const SECONDS_PER_HOUR: i64 = 3600;
const SECONDS_PER_MINUTE: i64 = 60;
const DAYS_PER_ERA: i64 = 146_097;
const UNIX_EPOCH_DAY_OFFSET: i64 = 719_468;

pub(super) fn epoch_label(raw: f64) -> Option<String> {
    let seconds = if raw >= SECONDS_EPOCH_MIN * MILLIS_PER_SECOND {
        raw / MILLIS_PER_SECOND
    } else {
        raw
    };
    if !(SECONDS_EPOCH_MIN..=SECONDS_EPOCH_MAX).contains(&seconds) {
        return None;
    }
    let total = seconds as i64;
    let days = total.div_euclid(SECONDS_PER_DAY);
    let remainder = total.rem_euclid(SECONDS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    let hour = remainder / SECONDS_PER_HOUR;
    let minute = remainder % SECONDS_PER_HOUR / SECONDS_PER_MINUTE;
    if hour == 0 && minute == 0 {
        return Some(format!("{year:04}-{month:02}-{day:02}"));
    }
    Some(format!(
        "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}"
    ))
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + UNIX_EPOCH_DAY_OFFSET;
    let era = shifted.div_euclid(DAYS_PER_ERA);
    let day_of_era = shifted.rem_euclid(DAYS_PER_ERA);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::epoch_label;

    #[test]
    fn millisecond_and_second_timestamps_become_dates() {
        assert_eq!(
            epoch_label(1_767_225_600_000.0).as_deref(),
            Some("2026-01-01")
        );
        assert_eq!(
            epoch_label(1_767_229_200.0).as_deref(),
            Some("2026-01-01 01:00")
        );
    }

    #[test]
    fn small_numbers_stay_numbers() {
        assert_eq!(epoch_label(2024.0), None);
        assert_eq!(epoch_label(47_903.5), None);
    }
}
