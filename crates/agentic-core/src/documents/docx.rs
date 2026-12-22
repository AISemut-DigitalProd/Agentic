use super::types::Table;
use super::xml::{XmlEvent, tokenize};
use crate::table_text::table_to_text;

const PARAGRAPH: &str = "w:p";
const TEXT_RUN: &str = "w:t";
const TAB: &str = "w:tab";
const BREAK: &str = "w:br";
const TABLE: &str = "w:tbl";
const ROW: &str = "w:tr";
const CELL: &str = "w:tc";
const TAB_TEXT: &str = "\t";
const BREAK_TEXT: &str = "\n";
const CELL_PARAGRAPH_JOIN: &str = " ";
const BLOCK_JOIN: &str = "\n\n";
const TABLE_TITLE_PREFIX: &str = "Table ";

#[derive(Default)]
struct DocxParser {
    blocks: Vec<String>,
    tables: Vec<Table>,
    paragraph: String,
    in_text: bool,
    table_depth: usize,
    rows: Vec<Vec<String>>,
    row: Vec<String>,
    cell: Vec<String>,
}

impl DocxParser {
    fn open(&mut self, name: &str) {
        match name {
            TEXT_RUN => self.in_text = true,
            TAB => self.paragraph.push_str(TAB_TEXT),
            BREAK => self.paragraph.push_str(BREAK_TEXT),
            TABLE => self.table_depth += 1,
            _ => {}
        }
    }

    fn close(&mut self, name: &str) {
        match name {
            TEXT_RUN => self.in_text = false,
            PARAGRAPH => self.finish_paragraph(),
            CELL if self.table_depth == 1 => {
                let cell = self.cell.join(CELL_PARAGRAPH_JOIN);
                self.row.push(cell);
                self.cell.clear();
            }
            ROW if self.table_depth == 1 => self.rows.push(std::mem::take(&mut self.row)),
            TABLE => self.finish_table(),
            _ => {}
        }
    }

    fn finish_paragraph(&mut self) {
        let text = std::mem::take(&mut self.paragraph);
        if text.trim().is_empty() {
            return;
        }
        match self.table_depth {
            0 => self.blocks.push(text),
            1 => self.cell.push(text.trim().to_string()),
            _ => {}
        }
    }

    fn finish_table(&mut self) {
        self.table_depth = self.table_depth.saturating_sub(1);
        if self.table_depth > 0 {
            return;
        }
        let rows = std::mem::take(&mut self.rows);
        let title = format!("{TABLE_TITLE_PREFIX}{}", self.tables.len() + 1);
        self.blocks
            .push(format!("{title}\n{}", table_to_text(&rows)));
        self.tables.push(Table { title, rows });
    }
}

pub fn parse_docx(document_xml: &str) -> (String, Vec<Table>) {
    let mut parser = DocxParser::default();
    for event in tokenize(document_xml) {
        match event {
            XmlEvent::Open { name, .. } => parser.open(&name),
            XmlEvent::Close { name } => parser.close(&name),
            XmlEvent::Text(text) if parser.in_text => parser.paragraph.push_str(&text),
            XmlEvent::Text(_) => {}
        }
    }
    (parser.blocks.join(BLOCK_JOIN), parser.tables)
}
