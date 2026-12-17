use std::fs;

use agentic_core::files::{
    EXPORT_PATH_RELATIVE, artifact_stem, export_download, safe_download_name, unique_download_path,
};

#[test]
fn artifact_stems_slug_the_name_and_append_the_stamp() {
    assert_eq!(artifact_stem("Laporan Q4/2026!", 42), "Laporan-Q4-2026-42");
    assert_eq!(artifact_stem("  ", 7), "page-7");
}

#[test]
fn download_names_drop_directories_and_unsafe_characters() {
    assert_eq!(safe_download_name("../../etc/pa:ss"), "pa_ss");
    assert_eq!(safe_download_name("report.pdf"), "report.pdf");
    assert_eq!(safe_download_name(""), "download");
}

#[test]
fn unique_paths_number_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.txt"), "1").unwrap();
    fs::write(dir.path().join("a (1).txt"), "2").unwrap();
    assert_eq!(
        unique_download_path(dir.path(), "a.txt"),
        dir.path().join("a (2).txt")
    );
    assert_eq!(
        unique_download_path(dir.path(), "b.txt"),
        dir.path().join("b.txt")
    );
}

#[test]
fn export_download_copies_a_workspace_file_without_overwriting() {
    let workspace = tempfile::tempdir().unwrap();
    let downloads = tempfile::tempdir().unwrap();
    fs::create_dir_all(workspace.path().join("out")).unwrap();
    fs::write(workspace.path().join("out/chart.svg"), "<svg/>").unwrap();
    fs::write(downloads.path().join("chart.svg"), "old").unwrap();
    let report = export_download(workspace.path(), downloads.path(), "out/chart.svg", "");
    let saved = downloads.path().join("chart (1).svg");
    assert_eq!(
        report,
        format!("Exported to Downloads: {}", saved.display())
    );
    assert_eq!(fs::read_to_string(saved).unwrap(), "<svg/>");
    assert_eq!(
        fs::read_to_string(downloads.path().join("chart.svg")).unwrap(),
        "old"
    );
}

#[test]
fn export_download_rejects_escapes_and_reports_missing_files() {
    let workspace = tempfile::tempdir().unwrap();
    let downloads = tempfile::tempdir().unwrap();
    for bad in ["/etc/passwd", "../secret", "a/../../b", ""] {
        assert_eq!(
            export_download(workspace.path(), downloads.path(), bad, ""),
            EXPORT_PATH_RELATIVE
        );
    }
    let missing = export_download(workspace.path(), downloads.path(), "nope.txt", "x.txt");
    assert!(
        missing.starts_with("Failed to export nope.txt:"),
        "{missing}"
    );
}
