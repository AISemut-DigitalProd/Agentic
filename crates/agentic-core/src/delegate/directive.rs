use crate::llm::ModelSpec;
use crate::settings::AgentSettings;

pub fn worker_pool(settings: &AgentSettings, preferred: Option<&str>, rr: usize) -> Vec<ModelSpec> {
    if settings.orchestration_enabled() || preferred.is_some() {
        settings.worker_models(preferred, rr)
    } else {
        settings.models.clone()
    }
}

pub fn orchestration_directive(settings: &AgentSettings) -> Option<String> {
    if !settings.orchestration_enabled() {
        return None;
    }
    let orchestrator = settings.orchestrator_label();
    let workers: Vec<String> = settings
        .worker_models(None, 0)
        .iter()
        .filter(|model| model.label != orchestrator)
        .map(|model| model.label.clone())
        .collect();
    let worker_line = if workers.is_empty() {
        "(fallback: 1 model only)".to_string()
    } else {
        workers.join(", ")
    };
    Some(format!(
        "=== ORCHESTRATION MODE: ORCHESTRATOR + WORKERS ===\n\
         You are the orchestrator (model: {orchestrator}). Worker models: {worker_line}.\n\
         - PLAN: pecah task menjadi milestone konkret lebih dulu (action \"plan\").\n\
         - DELEGATE: hanya subtask berat atau independen yang bisa paralel. Maksimal 2 worker aktif; panggil delegate_task beberapa kali dalam satu giliran untuk subtask yang benar-benar independen. Jangan mendelegasikan langkah trivial satu panggilan tool.\n\
         - BRIEF: setiap delegate_task harus punya goal spesifik, role tepat (researcher | coder | analyst | reviewer), context cukup (data/kriteria/format output yang diharapkan), dan url bila relevan. Pilih `worker` sesuai kekuatan model.\n\
         - SYNTHESIS: orchestrator pemilik jawaban akhir. Verifikasi dan rekonsiliasi hasil worker (cek konsistensi fakta/angka), jangan menyalin mentah; tangani konflik dan sebut sumbernya.\n\
         - FALLBACK: bila worker gagal/timeout, coba sekali ulang dengan konteks lebih jelas atau kerjakan sendiri; jangan menunggu tanpa batas.\n\
         - REVIEW: sebelum `done`, pastikan setiap milestone selesai dan bukti verifikasi ada."
    ))
}
