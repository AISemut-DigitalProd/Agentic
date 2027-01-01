const VERB_TABLE: &[(&str, &str)] = &[
    ("open", "membuka"),
    ("buka", "membuka"),
    ("close", "menutup"),
    ("search", "mencari"),
    ("cari", "mencari"),
    ("click", "mengklik"),
    ("type", "mengetik"),
    ("scroll", "menggulir"),
    ("navigate", "membuka halaman"),
    ("back", "kembali ke halaman sebelumnya"),
    ("open_tab", "membuka tab"),
    ("switch_tab", "berpindah tab"),
    ("close_tab", "menutup tab"),
    ("list_tabs", "melihat daftar tab"),
    ("dblclick", "mengklik dua kali"),
    ("click_xy", "mengklik koordinat"),
    ("click_mark", "mengklik elemen"),
    ("hover", "mengarahkan kursor ke"),
    ("hover_mark", "mengarahkan kursor ke"),
    ("drag", "menyeret"),
    ("type_mark", "mengetik di elemen"),
    ("press", "menekan tombol"),
    ("shortcut", "menjalankan pintasan"),
    ("select", "memilih"),
    ("check", "mencentang"),
    ("batch", "menjalankan beberapa langkah"),
    ("eval_js", "menjalankan skrip halaman"),
    ("upload_file", "mengunggah berkas"),
    ("handle_dialog", "menangani dialog"),
    ("wait_for", "menunggu"),
    ("wait_selector", "menunggu elemen"),
    ("assert", "memeriksa"),
    ("screenshot", "mengambil tangkapan layar"),
    ("inspect_visual", "memeriksa tampilan"),
    ("inspect_page", "memeriksa halaman"),
    ("describe_image", "menjelaskan gambar"),
    ("recall_observation", "mengingat pengamatan"),
    ("screen_text", "membaca teks layar"),
    ("desktop_move", "menggerakkan kursor desktop"),
    ("desktop_click", "mengklik desktop"),
    ("desktop_type", "mengetik di desktop"),
    ("desktop_key", "menekan tombol desktop"),
    ("desktop_scroll", "menggulir desktop"),
    ("desktop_focus", "memfokuskan jendela"),
    ("desktop_snapshot", "memetakan elemen jendela"),
    ("desktop_click_mark", "mengklik elemen bernomor"),
    ("desktop_type_mark", "mengetik di elemen bernomor"),
    ("open_app", "membuka aplikasi"),
    ("open_path", "membuka berkas"),
    ("read_file", "membaca berkas"),
    ("read_file_preview", "melihat isi berkas"),
    ("read_document", "membaca dokumen"),
    ("write_file", "menulis berkas"),
    ("patch_file", "mengubah berkas"),
    ("list_dir", "melihat isi folder"),
    ("list_workspace_files", "melihat berkas kerja"),
    ("search_files", "mencari isi berkas"),
    ("find_files", "mencari berkas"),
    ("organize_files", "merapikan berkas"),
    ("hot_bookmark_add", "menyimpan penanda"),
    ("hot_bookmark_categories", "melihat penanda"),
    ("web_search", "mencari di web"),
    ("web_extract", "mengambil isi web"),
    ("background_browse", "menjelajah di latar belakang"),
    ("read_ai_tab", "membaca tab AI"),
    ("generate_image", "membuat gambar"),
    ("paperbanana", "membuat diagram"),
    ("fibo", "membuat gambar"),
    ("vector_tools", "mengolah gambar vektor"),
    ("opencli", "menjalankan perintah"),
    ("run_code", "menjalankan kode"),
    ("execute_python", "menjalankan kode Python"),
    ("execute_rust", "menjalankan kode Rust"),
    ("run_script", "menjalankan skrip"),
    ("watch_page", "memantau halaman"),
    ("schedule", "menjadwalkan"),
    ("todo", "menyusun daftar tugas"),
    ("plan", "menyusun rencana"),
    ("milestone_update", "memperbarui tahapan"),
    ("goal_board", "mengelola papan tujuan"),
    ("rollback", "memulihkan berkas"),
    ("delegate_task", "mendelegasikan tugas"),
    ("transcribe_tab", "menyalin suara"),
    ("render_html", "menampilkan halaman"),
    ("render_openui", "menampilkan antarmuka"),
    ("export_pdf", "mengekspor PDF"),
    ("export_image", "mengekspor gambar"),
    ("memory_search", "mencari ingatan"),
    ("session_search", "mencari sesi"),
    ("remember", "mengingat"),
    ("memory", "mengelola ingatan"),
    ("list_mcp", "melihat server MCP"),
    ("mcp_tools", "melihat alat MCP"),
    ("mcp", "memakai alat MCP"),
    ("mcp_resource", "membaca sumber MCP"),
    ("mcp_prompt", "memakai perintah MCP"),
    ("install_mcp", "memasang server MCP"),
    ("remove_mcp", "menghapus server MCP"),
    ("webmcp", "memakai alat situs"),
    ("list_skills", "melihat skill"),
    ("search_skills", "mencari skill"),
    ("use_skill", "memakai skill"),
    ("create_skill", "membuat skill"),
    ("learn_skill", "mempelajari skill"),
    ("evolve_skill", "menyempurnakan skill"),
    ("patch_skill", "memperbaiki skill"),
    ("skill_stats", "melihat statistik skill"),
    ("install_skill", "memasang skill"),
    ("delete_skill", "menghapus skill"),
    ("need_continuation", "melanjutkan pekerjaan"),
    ("ask_user", "bertanya kepada Anda"),
    ("done", "menyelesaikan tugas"),
    ("tool_search", "mencari alat"),
    ("browser_diagnostics", "memeriksa peramban"),
    ("self_improve", "mengevaluasi hasil kerja"),
    ("terminal", "menjalankan perintah terminal"),
    ("process_manage", "mengelola proses"),
    ("fill_form", "mengisi formulir"),
    ("draw", "menggambar"),
    ("vision_analyze", "menganalisis gambar"),
    ("editor_open", "membuka berkas di editor"),
    ("editor_context", "membaca konteks editor"),
    ("editor_patch", "mengubah isi editor"),
    ("obsidian_search", "mencari catatan Obsidian"),
    ("obsidian_read_note", "membaca catatan Obsidian"),
    ("obsidian_remember", "menyimpan catatan Obsidian"),
    ("obsidian_sync", "menyinkronkan Obsidian"),
    ("parallel_subagents", "membagi tugas ke beberapa agen"),
    ("run_workflow", "menjalankan alur kerja"),
    ("swarm", "mengoordinasikan agen"),
    ("repo_map", "memetakan repositori"),
    ("apply_multi_patch", "mengubah beberapa berkas"),
    ("swe_autonomous_run", "memperbaiki dan menguji kode"),
    ("applescript", "menjalankan AppleScript"),
    ("computer_use", "mengoperasikan komputer"),
    ("memory_fts_search", "menelusuri memori"),
    ("bot_message", "mengirim pesan ke bot"),
    ("ask_cli_agent", "bertanya ke agen CLI"),
];

pub fn verb_for(key: &str) -> Option<&'static str> {
    VERB_TABLE
        .iter()
        .find(|(word, _)| *word == key)
        .map(|(_, spoken)| *spoken)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::spoken_sentence;
    use agentic_core::tools::{agent_tools, tool_name};

    #[test]
    fn every_agent_tool_has_a_spoken_verb() {
        let missing: Vec<String> = agent_tools()
            .iter()
            .map(tool_name)
            .filter(|name| verb_for(name).is_none())
            .map(str::to_owned)
            .collect();
        assert!(missing.is_empty(), "missing verbs: {missing:?}");
    }

    #[test]
    fn table_has_no_duplicate_keys() {
        let mut keys: Vec<&str> = VERB_TABLE.iter().map(|(key, _)| *key).collect();
        keys.sort_unstable();
        let total = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), total);
    }

    #[test]
    fn sentence_uses_the_extended_verb() {
        let sentence = spoken_sentence("write_file notes.txt").unwrap();
        assert_eq!(sentence, "Sekarang saya menulis berkas notes.txt");
    }
}
