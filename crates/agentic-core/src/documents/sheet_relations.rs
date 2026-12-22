use std::collections::HashMap;

use super::xml::{XmlEvent, attribute, tokenize};

pub const WORKBOOK: &str = "xl/workbook.xml";
pub const WORKBOOK_RELATIONS: &str = "xl/_rels/workbook.xml.rels";
const WORKBOOK_DIRECTORY: &str = "xl/";
const SHEET_TAG: &str = "sheet";
const RELATIONSHIP_TAG: &str = "Relationship";
const NAME_ATTRIBUTE: &str = "name";
const RELATION_ID_ATTRIBUTE: &str = "r:id";
const ID_ATTRIBUTE: &str = "Id";
const TARGET_ATTRIBUTE: &str = "Target";
const ABSOLUTE_PREFIX: char = '/';

pub struct SheetRef {
    pub title: String,
    pub entry: String,
}

pub fn declared_sheet_names(workbook_xml: &str) -> Vec<String> {
    tokenize(workbook_xml)
        .into_iter()
        .filter_map(|event| match event {
            XmlEvent::Open { name, attributes } if name == SHEET_TAG => {
                attribute(&attributes, NAME_ATTRIBUTE)
            }
            _ => None,
        })
        .collect()
}

pub fn related_sheets(workbook_xml: &str, relations_xml: &str) -> Vec<SheetRef> {
    let targets = relation_targets(relations_xml);
    tokenize(workbook_xml)
        .into_iter()
        .filter_map(|event| match event {
            XmlEvent::Open { name, attributes } if name == SHEET_TAG => {
                let title = attribute(&attributes, NAME_ATTRIBUTE)?;
                let relation = attribute(&attributes, RELATION_ID_ATTRIBUTE)?;
                let target = targets.get(&relation)?;
                Some(SheetRef {
                    title,
                    entry: entry_path(target),
                })
            }
            _ => None,
        })
        .collect()
}

fn relation_targets(relations_xml: &str) -> HashMap<String, String> {
    tokenize(relations_xml)
        .into_iter()
        .filter_map(|event| match event {
            XmlEvent::Open { name, attributes } if name == RELATIONSHIP_TAG => Some((
                attribute(&attributes, ID_ATTRIBUTE)?,
                attribute(&attributes, TARGET_ATTRIBUTE)?,
            )),
            _ => None,
        })
        .collect()
}

fn entry_path(target: &str) -> String {
    match target.strip_prefix(ABSOLUTE_PREFIX) {
        Some(absolute) => absolute.to_string(),
        None => format!("{WORKBOOK_DIRECTORY}{target}"),
    }
}
