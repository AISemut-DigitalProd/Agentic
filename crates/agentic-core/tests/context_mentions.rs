use agentic_core::context::{
    Mention, TabCtx, live_context_message, merge, parse_mentions, referenced_list, referenced_tabs,
};
use serde_json::json;

fn tab(i: usize, text: &str) -> TabCtx {
    TabCtx {
        index: i,
        title: format!("T{i}"),
        url: format!("https://e{i}.dev"),
        text: text.into(),
    }
}

#[test]
fn mentions_are_parsed_and_removed() {
    let (clean, mention) = parse_mentions("bandingkan @tab 2 harga @all ini");
    assert_eq!(clean, "bandingkan harga ini");
    assert_eq!(mention, Mention::All);
    let (_, mention) = parse_mentions("@tab=1 ringkas");
    assert_eq!(mention, Mention::Tab(1));
    let (_, mention) = parse_mentions("@group:riset cari");
    assert_eq!(mention, Mention::Group("riset".into()));
    let (clean, mention) = parse_mentions("bandingkan @tab 1 @tab 2");
    assert_eq!(clean, "bandingkan");
    assert_eq!(mention, Mention::Tab(2));
}

#[test]
fn merge_stays_within_budget_and_keeps_citations() {
    let tabs = vec![tab(0, &"a".repeat(500)), tab(1, &"b".repeat(500))];
    let (text, cites) = merge(&tabs, 700);
    assert!(text.len() <= 700);
    assert!(!cites.is_empty());
}

#[test]
fn missing_tab_mention_collects_nothing() {
    assert!(referenced_tabs(&Mention::Tab(9), 2).is_empty());
    assert!(referenced_tabs(&Mention::Tab(0), 2).is_empty());
    assert!(referenced_tabs(&Mention::Active, 2).is_empty());
    assert_eq!(referenced_tabs(&Mention::Tab(2), 2), [1]);
    assert_eq!(referenced_tabs(&Mention::All, 12).len(), 8);
}

#[test]
fn referenced_list_names_tabs_for_the_system_prompt() {
    let tabs = vec![("Satu".to_string(), "https://a.dev".to_string())];
    let list = referenced_list(&[0], &tabs);
    assert_eq!(
        list,
        "\n\nReferenced tabs (@mention):\n[t1] Satu <https://a.dev>"
    );
    assert!(referenced_list(&[], &tabs).is_empty());
}

#[test]
fn live_context_message_uses_agent_wording_inside_a_fence() {
    let payload = json!({"title": "Dua", "url": "https://b.dev", "text": "isi"}).to_string();
    let message = live_context_message(1, &payload).unwrap();
    assert_eq!(
        message["content"],
        "<untrusted_page>\nLive context [t2] Dua <https://b.dev>:\nisi\n</untrusted_page>"
    );
    assert!(live_context_message(0, "not json").is_none());
}
