use super::types::Table;
use super::xml::{XmlEvent, attribute, tokenize};

const STRING_ITEM: &str = "si";
const TEXT: &str = "t";
const CELL: &str = "c";
const ROW: &str = "row";
const VALUE: &str = "v";
const REFERENCE_ATTRIBUTE: &str = "r";
const TYPE_ATTRIBUTE: &str = "t";
const SHARED_STRING_TYPE: &str = "s";
const LETTER_BASE: usize = 26;
const FIRST_LETTER: u8 = b'A';

pub fn parse_shared_strings(xml: &str) -> Vec<String> {
    let mut strings = Vec::new();
    let mut current = String::new();
    let mut in_text = false;
    for event in tokenize(xml) {
        match event {
            XmlEvent::Open { name, .. } if name == TEXT => in_text = true,
            XmlEvent::Close { name } if name == TEXT => in_text = false,
            XmlEvent::Close { name } if name == STRING_ITEM => {
                strings.push(std::mem::take(&mut current));
            }
            XmlEvent::Text(text) if in_text => current.push_str(&text),
            _ => {}
        }
    }
    strings
}

pub fn column_index(reference: &str) -> Option<usize> {
    let letters: Vec<u8> = reference
        .bytes()
        .take_while(u8::is_ascii_alphabetic)
        .collect();
    if letters.is_empty() {
        return None;
    }
    let value = letters.iter().fold(0, |total, letter| {
        total * LETTER_BASE + usize::from(letter.to_ascii_uppercase() - FIRST_LETTER) + 1
    });
    Some(value - 1)
}

struct PendingCell {
    column: Option<usize>,
    kind: String,
    text: String,
}

fn resolve(cell: &PendingCell, shared: &[String]) -> String {
    if cell.kind != SHARED_STRING_TYPE {
        return cell.text.clone();
    }
    cell.text
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|index| shared.get(index))
        .cloned()
        .unwrap_or_default()
}

fn place(row: &mut Vec<String>, cell: &PendingCell, shared: &[String]) {
    let column = cell.column.unwrap_or(row.len());
    if row.len() <= column {
        row.resize(column + 1, String::new());
    }
    row[column] = resolve(cell, shared);
}

fn start_cell(attributes: &str) -> PendingCell {
    PendingCell {
        column: attribute(attributes, REFERENCE_ATTRIBUTE)
            .and_then(|reference| column_index(&reference)),
        kind: attribute(attributes, TYPE_ATTRIBUTE).unwrap_or_default(),
        text: String::new(),
    }
}

pub fn parse_sheet(xml: &str, title: &str, shared: &[String]) -> Table {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell: Option<PendingCell> = None;
    let mut capture = false;
    for event in tokenize(xml) {
        match event {
            XmlEvent::Open { name, attributes } if name == CELL => {
                cell = Some(start_cell(&attributes));
            }
            XmlEvent::Open { name, .. } if name == VALUE || name == TEXT => capture = true,
            XmlEvent::Close { name } if name == VALUE || name == TEXT => capture = false,
            XmlEvent::Close { name } if name == CELL => {
                if let Some(done) = cell.take() {
                    place(&mut row, &done, shared);
                }
            }
            XmlEvent::Close { name } if name == ROW => rows.push(std::mem::take(&mut row)),
            XmlEvent::Text(text) if capture => {
                if let Some(pending) = cell.as_mut() {
                    pending.text.push_str(&text);
                }
            }
            _ => {}
        }
    }
    Table {
        title: title.to_string(),
        rows,
    }
}
