const ANY_SEQUENCE: char = '*';
const ANY_SINGLE: char = '?';

pub fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let (mut p, mut t) = (0, 0);
    let mut backtrack: Option<(usize, usize)> = None;
    while t < text.len() {
        if p < pattern.len() && pattern[p] == ANY_SEQUENCE {
            backtrack = Some((p, t));
            p += 1;
        } else if p < pattern.len() && (pattern[p] == ANY_SINGLE || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if let Some((star, resume)) = backtrack {
            p = star + 1;
            t = resume + 1;
            backtrack = Some((star, resume + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|&c| c == ANY_SEQUENCE)
}

#[cfg(test)]
mod tests {
    use super::glob_match;

    #[test]
    fn star_spans_any_text_including_spaces_and_slashes() {
        assert!(glob_match("rm -rf *", "rm -rf /home/user/dir"));
        assert!(glob_match("*", ""));
        assert!(glob_match("a*c*e", "abcde"));
    }

    #[test]
    fn question_mark_matches_one_char_and_literals_must_match() {
        assert!(glob_match("l?", "ls"));
        assert!(!glob_match("l?", "lss"));
        assert!(!glob_match("rm -rf *", "echo rm -rf x"));
        assert!(!glob_match("abc", "abd"));
    }
}
