use super::chunks::Chunk;

const SECS_PER_MINUTE: u64 = 60;

pub fn format_timestamp(total_secs: u64) -> String {
    format!(
        "{:02}:{:02}",
        total_secs / SECS_PER_MINUTE,
        total_secs % SECS_PER_MINUTE
    )
}

pub fn format_line(chunk: &Chunk, text: &str) -> String {
    format!(
        "[{}-{}] {}",
        format_timestamp(chunk.start_secs),
        format_timestamp(chunk.end_secs),
        text
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_minutes_and_seconds() {
        assert_eq!(format_timestamp(0), "00:00");
        assert_eq!(format_timestamp(30), "00:30");
        assert_eq!(format_timestamp(60), "01:00");
        assert_eq!(format_timestamp(3725), "62:05");
    }

    #[test]
    fn formats_chunk_line() {
        let chunk = Chunk {
            index: 1,
            start_secs: 30,
            end_secs: 60,
        };
        assert_eq!(format_line(&chunk, "hello"), "[00:30-01:00] hello");
    }
}
