const AND_JOINER: &str = " ";
const OR_JOINER: &str = " OR ";

pub(super) fn match_expressions(query: &str) -> Vec<String> {
    let terms: Vec<String> = query
        .split(|character: char| !character.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .map(|term| format!("\"{}\"*", term.to_lowercase()))
        .collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let all_terms = terms.join(AND_JOINER);
    if terms.len() == 1 {
        return vec![all_terms];
    }
    vec![all_terms, terms.join(OR_JOINER)]
}
