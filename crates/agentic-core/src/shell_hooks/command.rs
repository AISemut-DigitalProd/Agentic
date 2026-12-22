pub fn split_command_line(command: &str) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for character in command.chars() {
        match (quote, character) {
            (Some(open), found) if open == found => quote = None,
            (Some(_), found) => current.push(found),
            (None, '"' | '\'') => {
                quote = Some(character);
                started = true;
            }
            (None, found) if found.is_whitespace() => {
                if started {
                    parts.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            (None, found) => {
                current.push(found);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return None;
    }
    if started {
        parts.push(current);
    }
    Some(parts)
}
