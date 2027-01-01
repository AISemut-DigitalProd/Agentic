use agentic_core::memory::{
    HonchoConfig, PersonaDocs, PersonaStore, StateDb, load_honcho_config, save_honcho_config,
};
use tempfile::tempdir;

#[test]
fn sqlite_fts5_persona_and_honcho_config_work() {
    let dir = tempdir().unwrap();
    let db = StateDb::open(&dir.path().join("state.db")).unwrap();
    db.insert("memory", "pikoo", "iMessage Setup", "Use native AppleScript Messages.app bridge", "apple,imessage").unwrap();
    db.insert("message", "pikoo", "Bot Sync", "@analyst check daily IDX momentum", "bot,cron").unwrap();
    db.insert("memory", "coder", "Rust Notes", "Always set CARGO_BUILD_JOBS=2 on 8GB RAM", "rust").unwrap();

    let hits = db.search("AppleScript", Some("pikoo"), 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "iMessage Setup");

    let all = db.search("CARGO_BUILD_JOBS", None, 10).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(db.stats().memories, 2);
    assert_eq!(db.stats().messages, 1);

    let pstore = PersonaStore::new(dir.path().join("personas"));
    let mut docs = pstore.load("pikoo");
    docs.soul = "# SOUL\nYou are Pikoo 24/7 Ops Bot.".into();
    docs.user = "# USER\nPak Obie — MacBook M2 8GB.".into();
    docs.memory = "# MEMORY\nObsidian Vault synced.".into();
    pstore.save(&docs).unwrap();
    let prompt = pstore.render_prompt_block("pikoo");
    assert!(prompt.contains("Pikoo 24/7 Ops Bot"));
    assert!(prompt.contains("MacBook M2 8GB"));

    let hpath = dir.path().join("honcho.json");
    let cfg = HonchoConfig { enabled: true, backend: "honcho".into(), workspace_id: "obie".into(), ..HonchoConfig::default() };
    save_honcho_config(&hpath, &cfg).unwrap();
    let loaded = load_honcho_config(&hpath);
    assert!(loaded.enabled);
    assert_eq!(loaded.backend, "honcho");
    let _ = PersonaDocs { profile: "p".into(), soul: String::new(), memory: String::new(), user: String::new() };
}
