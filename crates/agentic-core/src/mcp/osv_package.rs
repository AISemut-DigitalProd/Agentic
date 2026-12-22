const NPM_COMMANDS: [&str; 2] = ["npx", "npx.cmd"];
const PYPI_COMMANDS: [&str; 4] = ["uvx", "uvx.cmd", "uvx.exe", "pipx"];
const LATEST_TAG: &str = "latest";
const PACKAGE_FLAG: &str = "--package";
const PACKAGE_SHORT_FLAG: &str = "-p";
const PACKAGE_FLAG_PREFIX: &str = "--package=";
const PYPI_VERSION_SEPARATOR: &str = "==";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecosystem {
    Npm,
    PyPi,
}

impl Ecosystem {
    pub fn osv_name(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::PyPi => "PyPI",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageRef {
    pub ecosystem: Ecosystem,
    pub name: String,
    pub version: Option<String>,
}

pub fn ecosystem_for(command: &str) -> Option<Ecosystem> {
    let base = command
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(command)
        .to_lowercase();
    if NPM_COMMANDS.contains(&base.as_str()) {
        return Some(Ecosystem::Npm);
    }
    PYPI_COMMANDS
        .contains(&base.as_str())
        .then_some(Ecosystem::PyPi)
}

fn package_token(args: &[String]) -> Option<&str> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if let Some(value) = arg.strip_prefix(PACKAGE_FLAG_PREFIX) {
            return Some(value);
        }
        if arg == PACKAGE_FLAG || arg == PACKAGE_SHORT_FLAG {
            return iter.next().map(String::as_str);
        }
        if !arg.starts_with('-') {
            return Some(arg);
        }
    }
    None
}

fn parse_npm(token: &str) -> Option<(String, Option<String>)> {
    let (scope, rest) = match token.strip_prefix('@') {
        Some(rest) => ("@", rest),
        None => ("", token),
    };
    let (name, version) = match rest.split_once('@') {
        Some((name, version)) => (name, Some(version)),
        None => (rest, None),
    };
    if name.is_empty() {
        return None;
    }
    let version = version
        .filter(|version| !version.is_empty() && *version != LATEST_TAG)
        .map(String::from);
    Some((format!("{scope}{name}"), version))
}

fn parse_pypi(token: &str) -> Option<(String, Option<String>)> {
    let (spec, version) = match token.split_once(PYPI_VERSION_SEPARATOR) {
        Some((spec, version)) => (spec, Some(version.to_string())),
        None => (token, None),
    };
    let name = spec.split('[').next().unwrap_or(spec);
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    valid.then(|| (name.to_string(), version.filter(|v| !v.is_empty())))
}

pub fn extract_package(command: &str, args: &[String]) -> Option<PackageRef> {
    let ecosystem = ecosystem_for(command)?;
    let token = package_token(args)?;
    let (name, version) = match ecosystem {
        Ecosystem::Npm => parse_npm(token)?,
        Ecosystem::PyPi => parse_pypi(token)?,
    };
    Some(PackageRef {
        ecosystem,
        name,
        version,
    })
}
