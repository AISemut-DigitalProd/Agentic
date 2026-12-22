use crate::ocr::OcrLine;
use crate::vision::Region;

use super::element::UiElement;

const TEXT_ROLE: &str = "text";
const BUTTON_ROLE: &str = "button";
const CLICKABLE_SHAPES: &[&str] = &["rectangle", "bar", "square", "ellipse", "circle"];

pub fn elements_from_screen(lines: &[OcrLine], regions: &[Region]) -> Vec<UiElement> {
    let mut claimed = vec![false; lines.len()];
    let mut elements: Vec<UiElement> = regions
        .iter()
        .filter(|region| CLICKABLE_SHAPES.contains(&region.shape))
        .map(|region| button_from(region, lines, &mut claimed))
        .collect();
    let loose = lines
        .iter()
        .zip(&claimed)
        .filter(|(_, taken)| !**taken)
        .map(|(line, _)| text_from(line));
    elements.extend(loose);
    elements.sort_by_key(|element| (element.top, element.left));
    elements
}

fn button_from(region: &Region, lines: &[OcrLine], claimed: &mut [bool]) -> UiElement {
    let mut labels = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if region.contains(line.center()) {
            claimed[index] = true;
            labels.push(line.text.as_str());
        }
    }
    let name = if labels.is_empty() {
        format!("{} {}", region.color, region.shape)
    } else {
        labels.join(" ")
    };
    UiElement {
        role: BUTTON_ROLE.to_string(),
        name,
        left: region.left as i32,
        top: region.top as i32,
        right: region.right as i32,
        bottom: region.bottom as i32,
    }
}

fn text_from(line: &OcrLine) -> UiElement {
    UiElement {
        role: TEXT_ROLE.to_string(),
        name: line.text.clone(),
        left: line.left,
        top: line.top,
        right: line.right,
        bottom: line.bottom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, left: i32, top: i32) -> OcrLine {
        OcrLine {
            text: text.to_string(),
            left,
            top,
            right: left + 40,
            bottom: top + 10,
        }
    }

    fn region(shape: &'static str) -> Region {
        Region {
            color: "blue".to_string(),
            shape,
            left: 90,
            top: 90,
            right: 200,
            bottom: 130,
            center: (145, 110),
            samples: 50,
        }
    }

    #[test]
    fn region_takes_the_label_inside_it() {
        let lines = [line("Simpan", 110, 100), line("Judul", 10, 10)];
        let elements = elements_from_screen(&lines, &[region("rectangle")]);
        assert_eq!(elements.len(), 2);
        assert_eq!(elements[0].role, "text");
        assert_eq!(elements[0].name, "Judul");
        assert_eq!(elements[1].role, "button");
        assert_eq!(elements[1].name, "Simpan");
    }

    #[test]
    fn unlabeled_region_is_named_by_color_and_shape() {
        let elements = elements_from_screen(&[], &[region("circle")]);
        assert_eq!(elements[0].name, "blue circle");
    }

    #[test]
    fn irregular_regions_are_ignored() {
        assert!(elements_from_screen(&[], &[region("irregular shape")]).is_empty());
    }
}
