const LOCAL_UTC_OFFSET_SECS: u64 = 7 * 3600;
const SECS_PER_DAY: u64 = 86_400;
const DAYS_FROM_CIVIL_EPOCH_SHIFT: i64 = 719_468;
const DAYS_PER_ERA: i64 = 146_097;
const YEARS_PER_ERA: i64 = 400;

pub fn today_ymd(now_secs: u64) -> String {
    let days = ((now_secs + LOCAL_UTC_OFFSET_SECS) / SECS_PER_DAY) as i64;
    let shifted = days + DAYS_FROM_CIVIL_EPOCH_SHIFT;
    let era = shifted.div_euclid(DAYS_PER_ERA);
    let day_of_era = (shifted - era * DAYS_PER_ERA) as u64;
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
    let year = year_of_era as i64 + era * YEARS_PER_ERA + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
