const HEAD_PERCENT: usize = 40;
const WHOLE_PERCENT: usize = 100;

fn head_tail_split(budget: usize) -> (usize, usize) {
    let head = budget * HEAD_PERCENT / WHOLE_PERCENT;
    (head, budget - head)
}

pub fn truncate_head_tail(text: &str, max_chars: usize) -> String {
    let total = text.chars().count();
    if total <= max_chars {
        return text.to_string();
    }
    let (head, tail) = head_tail_split(max_chars);
    let omitted = total - head - tail;
    let head_text: String = text.chars().take(head).collect();
    let tail_text: String = text.chars().skip(total - tail).collect();
    format!(
        "{head_text}{}{tail_text}",
        truncation_marker(omitted, total)
    )
}

fn truncation_marker(omitted: usize, total: usize) -> String {
    format!("\n\n... [OUTPUT TRUNCATED - {omitted} chars omitted out of {total} total] ...\n\n")
}
