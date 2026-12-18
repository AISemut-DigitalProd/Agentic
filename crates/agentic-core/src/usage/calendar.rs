const SECONDS_PER_DAY: u64 = 86_400;
const EPOCH_SHIFT_DAYS: u64 = 719_468;
const DAYS_PER_ERA: u64 = 146_097;
const YEARS_PER_ERA: u64 = 400;
const SECONDS_PER_HOUR: u64 = 3_600;
const SECONDS_PER_MINUTE: u64 = 60;

pub fn civil_date(unix_seconds: u64) -> String {
    let z = unix_seconds / SECONDS_PER_DAY + EPOCH_SHIFT_DAYS;
    let era = z / DAYS_PER_ERA;
    let doe = z - era * DAYS_PER_ERA;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * YEARS_PER_ERA + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn clock_time(unix_seconds: u64) -> String {
    let of_day = unix_seconds % SECONDS_PER_DAY;
    let hour = of_day / SECONDS_PER_HOUR;
    let minute = of_day % SECONDS_PER_HOUR / SECONDS_PER_MINUTE;
    let second = of_day % SECONDS_PER_MINUTE;
    format!("{hour:02}:{minute:02}:{second:02}")
}

#[cfg(test)]
mod tests {
    use super::{civil_date, clock_time};

    #[test]
    fn formats_date_and_time_in_utc() {
        assert_eq!(civil_date(86_399), "1970-01-01");
        assert_eq!(clock_time(3_723), "01:02:03");
    }
}
