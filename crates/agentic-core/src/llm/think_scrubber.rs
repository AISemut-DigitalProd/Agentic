const TAG_NAMES: [&str; 5] = [
    "think",
    "thinking",
    "reasoning",
    "thought",
    "reasoning_scratchpad",
];
const TAG_START: char = '<';
const NEWLINE: char = '\n';

fn tag_text(name: &str, closing: bool) -> String {
    if closing {
        format!("</{name}>")
    } else {
        format!("<{name}>")
    }
}

fn tag_length(lower_rest: &str, closing: bool) -> Option<usize> {
    TAG_NAMES
        .iter()
        .map(|name| tag_text(name, closing))
        .find(|tag| lower_rest.starts_with(tag.as_str()))
        .map(|tag| tag.len())
}

fn is_partial_tag(lower_rest: &str, closing_only: bool) -> bool {
    [true, false]
        .into_iter()
        .filter(|closing| *closing || !closing_only)
        .flat_map(|closing| TAG_NAMES.iter().map(move |name| tag_text(name, closing)))
        .any(|tag| tag.len() > lower_rest.len() && tag.starts_with(lower_rest))
}

fn find_close_tag(lower: &str) -> Option<(usize, usize)> {
    lower
        .match_indices(TAG_START)
        .find_map(|(position, _)| tag_length(&lower[position..], true).map(|len| (position, len)))
}

fn held_suffix_length(lower: &str) -> usize {
    lower
        .match_indices(TAG_START)
        .find(|(position, _)| is_partial_tag(&lower[*position..], true))
        .map_or(0, |(position, _)| lower.len() - position)
}

#[derive(Debug, Default)]
pub struct ThinkScrubber {
    pending: String,
    in_block: bool,
    line_has_content: bool,
}

impl ThinkScrubber {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, chunk: &str) -> String {
        self.pending.push_str(chunk);
        let mut output = String::new();
        while self.step(&mut output) {}
        output
    }

    pub fn flush(&mut self) -> String {
        let tail = if self.in_block {
            String::new()
        } else {
            std::mem::take(&mut self.pending)
        };
        self.reset();
        tail
    }

    pub fn reset(&mut self) {
        self.pending.clear();
        self.in_block = false;
        self.line_has_content = false;
    }

    pub fn is_holding(&self) -> bool {
        self.in_block || !self.pending.is_empty()
    }

    fn step(&mut self, output: &mut String) -> bool {
        if self.in_block {
            return self.step_inside_block();
        }
        self.step_outside_block(output)
    }

    fn step_inside_block(&mut self) -> bool {
        let lower = self.pending.to_ascii_lowercase();
        if let Some((position, length)) = find_close_tag(&lower) {
            self.pending.drain(..position + length);
            self.in_block = false;
            return true;
        }
        let discard = self.pending.len() - held_suffix_length(&lower);
        self.pending.drain(..discard);
        false
    }

    fn step_outside_block(&mut self, output: &mut String) -> bool {
        let lower = self.pending.to_ascii_lowercase();
        for (position, _) in lower.match_indices(TAG_START) {
            let rest = &lower[position..];
            if let Some(length) = tag_length(rest, false) {
                if self.opens_block(position, length, &lower, output) {
                    return true;
                }
                continue;
            }
            if let Some(length) = tag_length(rest, true) {
                self.emit_before(position, output);
                self.pending.drain(..length);
                return true;
            }
            if is_partial_tag(rest, false) {
                self.emit_before(position, output);
                return false;
            }
        }
        let all = self.pending.len();
        self.emit_before(all, output);
        false
    }

    fn opens_block(
        &mut self,
        position: usize,
        length: usize,
        lower: &str,
        output: &mut String,
    ) -> bool {
        let at_boundary = self.is_block_boundary(&self.pending[..position]);
        let after_open = position + length;
        let closed_later = find_close_tag(&lower[after_open..]);
        if !at_boundary && closed_later.is_none() {
            return false;
        }
        self.emit_before(position, output);
        self.pending.drain(..length);
        self.in_block = true;
        true
    }

    fn is_block_boundary(&self, before: &str) -> bool {
        match before.rfind(NEWLINE) {
            Some(newline) => before[newline + 1..].trim().is_empty(),
            None => !self.line_has_content && before.trim().is_empty(),
        }
    }

    fn emit_before(&mut self, end: usize, output: &mut String) {
        let text: String = self.pending.drain(..end).collect();
        self.note_emitted(&text);
        output.push_str(&text);
    }

    fn note_emitted(&mut self, text: &str) {
        match text.rfind(NEWLINE) {
            Some(newline) => self.line_has_content = !text[newline + 1..].trim().is_empty(),
            None => self.line_has_content |= !text.trim().is_empty(),
        }
    }
}
