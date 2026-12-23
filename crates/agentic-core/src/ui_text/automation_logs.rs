pub const CURATOR_ARCHIVED_LOG: &str =
    "🗂 Kurator mengarsipkan {count} skill buatan agent yang lama tidak dipakai.";
pub const ESTOP_ON_LOG: &str = "🛑 Tombol darurat aktif — jadwal dan pekerjaan latar dihentikan.";
pub const ESTOP_OFF_LOG: &str = "✅ Tombol darurat dilepas — jadwal berjalan kembali.";
pub const ESTOP_PAUSED_LOG: &str = "🛑 Tombol darurat aktif — {component} ditahan sampai dilepas.";
pub const ESTOP_FAILED_LOG: &str = "✕ Tombol darurat gagal diubah: {error}";
pub const SCHEDULE_JOB_DONE_LOG: &str = "✓ Pekerjaan jadwal [{id}] selesai.";
pub const SCHEDULE_JOB_FAILED_LOG: &str = "✕ Pekerjaan jadwal [{id}] gagal: {error}";
pub const SCHEDULE_DELIVERY_FAILED_LOG: &str = "✕ Pengiriman hasil jadwal [{id}] gagal: {error}";
pub const SCHEDULE_NO_EXECUTOR_LOG: &str =
    "✕ Jadwal [{id}] dilewati: pelaksana pekerjaan belum diatur.";
pub const SCHEDULE_SKILL_AGENT_LOG: &str =
    "↪ Jadwal [{id}] menjalankan skill '{name}' lewat agent.";
pub const SCHEDULE_SKILL_BUSY_LOG: &str =
    "⏸ Jadwal [{id}] untuk skill '{name}' dilewati karena agent sedang sibuk.";
pub const DELIVERY_PANEL_LOG: &str = "📨 Hasil jadwal ({platform}): {text}";
pub const ESTOP_SCHEDULE_COMPONENT: &str = "jadwal";
pub const ESTOP_BACKGROUND_COMPONENT: &str = "pekerjaan latar";
pub const WATCH_OP_LOG: &str = "👁 watch_page({op})";
pub const WATCH_CHECK_LOG: &str = "👁 Pantauan [{id}] dicek: {value}";
pub const WATCH_CHECK_FAILED_LOG: &str = "✕ Pantauan [{id}] gagal dicek: {error}";
pub const WATCH_NOTIFY_TITLE: &str = "Pantauan halaman terpenuhi";
pub const WATCH_NOTIFY_LOG: &str = "🔔 {title}: {body}";
