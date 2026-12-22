use agentic_core::threads::topic_related;

#[test]
fn locative_and_suffixed_follow_ups_stay_related() {
    assert!(topic_related(
        "coba liat chart saham Telkom",
        "tampilkan chartnya disini"
    ));
    assert!(topic_related("berita banjir bandung", "buka sumbernya"));
}

#[test]
fn unrelated_prompt_is_not_related() {
    assert!(!topic_related(
        "coba liat chart saham Telkom",
        "resep nasi goreng"
    ));
}

#[test]
fn suffixed_word_matches_its_stem() {
    assert!(topic_related(
        "analisa harga emas",
        "bandingkan emasnya dengan perak"
    ));
}
