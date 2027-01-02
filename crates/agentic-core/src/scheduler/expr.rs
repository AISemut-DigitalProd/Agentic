pub const MIN_INTERVAL_SECS: u64 = 10;
pub const SECS_PER_DAY: i64 = 86_400;
pub const DAILY_PREFIX: &str = "daily:";
pub const WEEKLY_PREFIX: &str = "weekly:";
pub const DAYS_PREFIX: &str = "days:";
pub const SCHEDULE_FORMAT_ERROR: &str =
    "Use a schedule like 'every:30m', 'every:2h', 'daily:09:00', or 'weekly:mon,wed,fri@09:00'.";
const EVERY_PREFIX: &str = "every:";
const SECS_PER_MINUTE: u64 = 60;
const SECS_PER_HOUR: u64 = 3_600;
const HOURS_PER_DAY: u32 = 24;
const MINUTES_PER_HOUR: u32 = 60;
const DAYS_IN_WEEK: i64 = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Schedule {
    Every(u64),
    Daily { hour: u32, minute: u32 },
    Weekly { days: u8, times: Vec<(u32, u32)> },
}

pub fn parse_schedule(expr: &str) -> Result<Schedule, String> {
    let text = expr.trim().to_ascii_lowercase();
    if let Some(rest) = text.strip_prefix(EVERY_PREFIX) {
        return parse_every(rest.trim());
    }
    if let Some(rest) = text.strip_prefix(DAILY_PREFIX) {
        return parse_daily(rest.trim());
    }
    if let Some(rest) = text
        .strip_prefix(WEEKLY_PREFIX)
        .or_else(|| text.strip_prefix(DAYS_PREFIX))
    {
        return parse_weekly(rest.trim());
    }
    Err(SCHEDULE_FORMAT_ERROR.into())
}

impl Schedule {
    pub fn next_after(&self, now: u64, utc_offset_secs: i64) -> u64 {
        match self {
            Self::Every(secs) => now.saturating_add(*secs),
            Self::Daily { hour, minute } => next_daily(now, utc_offset_secs, *hour, *minute),
            Self::Weekly { days, times } => next_weekly(now, utc_offset_secs, *days, times),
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

fn parse_hhmm(raw: &str) -> Result<(u32, u32), String> {
    let (hour, minute) = raw.split_once(':').ok_or(SCHEDULE_FORMAT_ERROR)?;
    let hour: u32 = hour.trim().parse().map_err(|_| SCHEDULE_FORMAT_ERROR)?;
    let minute: u32 = minute.trim().parse().map_err(|_| SCHEDULE_FORMAT_ERROR)?;
    if hour >= HOURS_PER_DAY || minute >= MINUTES_PER_HOUR {
        return Err(format!(
            "Invalid daily time {raw}; use HH:MM from 00:00 to 23:59."
        ));
    }
    Ok((hour, minute))
}

fn parse_daily(rest: &str) -> Result<Schedule, String> {
    let (hour, minute) = parse_hhmm(rest)?;
    Ok(Schedule::Daily { hour, minute })
}

fn parse_day_index(token: &str) -> Option<u8> {
    match token.trim() {
        "mon" | "monday" | "sen" | "senin" => Some(0),
        "tue" | "tues" | "tuesday" | "sel" | "selasa" => Some(1),
        "wed" | "wednesday" | "rab" | "rabu" => Some(2),
        "thu" | "thur" | "thurs" | "thursday" | "kam" | "kamis" => Some(3),
        "fri" | "friday" | "jum" | "jumat" => Some(4),
        "sat" | "saturday" | "sab" | "sabtu" => Some(5),
        "sun" | "sunday" | "min" | "minggu" => Some(6),
        "weekdays" => Some(0b001_1111 | 0x80),
        "weekend" => Some(0b110_0000 | 0x80),
        _ => None,
    }
}

fn parse_weekly(rest: &str) -> Result<Schedule, String> {
    let (days_part, times_part) = rest.split_once('@').ok_or_else(|| {
        "Use weekly:mon,wed,fri@09:00 (days separated by commas, '@' before HH:MM).".to_string()
    })?;
    let mut days: u8 = 0;
    for raw in days_part.split(',') {
        let token = raw.trim();
        if token.is_empty() {
            continue;
        }
        let Some(idx) = parse_day_index(token) else {
            return Err(format!(
                "Unknown weekday '{token}'. Use mon, tue, wed, thu, fri, sat, or sun."
            ));
        };
        if idx & 0x80 != 0 {
            days |= idx & 0x7f;
        } else {
            days |= 1 << idx;
        }
    }
    if days == 0 {
        return Err("Select at least one weekday.".into());
    }
    let mut times: Vec<(u32, u32)> = Vec::new();
    for raw in times_part.split(',') {
        let token = raw.trim();
        if token.is_empty() {
            continue;
        }
        times.push(parse_hhmm(token)?);
    }
    if times.is_empty() {
        return Err("Provide at least one time (HH:MM).".into());
    }
    times.sort_unstable();
    times.dedup();
    Ok(Schedule::Weekly { days, times })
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

fn next_weekly(now: u64, utc_offset_secs: i64, days: u8, times: &[(u32, u32)]) -> u64 {
    if days == 0 || times.is_empty() {
        return now.saturating_add(SECS_PER_HOUR);
    }
    let now_i = i64::try_from(now).unwrap_or(i64::MAX);
    let local_now = now_i.saturating_add(utc_offset_secs);
    let day_index = local_now.div_euclid(SECS_PER_DAY);
    let day_start = day_index * SECS_PER_DAY;
    let today_dow = (day_index + 3).rem_euclid(DAYS_IN_WEEK) as u8;
    for offset_days in 0..=DAYS_IN_WEEK {
        let dow = ((i64::from(today_dow) + offset_days) % DAYS_IN_WEEK) as u8;
        if (days & (1 << dow)) == 0 {
            continue;
        }
        let base = day_start + offset_days * SECS_PER_DAY;
        for &(hour, minute) in times {
            let at =
                i64::from(hour) * SECS_PER_HOUR as i64 + i64::from(minute) * SECS_PER_MINUTE as i64;
            let candidate = base + at;
            if candidate > local_now {
                return u64::try_from(candidate - utc_offset_secs).unwrap_or_default();
            }
        }
    }
    now.saturating_add(SECS_PER_DAY as u64)
}
