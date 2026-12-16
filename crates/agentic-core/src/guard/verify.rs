use crate::agent::{AgentState, MilestoneStatus};

pub const VERIFY_EVIDENCE_NAG: &str = "VERIFY GATE: belum ada bukti verifikasi untuk perubahan yang kamu lakukan. Jalankan minimal SATU bukti nyata sebelum done: `assert` (teks halaman), `execute_python` (jalankan ulang hasil + assert/print), `read_file`/`read_file_preview` (baca balik file yang ditulis), `list_workspace_files` (pastikan file ada), atau `screen_text`/`inspect_visual` untuk app native. Setelah bukti didapat, panggil done dan sebutkan buktinya. Jika memang tidak bisa diverifikasi (izin/kredensial), tulis \"Belum terverifikasi: <alasan>\", lalu done.";
pub const MILESTONE_GATE_LOG: &str = "🔎 Verify gate: unfinished milestones detected before done.";
pub const EVIDENCE_GATE_LOG: &str = "🔎 Verify gate: minta bukti nyata sebelum selesai.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyNag {
    pub message: String,
    pub log: &'static str,
}

pub fn verify_gate(state: &mut AgentState) -> Option<VerifyNag> {
    if state.verify_nagged {
        return None;
    }
    let pending: Vec<&str> = state
        .milestones
        .iter()
        .filter(|milestone| milestone.status == MilestoneStatus::Pending)
        .map(|milestone| milestone.title.as_str())
        .collect();
    let nag = if !pending.is_empty() {
        VerifyNag {
            message: format!(
                "VERIFY GATE: Masih ada milestone yang belum selesai: [{}]. Selesaikan dan verifikasi terlebih dahulu (atau perbarui statusnya via milestone_update) sebelum memanggil done.",
                pending.join(", ")
            ),
            log: MILESTONE_GATE_LOG,
        }
    } else if state.state_changed && !state.verified {
        VerifyNag {
            message: VERIFY_EVIDENCE_NAG.to_string(),
            log: EVIDENCE_GATE_LOG,
        }
    } else {
        return None;
    };
    state.verify_nagged = true;
    Some(nag)
}
