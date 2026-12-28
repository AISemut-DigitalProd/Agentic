use agentic_core::net::html_to_text;

const PRICE_TABLE: &str = "<p>Menu hari ini</p><table><tr><th>Item</th><th>Harga</th></tr><tr><td>Kopi</td><td>15000</td></tr><tr><td>Teh manis</td><td>9000</td></tr></table><p>Terima kasih</p>";

#[test]
fn tables_become_aligned_text_with_a_header_rule() {
    let text = html_to_text(PRICE_TABLE, 1000);
    let expected = "Menu hari ini\nItem      | Harga\n----------+------\nKopi      | 15000\nTeh manis | 9000\nTerima kasih";
    assert_eq!(text, expected);
}

#[test]
fn nested_tables_flatten_into_the_parent_cell() {
    let html =
        "<table><tr><td>a</td><td><table><tr><td>x</td><td>y</td></tr></table></td></tr></table>";
    let text = html_to_text(html, 1000);
    assert_eq!(text, "a | x y");
}

#[test]
fn entities_and_uppercase_tags_are_handled() {
    let html = "<TABLE><TR><TD>Tom &amp; Jerry</TD><TD>1</TD></TR></TABLE>";
    assert_eq!(html_to_text(html, 1000), "Tom & Jerry | 1");
}

#[test]
fn the_character_limit_covers_table_output() {
    let text = html_to_text(PRICE_TABLE, 40);
    assert!(text.chars().count() <= 41, "{text}");
    assert!(text.ends_with('…'));
}

#[test]
fn tablet_like_tags_and_unclosed_tables_do_not_confuse_the_scanner() {
    assert_eq!(html_to_text("<tablet>x</tablet>", 100), "x");
    assert!(html_to_text("<table><tr><td>a</td>", 100).contains('a'));
}

#[test]
fn pages_without_tables_are_unchanged() {
    assert_eq!(html_to_text("<p>Halo dunia</p>", 100), "Halo dunia");
}
