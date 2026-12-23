use super::element::UiElement;
use crate::desktop::ScreenArea;

pub fn into_area(elements: Vec<UiElement>, area: Option<ScreenArea>) -> Vec<UiElement> {
    let Some(area) = area else {
        return elements;
    };
    elements
        .into_iter()
        .filter(|element| {
            let (x, y) = element.center();
            (area.x..area.x + area.width).contains(&x)
                && (area.y..area.y + area.height).contains(&y)
        })
        .map(|element| element.shifted(-area.x, -area.y))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(left: i32, top: i32) -> UiElement {
        UiElement {
            role: "button".to_string(),
            name: "x".to_string(),
            left,
            top,
            right: left + 20,
            bottom: top + 20,
        }
    }

    fn area() -> ScreenArea {
        ScreenArea {
            x: 1920,
            y: 0,
            width: 1280,
            height: 720,
        }
    }

    #[test]
    fn without_an_area_nothing_changes() {
        let elements = vec![element(5, 5)];
        assert_eq!(into_area(elements.clone(), None), elements);
    }

    #[test]
    fn elements_become_relative_to_the_shared_monitor() {
        let kept = into_area(vec![element(2000, 100)], Some(area()));
        assert_eq!(kept[0].center(), (90, 110));
    }

    #[test]
    fn elements_on_other_monitors_are_dropped() {
        assert!(into_area(vec![element(100, 100)], Some(area())).is_empty());
    }
}
