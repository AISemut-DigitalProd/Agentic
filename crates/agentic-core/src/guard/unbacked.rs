use std::sync::OnceLock;

use regex::Regex;

use super::verify::VerifyNag;
use crate::agent::AgentState;
use crate::ui_text::UNBACKED_CLAIM_GATE_LOG;

pub const UNBACKED_CLAIM_NAG: &str = "FOLLOW-THROUGH GATE: your final answer says a file was changed or code was run, but no tool did that in this run. If the user asked for it, do it now with the right tool (write_file/patch_file, execute_python/run_code/shell_start), check the real result, then call done with it. If you were only explaining, say plainly that nothing was changed or run.";

const ACTING_TOOLS: [&str; 14] = [
    "write_file",
    "patch_file",
    "organize_files",
    "run_code",
    "execute_python",
    "execute_rust",
    "shell_start",
    "delegate_task",
    "mcp",
    "opencli",
    "render_html",
    "render_openui",
    "upload_file",
    "generate_image",
];

const CLAIM_PATTERN: &str = r"(?i)(?:\b(?:has|have) been (?:added|appended|written|saved|created|updated|modified|changed|deleted|removed|renamed|moved|run|executed)\b|\b(?:i|we)(?:(?:'|\x{2019})ve)? (?:added|appended|wrote|written|saved|created|updated|modified|deleted|removed|renamed|moved|ran|executed)\b|\b(?:script|program|code) (?:prints|printed|outputs|produces|produced)\b|\b(?:sudah|telah|berhasil) (?:di)?(?:tambahkan|tambah|tulis|simpan|buat|ubah|perbarui|hapus|ganti|pindahkan|jalankan|eksekusi)\b|\b(?:sudah|telah|berhasil) (?:menambahkan|menulis|menyimpan|membuat|mengubah|memperbarui|menghapus|mengganti|memindahkan|menjalankan|mengeksekusi)\b|\b(?:skrip|script|program|kode)(?:nya)? (?:mencetak|menghasilkan|mengeluarkan)\b)";

fn claim_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(CLAIM_PATTERN).expect("claim pattern is valid"))
}

pub fn claims_action(summary: &str) -> bool {
    claim_regex().is_match(summary)
}

fn acted_this_run(state: &AgentState) -> bool {
    state
        .succeeded_tool_names
        .iter()
        .any(|name| ACTING_TOOLS.contains(&name.as_str()))
}

pub fn unbacked_claim_gate(state: &mut AgentState, summary: &str) -> Option<VerifyNag> {
    if state.gates.promise || acted_this_run(state) || !claims_action(summary) {
        return None;
    }
    state.gates.promise = true;
    Some(VerifyNag {
        message: UNBACKED_CLAIM_NAG.to_string(),
        log: UNBACKED_CLAIM_GATE_LOG,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indonesian_file_claim_is_caught() {
        assert!(claims_action(
            "Baris 'susu' sudah ditambahkan di akhir file daftar.txt."
        ));
        assert!(claims_action(
            "Saya sudah menyimpan hasilnya ke catatan.md."
        ));
    }

    #[test]
    fn english_run_claim_is_caught() {
        assert!(claims_action("The script prints the squares of 1 to 5."));
        assert!(claims_action("I've written the report to out.txt."));
        assert!(claims_action("The file has been updated."));
    }

    #[test]
    fn plain_answer_is_not_a_claim() {
        assert!(!claims_action("Versi stabil terbaru Rust adalah 1.100.1."));
        assert!(!claims_action("You can add a line with echo >> file."));
    }

    #[test]
    fn claim_without_acting_tool_is_nagged_once() {
        let mut state = AgentState::default();
        state.succeeded_tool_names.push("web_search".into());
        let claim = "Baris sudah ditambahkan.";
        assert!(unbacked_claim_gate(&mut state, claim).is_some());
        assert!(unbacked_claim_gate(&mut state, claim).is_none());
    }

    #[test]
    fn claim_after_a_write_is_trusted() {
        let mut state = AgentState::default();
        state.succeeded_tool_names.push("patch_file".into());
        assert!(unbacked_claim_gate(&mut state, "Baris sudah ditambahkan.").is_none());
    }
}
