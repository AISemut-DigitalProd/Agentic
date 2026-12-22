const SECS_PER_MINUTE: u64 = 60;
pub const SECS_PER_DAY: u64 = 86_400;
const MINUTES_PER_DAY: u64 = 1_440;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    pub now: u64,
    pub utc_offset_minutes: i32,
}

impl LocalTime {
    pub fn new(now: u64, utc_offset_minutes: i32) -> Self {
        Self {
            now,
            utc_offset_minutes,
        }
    }

    fn shifted(&self) -> u64 {
        let offset_secs = i64::from(self.utc_offset_minutes) * SECS_PER_MINUTE as i64;
        (self.now as i64 + offset_secs).max(0) as u64
    }

    pub fn day(&self) -> u64 {
        self.shifted() / SECS_PER_DAY
    }

    pub fn minute_of_day(&self) -> u32 {
        (self.shifted() / SECS_PER_MINUTE % MINUTES_PER_DAY) as u32
    }
}
