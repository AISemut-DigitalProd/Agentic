use crate::scheduler::ClockPort;
use crate::usage::{civil_date, clock_time};

const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_MINUTE: i64 = 60;
const HOUR_MINUTE_LEN: usize = 5;

pub fn local_date_time(clock: &dyn ClockPort) -> String {
    format_local_date_time(clock.now_unix(), clock.utc_offset_secs())
}

pub fn format_local_date_time(unix_seconds: u64, offset_secs: i64) -> String {
    let local = unix_seconds.saturating_add_signed(offset_secs);
    let time = clock_time(local);
    format!(
        "{} {} (UTC{})",
        civil_date(local),
        &time[..HOUR_MINUTE_LEN],
        utc_offset_label(offset_secs)
    )
}

fn utc_offset_label(offset_secs: i64) -> String {
    let sign = if offset_secs < 0 { '-' } else { '+' };
    let magnitude = offset_secs.abs();
    let hours = magnitude / SECONDS_PER_HOUR;
    let minutes = magnitude % SECONDS_PER_HOUR / SECONDS_PER_MINUTE;
    format!("{sign}{hours:02}:{minutes:02}")
}
