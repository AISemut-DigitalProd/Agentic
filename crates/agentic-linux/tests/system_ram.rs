use agentic_core::llm::RamMonitor;
use agentic_linux::system::ProcMemInfo;

const SAMPLE: &str =
    "MemTotal:       16000000 kB\nMemFree:          500000 kB\nMemAvailable:    8192000 kB\n";

#[test]
fn reads_available_memory_from_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("meminfo");
    std::fs::write(&path, SAMPLE).unwrap();
    assert_eq!(ProcMemInfo::at(&path).free_mb(), Some(8000));
}

#[test]
fn missing_file_is_unknown() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(ProcMemInfo::at(dir.path().join("none")).free_mb(), None);
}

#[test]
fn live_proc_meminfo_is_readable() {
    assert!(ProcMemInfo::new().free_mb().is_some());
}
