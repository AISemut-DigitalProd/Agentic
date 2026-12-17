use std::env;
use std::path::PathBuf;
use std::process::Command;

pub const TOOLCHAIN_MISSING: &str = "Rust toolchain not found. Install Rust via rustup.";
const RUSTC: &str = "rustc";

pub struct Toolchain {
    pub sysroot: PathBuf,
    pub cargo: PathBuf,
    pub rustc: PathBuf,
}

pub fn find_toolchain() -> Result<Toolchain, String> {
    let invoker = rustc_candidates()
        .into_iter()
        .find(|path| path.is_file())
        .ok_or(TOOLCHAIN_MISSING)?;
    let output = Command::new(&invoker)
        .args(["--print", "sysroot"])
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let sysroot = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let toolchain = Toolchain {
        cargo: sysroot.join("bin/cargo"),
        rustc: sysroot.join("bin/rustc"),
        sysroot,
    };
    if toolchain.cargo.is_file() && toolchain.rustc.is_file() {
        Ok(toolchain)
    } else {
        Err(TOOLCHAIN_MISSING.into())
    }
}

fn rustc_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(cargo_home) = env::var_os("CARGO_HOME") {
        out.push(PathBuf::from(cargo_home).join("bin").join(RUSTC));
    }
    if let Some(home) = env::var_os("HOME") {
        out.push(PathBuf::from(home).join(".cargo/bin").join(RUSTC));
    }
    if let Some(path) = env::var_os("PATH") {
        out.extend(env::split_paths(&path).map(|dir| dir.join(RUSTC)));
    }
    out
}
