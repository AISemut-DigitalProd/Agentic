const TIMESTAMP_ARROW: &str = "-->";
const MARKER_OPEN: char = '[';
const MARKER_CLOSE: char = ']';

pub fn parse_whisper_output(output: &str) -> String {
    output
        .lines()
        .map(strip_timestamp_prefix)
        .map(str::trim)
        .filter(|line| !line.is_empty() && !is_marker(line))
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_timestamp_prefix(line: &str) -> &str {
    let trimmed = line.trim_start();
    if !trimmed.starts_with(MARKER_OPEN) || !trimmed.contains(TIMESTAMP_ARROW) {
        return line;
    }
    match trimmed.split_once(MARKER_CLOSE) {
        Some((_, rest)) => rest,
        None => line,
    }
}

fn is_marker(line: &str) -> bool {
    line.starts_with(MARKER_OPEN) && line.ends_with(MARKER_CLOSE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_plain_lines() {
        assert_eq!(
            parse_whisper_output("  Hello there.\n\n How are you? \n"),
            "Hello there. How are you?"
        );
    }

    #[test]
    fn strips_timestamp_prefixes() {
        let raw = "[00:00:00.000 --> 00:00:03.000]   Good morning.\n[00:00:03.000 --> 00:00:05.000]   Welcome.";
        assert_eq!(parse_whisper_output(raw), "Good morning. Welcome.");
    }

    #[test]
    fn drops_marker_lines() {
        assert_eq!(
            parse_whisper_output("[BLANK_AUDIO]\nSpoken words\n[MUSIC]"),
            "Spoken words"
        );
    }

    #[test]
    fn empty_output_gives_empty_text() {
        assert_eq!(parse_whisper_output("\n \n"), "");
    }
}
