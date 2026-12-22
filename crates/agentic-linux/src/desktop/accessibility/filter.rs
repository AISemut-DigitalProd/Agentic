use super::element::UiElement;

const INTERACTIVE_ROLES: &[&str] = &[
    "button",
    "check box",
    "check menu item",
    "combo box",
    "entry",
    "link",
    "list item",
    "menu",
    "menu item",
    "page tab",
    "password text",
    "radio button",
    "radio menu item",
    "slider",
    "spin button",
    "text",
    "toggle button",
    "tree item",
];
const ROLE_ALIASES: &[(&str, &str)] = &[("push button", "button")];

pub fn normalize_role(role: &str) -> String {
    let lowered = role.trim().to_lowercase();
    ROLE_ALIASES
        .iter()
        .find(|(alias, _)| *alias == lowered)
        .map_or(lowered, |(_, canonical)| canonical.to_string())
}

pub fn keep_interactive(elements: Vec<UiElement>) -> Vec<UiElement> {
    elements
        .into_iter()
        .map(|element| UiElement {
            role: normalize_role(&element.role),
            ..element
        })
        .filter(|element| INTERACTIVE_ROLES.contains(&element.role.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(role: &str) -> UiElement {
        UiElement {
            role: role.to_string(),
            name: "x".to_string(),
            left: 0,
            top: 0,
            right: 10,
            bottom: 10,
        }
    }

    #[test]
    fn keeps_interactive_roles_and_normalizes_push_button() {
        let kept = keep_interactive(vec![
            element("Push Button"),
            element("panel"),
            element("link"),
        ]);
        let roles: Vec<&str> = kept.iter().map(|item| item.role.as_str()).collect();
        assert_eq!(roles, ["button", "link"]);
    }
}
