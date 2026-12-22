use super::*;
use crate::marks::Mark;

fn mark(role: &str, label: &str, disabled: bool) -> Mark {
    Mark {
        number: 1,
        role: role.into(),
        label: label.into(),
        x: 0,
        y: 0,
        disabled,
    }
}

fn screen(url: &str, dialog: Option<&str>, marks: Vec<Mark>, text: &[&str]) -> ScreenSnapshot {
    ScreenSnapshot {
        url: url.into(),
        dialog: dialog.map(str::to_string),
        text_lines: text.iter().map(|line| line.to_string()).collect(),
        marks,
    }
}

#[test]
fn identical_screens_report_no_change() {
    let page = screen("u", None, vec![mark("button", "OK", false)], &["Halo"]);
    assert_eq!(describe_change(&page, &page.clone()), NO_CHANGE);
}

#[test]
fn reports_new_dialog_and_url() {
    let before = screen("a", None, vec![], &[]);
    let after = screen("b", Some("Masuk"), vec![], &[]);
    let change = describe_change(&before, &after);
    assert!(change.contains("~ url a -> b"));
    assert!(change.contains("+ dialog \"Masuk\""));
}

#[test]
fn reports_added_removed_and_enabled_marks() {
    let before = screen(
        "u",
        None,
        vec![mark("button", "Bayar", true), mark("link", "Lama", false)],
        &[],
    );
    let after = screen(
        "u",
        None,
        vec![
            mark("button", "Bayar", false),
            mark("textbox", "Email", false),
        ],
        &[],
    );
    let change = describe_change(&before, &after);
    assert!(change.contains("- tautan \"Lama\""));
    assert!(change.contains("~ tombol \"Bayar\" aktif"));
    assert!(change.contains("+ kolom \"Email\""));
}

#[test]
fn reports_changed_text() {
    let before = screen("u", None, vec![], &["Keranjang kosong"]);
    let after = screen("u", None, vec![], &["Total 50.000"]);
    let change = describe_change(&before, &after);
    assert!(change.contains("- teks \"Keranjang kosong\""));
    assert!(change.contains("+ teks \"Total 50.000\""));
}

#[test]
fn caps_long_change_lists() {
    let labels: Vec<Mark> = (0..30)
        .map(|index| mark("button", &format!("B{index}"), false))
        .collect();
    let change = describe_change(
        &screen("u", None, vec![], &[]),
        &screen("u", None, labels, &[]),
    );
    assert_eq!(change.lines().count(), 13);
    assert!(change.ends_with("perubahan lain"));
}
