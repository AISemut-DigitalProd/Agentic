use crate::ui_text::Entry;

pub const ENTRIES: &[Entry] = &[
    (
        "mcp_installed_log",
        "🔌 MCP server '{saved}' berhasil di-install ke mcp.json",
    ),
    (
        "mcp_install_failed_log",
        "✕ Gagal memasang MCP '{name}': {error}",
    ),
    (
        "mcp_deleted_log",
        "🗑 MCP server '{name}' dihapus dari mcp.json",
    ),
    (
        "mcp_delete_failed_log",
        "✕ Gagal menghapus MCP '{name}': {error}",
    ),
    ("memory_recorded_log", "🧠 diingat: {text}"),
    ("memory_op_log", "🧠 memory({op}): {out}"),
    ("plan_log", "🗺 Rencana ({count} tonggak): {steps}"),
    ("milestone_log", "📌 {summary}"),
    ("note_log", "📝 Catatan: {text}"),
    ("skills_found_log", "🧩 {count} skill ditemukan"),
    (
        "search_skills_log",
        "🔎 search_skills “{query}” → {count} hasil",
    ),
    ("skill_not_found_log", "🧩 skill '{name}' tidak ditemukan"),
    ("skill_use_log", "🧩 pakai skill: {name} [{source}]"),
    (
        "skill_file_created_log",
        "🧩 Skill '{name}' berhasil dibuat ({path})",
    ),
    (
        "skill_file_create_failed_log",
        "✕ Gagal membuat skill '{name}': {error}",
    ),
    ("skill_deleted_log", "🗑 Skill '{name}' dihapus"),
    (
        "skill_delete_failed_log",
        "✕ Gagal menghapus skill '{name}': {error}",
    ),
    ("skill_committed_log", "◈ Skill disimpan: {path}"),
    ("learn_skill_log", "🎓 learn_skill '{slug}' → {path}"),
    (
        "learn_skill_failed_log",
        "✕ learn_skill '{name}' gagal: {error}",
    ),
    ("evolve_skill_log", "🧬 evolve_skill({name}): {out}"),
    (
        "evolve_skill_failed_log",
        "✕ evolve_skill '{name}' gagal: {error}",
    ),
    ("patch_skill_log", "🩹 patch_skill({name}): {out}"),
    ("skill_stats_log", "📊 skill_stats"),
    ("schedule_op_log", "⏰ schedule({op})"),
    ("schedule_run_log", "⏰ Menjalankan jadwal [{id}]: {prompt}"),
    (
        "session_search_hits_log",
        "🔎 session_search('{query}'): {count} hasil",
    ),
    (
        "session_search_browse_log",
        "🔎 session_search: sesi terbaru",
    ),
    ("session_search_read_log", "🔎 session_search: baca {id}"),
    (
        "session_search_scroll_log",
        "🔎 session_search: {id} sekitar #{around}",
    ),
    (
        "memory_search_log",
        "🔎 memory_search “{query}” → {count} hasil",
    ),
    ("worker_start_log", "🤝 Worker [{primary}] ({role}): {goal}"),
    ("subagent_done_log", "🤝 Sub-agent selesai"),
    (
        "orchestration_single_log",
        "🧠 Orkestrasi · {short} (1 model)",
    ),
    (
        "orchestration_one_worker_log",
        "🧠 Orkestrasi · {short} + 1 worker",
    ),
    (
        "orchestration_workers_log",
        "🧠 Orkestrasi · {short} + {count} worker",
    ),
    ("opencli_log", "🔌 opencli (background): {args}"),
    ("cli_agent_log", "🔌 ask_cli_agent {agent}: {prompt}"),
    (
        "cli_agent_wait_tired",
        "⏳ {agent} masih bekerja, {seconds}s tanpa output",
    ),
    (
        "cli_agent_wait_nervous",
        "⚠ {agent} diam {seconds}s, mungkin menunggu login atau input",
    ),
    ("cli_agent_done", "✓ {agent} sudah merespons"),
    ("cli_agent_failed", "✕ {agent} gagal: {error}"),
    ("read_document_log", "📄 membaca dokumen: {path}"),
    ("generate_image_log", "🖼 membuat gambar: {prompt}"),
    (
        "transcribe_log",
        "🎧 menyalin audio menjadi teks (background): {source}",
    ),
    (
        "paperbanana_background_log",
        "🍌 paperbanana (background): {slug}",
    ),
    ("fibo_log", "🎨 fibo (background): {slug}"),
    (
        "list_workspace_files_log",
        "📂 list_workspace_files: {count} berkas",
    ),
    ("read_file_preview_log", "👁 read_file_preview: {filename}"),
    ("export_download_log", "⬇ export_download: {path}"),
    ("find_files_log", "🔎 find_files: {query}"),
    ("write_file_log", "💾 write_file: {path}"),
    ("patch_file_log", "🩹 patch_file: {path}"),
    ("organize_files_log", "🗂 organize_files: {op}"),
    ("read_file_log", "📖 read_file: {path}"),
    ("list_dir_log", "📁 list_dir: {path}"),
    ("search_files_log", "🔍 search_files: {query}"),
    ("render_html_without_html_log", "render_html tanpa html"),
    (
        "render_html_append_rejected_log",
        "penambahan render_html ditolak: {error}",
    ),
    ("render_html_failed_log", "render_html gagal: {error}"),
    ("render_html_log", "▣ render_html {path}"),
    ("render_openui_failed_log", "render_openui gagal: {error}"),
    ("render_openui_log", "🧩 render_openui {title}"),
    ("tool_search_log", "🧰 tool_search({query}) → {count}"),
    ("vector_tools_log", "🧩 vector_tools({op})"),
    ("wait_for_log", "→ tunggu {ms} ms"),
    (
        "offline_log",
        "🐍 execute_python: error (sandbox offline — gunakan web_extract/web_search)",
    ),
    (
        "module_log",
        "🐍 execute_python: error (modul tidak tersedia — gunakan stdlib/render_openui/render_html)",
    ),
    (
        "evidence_gate_log",
        "🔎 Gerbang verifikasi: minta bukti nyata sebelum selesai.",
    ),
    (
        "denial_gate_log",
        "🔎 Gerbang verifikasi: ada aksi yang ditolak, minta jawaban jujur.",
    ),
    (
        "denied_summary_note",
        "⚠ Tidak dikerjakan karena izin ditolak: {actions}",
    ),
    (
        "failure_gate_log",
        "🔎 Gerbang verifikasi: ada aksi yang gagal dan belum pulih, minta jawaban jujur.",
    ),
    (
        "failed_summary_note",
        "⚠ Ada langkah yang gagal dan belum berhasil diulang: {actions}",
    ),
    (
        "unverified_summary_note",
        "⚠ Perubahan belum diverifikasi dengan bukti nyata.",
    ),
    (
        "milestone_gate_log",
        "🔎 Gerbang verifikasi: ada tonggak belum selesai sebelum rampung.",
    ),
    ("skill_install_log", "⬇ Skill '{name}' terpasang ({path})"),
    (
        "skill_install_failed_log",
        "✕ Gagal memasang skill '{name}': {error}",
    ),
    (
        "stale_mark_message",
        "Mark {mark} sudah tidak berlaku karena halaman berubah: ambil snapshot ulang, lalu pakai nomor dari daftar mark terbaru.",
    ),
    (
        "unknown_mark_message",
        "Mark {mark} tidak ada di snapshot terbaru: ambil snapshot ulang atau pilih nomor yang tercantum.",
    ),
];
