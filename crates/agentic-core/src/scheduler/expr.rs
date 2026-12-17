pub const MIN_INTERVAL_SECS: u64 = 10;
pub const SECS_PER_DAY: i64 = 86_400;
pub const DAILY_PREFIX: &str = "daily:";
pub const SCHEDULE_FORMAT_ERROR: &str =
    "Use a schedule like 'every:30m', 'every:2h', or 'daily:09:00'.";
const EVERY_PREFIX: &str = "every:";
const SECS_PER_MINUTE: u64 = 60;
const SECS_PER_HOUR: u64 = 3_600;
const HOURS_PER_DAY: u32 = 24;
const MINUTES_PER_HOUR: u32 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    Every(u64),
    Daily { hour: u32, minute: u32 },
}

pub fn parse_schedule(expr: &str) -> Result<Schedule, String> {
    let text = expr.trim().to_ascii_lowercase();
    if let Some(rest) = text.strip_prefix(EVERY_PREFIX) {
        return parse_every(rest.trim());
    }
    if let Some(rest) = text.strip_prefix(DAILY_PREFIX) {
        return parse_daily(rest.trim());
    }
    Err(SCHEDULE_FORMAT_ERROR.into())
}

impl Schedule {
    pub fn next_after(&self, now: u64, utc_offset_secs: i64) -> u64 {
        match *self {
            Self::Every(secs) => now.saturating_add(secs),
            Self::Daily { hour, minute } => next_daily(now, utc_offset_secs, hour, minute),
        }
    }
}

fn parse_every(rest: &str) -> Result<Schedule, String> {
    let units = [
        ('m', SECS_PER_MINUTE, "Nm"),
        ('h', SECS_PER_HOUR, "Nh"),
        ('s', 1, "Ns"),
    ];
    for (suffix, scale, label) in units {
        let Some(count) = rest.strip_suffix(suffix) else {
            continue;
        };
        let count: u64 = count
            .trim()
            .parse()
            .map_err(|_| format!("Invalid every:{label} format"))?;
        let secs = if scale == 1 {
            count.max(MIN_INTERVAL_SECS)
        } else {
            count.max(1).saturating_mul(scale)
        };
        return Ok(Schedule::Every(secs));
    }
    Err(SCHEDULE_FORMAT_ERROR.into())
}

fn parse_daily(rest: &str) -> Result<Schedule, String> {
    let (hour, minute) = rest.split_once(':').ok_or(SCHEDULE_FORMAT_ERROR)?;
    let hour: u32 = hour.trim().parse().map_err(|_| SCHEDULE_FORMAT_ERROR)?;
    let minute: u32 = minute.trim().parse().map_err(|_| SCHEDULE_FORMAT_ERROR)?;
    if hour >= HOURS_PER_DAY || minute >= MINUTES_PER_HOUR {
        return Err(format!(
            "Invalid daily time {rest}; use HH:MM from 00:00 to 23:59."
        ));
    }
    Ok(Schedule::Daily { hour, minute })
}

fn next_daily(now: u64, utc_offset_secs: i64, hour: u32, minute: u32) -> u64 {
    let now = i64::try_from(now).unwrap_or(i64::MAX);
    let local_now = now.saturating_add(utc_offset_secs);
    let day_start = local_now - local_now.rem_euclid(SECS_PER_DAY);
    let at = i64::from(hour) * SECS_PER_HOUR as i64 + i64::from(minute) * SECS_PER_MINUTE as i64;
    let mut target = day_start + at;
    if target <= local_now {
        target += SECS_PER_DAY;
    }
    u64::try_from(target - utc_offset_secs).unwrap_or_default()
}
