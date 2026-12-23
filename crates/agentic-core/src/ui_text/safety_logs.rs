pub const MEMORY_REJECTED_LOG: &str = "🛡 Tulisan memori ditolak: {reason}";
pub const WRITE_STAGED_LOG: &str =
    "⏸ Tulisan {subsystem} ditahan menunggu persetujuan: {summary}. Setujui di halaman Izin.";
pub const WRITE_APPROVED_LOG: &str = "✔ Tulisan {subsystem} disetujui: {out}";
pub const WRITE_DISCARDED_LOG: &str = "✕ Tulisan {subsystem} dibuang tanpa disimpan.";
pub const WRITE_MISSING_LOG: &str = "⚠ Tulisan tertunda tidak ditemukan.";
pub const SKILL_THREAT_LOG: &str =
    "🛡 Isi skill '{name}' cocok dengan pola ancaman ({findings}) — diperlakukan sebagai data.";
pub const HOOK_BLOCKED_LOG: &str = "⛔ Hook shell memblokir {tool}: {message}";
pub const HOOK_CONTEXT_LOG: &str = "🪝 Hook shell menambahkan konteks setelah {tool}.";
