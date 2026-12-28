use std::fs;

use agentic_core::code::{CancelFlag, CodeJob, CodeSandbox};
use agentic_linux::code::LinuxCodeSandbox;
use agentic_linux::sandbox::Availability;
use tempfile::TempDir;

fn sandbox() -> LinuxCodeSandbox {
    LinuxCodeSandbox::new("bwrap")
}

fn python_job(work: &TempDir, shared: &TempDir, code: &str) -> CodeJob {
    CodeJob::Python {
        work_dir: work.path().to_path_buf(),
        shared_dir: shared.path().to_path_buf(),
        code: code.to_string(),
        timeout_secs: 20,
    }
}

#[test]
fn python_hello_world_reports_generated_files() {
    if !Availability::probe().bwrap {
        return;
    }
    let (work, shared) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let code = "print('Halo dari Python')\nopen('hasil.csv', 'w').write('a,b')";
    let result = sandbox().run(&python_job(&work, &shared, code), &CancelFlag::default());
    assert_eq!(result["status"], "success", "{result}");
    assert_eq!(result["stdout"], "Halo dari Python\n");
    assert_eq!(result["generated_files"][0]["path"], "hasil.csv");
    assert_eq!(result["generated_files"][0]["kind"], "data");
}

#[test]
fn python_imports_shared_helpers_but_cannot_write_them() {
    if !Availability::probe().bwrap {
        return;
    }
    let (work, shared) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    fs::create_dir_all(shared.path().join("pyhelpers")).unwrap();
    fs::write(
        shared.path().join("pyhelpers/salam.py"),
        "def sapa():\n    return 'hai'\n",
    )
    .unwrap();
    let code = "import salam\nprint(salam.sapa())\nopen('/shared/x.txt', 'w')";
    let result = sandbox().run(&python_job(&work, &shared, code), &CancelFlag::default());
    assert_eq!(result["stdout"], "hai\n");
    assert_eq!(result["status"], "error");
    assert!(
        result["stderr"]
            .as_str()
            .unwrap()
            .contains("Read-only file system")
    );
}

#[test]
fn python_rejects_empty_source() {
    let (work, shared) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let result = sandbox().run(&python_job(&work, &shared, "   "), &CancelFlag::default());
    assert_eq!(
        result["stderr"],
        "Python source must contain between 1 byte and 64 KiB."
    );
}

fn rust_job(code: &str, input: &str) -> CodeJob {
    CodeJob::Rust {
        code: code.to_string(),
        input: input.to_string(),
        timeout_secs: 30,
    }
}

#[test]
fn rust_hello_world_runs_and_compile_errors_stop_early() {
    if !Availability::probe().bwrap {
        return;
    }
    let hello = "use std::io::Read;\nfn main() {\n    let mut input = String::new();\n    std::io::stdin().read_to_string(&mut input).unwrap();\n    println!(\"Halo, {}!\", input.trim());\n}\n";
    let result = sandbox().run(&rust_job(hello, "Rust"), &CancelFlag::default());
    assert_eq!(result["status"], "success", "{result}");
    assert_eq!(result["stage"], "run");
    assert_eq!(result["stdout"], "Halo, Rust!\n");
    let broken = sandbox().run(
        &rust_job("fn main() { let x: u8 = \"no\"; }", ""),
        &CancelFlag::default(),
    );
    assert_eq!(broken["status"], "error");
    assert_eq!(broken["stage"], "compile");
    assert!(
        broken["stderr"]
            .as_str()
            .unwrap()
            .contains("mismatched types")
    );
}
