use super::state::HandoffState;

const NONE_DONE: &str = "- (none yet)";
const NOTHING_LEFT: &str = "- Selesaikan verifikasi akhir lalu panggil done";

impl HandoffState {
    pub fn to_prompt(&self) -> String {
        let done = checklist(&self.completed_milestones, "- [x] ", NONE_DONE);
        let remaining = checklist(&self.remaining_milestones, "- [ ] ", NOTHING_LEFT);
        format!(
            "=== AUTO-CONTINUATION HANDOFF (Job #{}) ===\nAlasan handoff: {}\nTujuan utama (originalGoal): {}\nURL saat ini (currentUrl): {}\n\nMilestone selesai:\n{done}\n\nRingkasan kondisi terakhir:\n{}\n\nAksi tepat berikutnya (nextExactAction):\n{}\n\nMilestone tersisa:\n{remaining}\n\nINSTRUKSI: Jangan ulangi pekerjaan yang sudah selesai. Langsung lanjutkan dari titik terakhir di halaman yang sudah terbuka.",
            self.cycle_index,
            self.reason,
            self.original_goal,
            self.current_url,
            self.current_state_summary,
            self.next_exact_action,
        )
    }

    pub fn prompt_block(&self) -> String {
        format!(
            "\n\n=== KONTEKS HANDOFF DARI JOB SEBELUMNYA ===\n- Tujuan utama: {}\n- Ringkasan kondisi terakhir: {}\n- Aksi tepat berikutnya: {}\n(Jangan ulangi milestone yang sudah bertanda ✓; langsung lanjutkan eksekusi.)",
            self.original_goal, self.current_state_summary, self.next_exact_action
        )
    }
}

fn checklist(items: &[String], prefix: &str, empty: &str) -> String {
    if items.is_empty() {
        return empty.to_string();
    }
    items
        .iter()
        .map(|item| format!("{prefix}{item}"))
        .collect::<Vec<_>>()
        .join("\n")
}
