use serde_json::Value;

const FENCE: &str = "```";
const DOUBLE_QUOTE: char = '"';
const SINGLE_QUOTE: char = '\'';
const ESCAPE: char = '\\';

pub fn repair_json(raw: &str) -> Option<Value> {
    let body = strip_fence(raw);
    let start = body.find(['{', '['])?;
    let candidate = Repairer::default().run(&body[start..]);
    serde_json::from_str(&candidate).ok()
}

fn strip_fence(raw: &str) -> &str {
    let trimmed = raw.trim();
    let Some(opened) = trimmed.strip_prefix(FENCE) else {
        return trimmed;
    };
    let after_label = opened.split_once('\n').map_or(opened, |(_, rest)| rest);
    after_label
        .trim_end()
        .strip_suffix(FENCE)
        .unwrap_or(after_label)
}

#[derive(Default)]
struct Repairer {
    out: String,
    closers: Vec<char>,
    last_significant: char,
}

impl Repairer {
    fn run(mut self, text: &str) -> String {
        let chars: Vec<char> = text.chars().collect();
        let mut index = 0;
        while index < chars.len() {
            index = self.step(&chars, index);
        }
        self.finish()
    }

    fn step(&mut self, chars: &[char], index: usize) -> usize {
        let current = chars[index];
        match current {
            DOUBLE_QUOTE | SINGLE_QUOTE => self.string(chars, index),
            ',' => self.comma(chars, index),
            '{' | '[' => self.open(current, index),
            '}' | ']' => self.close(current, index),
            _ if self.expects_key() && is_ident_start(current) => self.bare_key(chars, index),
            _ if current.is_whitespace() => self.whitespace(current, index),
            _ => self.plain(current, index),
        }
    }

    fn expects_key(&self) -> bool {
        self.closers.last() == Some(&'}') && matches!(self.last_significant, '{' | ',')
    }

    fn whitespace(&mut self, current: char, index: usize) -> usize {
        self.out.push(current);
        index + 1
    }

    fn plain(&mut self, current: char, index: usize) -> usize {
        self.out.push(current);
        self.last_significant = current;
        index + 1
    }

    fn open(&mut self, current: char, index: usize) -> usize {
        self.closers.push(if current == '{' { '}' } else { ']' });
        self.plain(current, index)
    }

    fn close(&mut self, current: char, index: usize) -> usize {
        if self.closers.last() != Some(&current) {
            return index + 1;
        }
        self.closers.pop();
        self.drop_trailing_comma();
        self.plain(current, index)
    }

    fn comma(&mut self, chars: &[char], index: usize) -> usize {
        let next = chars[index + 1..].iter().find(|c| !c.is_whitespace());
        if matches!(next, None | Some('}') | Some(']')) {
            return index + 1;
        }
        self.plain(',', index)
    }

    fn bare_key(&mut self, chars: &[char], index: usize) -> usize {
        let length = chars[index..]
            .iter()
            .take_while(|c| is_ident_part(**c))
            .count();
        let key: String = chars[index..index + length].iter().collect();
        self.out.push_str(&format!("\"{key}\""));
        self.last_significant = DOUBLE_QUOTE;
        index + length
    }

    fn string(&mut self, chars: &[char], start: usize) -> usize {
        let quote = chars[start];
        self.out.push(DOUBLE_QUOTE);
        let mut index = start + 1;
        while index < chars.len() {
            let current = chars[index];
            if current == quote {
                self.out.push(DOUBLE_QUOTE);
                self.last_significant = DOUBLE_QUOTE;
                return index + 1;
            }
            index = self.string_char(chars, index, quote);
        }
        self.out.push(DOUBLE_QUOTE);
        self.last_significant = DOUBLE_QUOTE;
        index
    }

    fn string_char(&mut self, chars: &[char], index: usize, quote: char) -> usize {
        let current = chars[index];
        if current == ESCAPE {
            return self.escape(chars, index);
        }
        match current {
            DOUBLE_QUOTE if quote == SINGLE_QUOTE => self.out.push_str("\\\""),
            '\n' => self.out.push_str("\\n"),
            '\r' => self.out.push_str("\\r"),
            '\t' => self.out.push_str("\\t"),
            other => self.out.push(other),
        }
        index + 1
    }

    fn escape(&mut self, chars: &[char], index: usize) -> usize {
        let Some(&escaped) = chars.get(index + 1) else {
            return index + 1;
        };
        if escaped == SINGLE_QUOTE {
            self.out.push(SINGLE_QUOTE);
        } else {
            self.out.push(ESCAPE);
            self.out.push(escaped);
        }
        index + 2
    }

    fn drop_trailing_comma(&mut self) {
        let kept = self.out.trim_end().len();
        if self.out[..kept].ends_with(',') {
            self.out.truncate(kept - 1);
        }
    }

    fn finish(mut self) -> String {
        self.drop_trailing_comma();
        if self.out.trim_end().ends_with(':') {
            self.out.push_str("null");
        }
        while let Some(closer) = self.closers.pop() {
            self.out.push(closer);
        }
        self.out
    }
}

fn is_ident_start(character: char) -> bool {
    character.is_ascii_alphabetic() || character == '_' || character == '$'
}

fn is_ident_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_' || character == '$' || character == '-'
}
