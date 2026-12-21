use std::io;

use crate::checkpoint::{SessionHit, SessionSummary, SessionView};

const LINEAGE_MIN_RUNS: usize = 2;
const TRUNCATED_MARK: &str = " …";

pub(super) fn format_hits(query: &str, hits: io::Result<Vec<SessionHit>>) -> String {
    let hits = match hits {
        Ok(hits) => hits,
        Err(error) => return index_error(&error),
    };
    if hits.is_empty() {
        return format!("Tidak ada sesi agent yang cocok dengan '{query}'.");
    }
    hits.iter().map(hit_line).collect::<Vec<_>>().join("\n")
}

pub(super) fn format_summaries(summaries: io::Result<Vec<SessionSummary>>) -> String {
    let summaries = match summaries {
        Ok(summaries) => summaries,
        Err(error) => return index_error(&error),
    };
    if summaries.is_empty() {
        return "Belum ada sesi agent tersimpan.".to_string();
    }
    summaries
        .iter()
        .map(|summary| {
            format!(
                "[{}] ({}{}) {}",
                summary.id,
                summary.status,
                lineage_note(summary.lineage_runs),
                summary.task
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn format_view(id: &str, view: Option<SessionView>) -> String {
    let Some(view) = view else {
        return format!("Sesi '{id}' tidak ditemukan.");
    };
    let header = format!(
        "Sesi [{}] ({}) {} — {} dari {} pesan ditampilkan.",
        view.id,
        view.status,
        view.task,
        view.messages.len(),
        view.total
    );
    let lines = view.messages.iter().map(|message| {
        let mark = if message.truncated {
            TRUNCATED_MARK
        } else {
            ""
        };
        format!(
            "#{} {}: {}{mark}",
            message.position, message.role, message.text
        )
    });
    std::iter::once(header)
        .chain(lines)
        .collect::<Vec<_>>()
        .join("\n")
}

fn hit_line(hit: &SessionHit) -> String {
    let anchor = hit
        .position
        .map(|position| format!(" #{position}"))
        .unwrap_or_default();
    format!(
        "[{}{anchor}] ({}{}) {} — {}",
        hit.id,
        hit.status,
        lineage_note(hit.lineage_runs),
        hit.task,
        hit.snippet
    )
}

fn lineage_note(runs: usize) -> String {
    if runs < LINEAGE_MIN_RUNS {
        return String::new();
    }
    format!(", {runs} sesi berantai")
}

fn index_error(error: &io::Error) -> String {
    format!("Indeks sesi tidak bisa dipakai: {error}")
}
