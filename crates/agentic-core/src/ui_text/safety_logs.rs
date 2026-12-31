pub const MEMORY_REJECTED_LOG: &str = "🛡 Tulisan memori ditolak: {reason}";
pub const WRITE_STAGED_LOG: &str =
    "⏸ Tulisan {subsystem} ditahan menunggu persetujuan: {summary}. Setujui di halaman Izin.";
pub const WRITE_APPROVED_LOG: &str = "✔ Tulisan {subsystem} disetujui: {out}";
pub const WRITE_DISCARDED_LOG: &str = "✕ Tulisan {subsystem} dibuang tanpa disimpan.";
pub const WRITE_MISSING_LOG: &str = "⚠ Tulisan tertunda tidak ditemukan.";
pub const SKILL_THREAT_LOG: &str =
    "🛡 Isi skill '{name}' cocok dengan pola ancaman ({findings}) — diperlakukan sebagai data.";
pub const SMART_APPROVED_LOG: &str =
    "🧠 Persetujuan pintar mengizinkan {tool}: perintah dinilai berisiko rendah.";
pub const OSV_BLOCKED_LOG: &str =
    "⛔ Server MCP '{server}' diblokir: paket berisi malware yang dikenal ({detail})";
pub const HOOK_BLOCKED_LOG: &str = "⛔ Hook shell memblokir {tool}: {message}";
pub const HOOK_CONTEXT_LOG: &str = "🪝 Hook shell menambahkan konteks setelah {tool}.";
pub const HOOK_STOP_LOG: &str = "🪝 Hook shell menahan jawaban akhir: {message}";
pub const HOOK_SESSION_LOG: &str = "🪝 Hook shell menambahkan konteks awal sesi.";
