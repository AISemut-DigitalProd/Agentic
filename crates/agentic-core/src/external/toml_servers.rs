use std::collections::BTreeMap;

const SERVER_TABLE_PREFIX: &str = "mcp_servers.";
const ENV_SUFFIX: &str = ".env";
const COMMAND_KEY: &str = "command";
const ARGS_KEY: &str = "args";
const URL_KEY: &str = "url";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TomlServer {
    pub name: String,
    pub command: Option<String>,
    pub args: Vec<String>,
    pub url: Option<String>,
    pub env: BTreeMap<String, String>,
}

enum Section {
    Other,
    Server(String),
    Env(String),
}

pub fn parse_toml_servers(text: &str) -> Vec<TomlServer> {
    let mut servers: BTreeMap<String, TomlServer> = BTreeMap::new();
    let mut section = Section::Other;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = classify(header.trim());
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        apply(&mut servers, &section, key.trim(), value.trim());
    }
    servers.into_values().collect()
}

fn classify(header: &str) -> Section {
    let Some(rest) = header.strip_prefix(SERVER_TABLE_PREFIX) else {
        return Section::Other;
    };
    match rest.strip_suffix(ENV_SUFFIX) {
        Some(name) => Section::Env(unquote(name)),
        None => Section::Server(unquote(rest)),
    }
}

fn apply(servers: &mut BTreeMap<String, TomlServer>, section: &Section, key: &str, value: &str) {
    match section {
        Section::Other => {}
        Section::Server(name) => {
            let server = entry(servers, name);
            match key {
                COMMAND_KEY => server.command = Some(unquote(value)),
                URL_KEY => server.url = Some(unquote(value)),
                ARGS_KEY => server.args = parse_array(value),
                _ => {}
            }
        }
        Section::Env(name) => {
            entry(servers, name)
                .env
                .insert(unquote(key), unquote(value));
        }
    }
}

fn entry<'a>(servers: &'a mut BTreeMap<String, TomlServer>, name: &str) -> &'a mut TomlServer {
    servers
        .entry(name.to_string())
        .or_insert_with(|| TomlServer {
            name: name.to_string(),
            ..TomlServer::default()
        })
}

fn parse_array(value: &str) -> Vec<String> {
    let inner = value.trim().trim_start_matches('[').trim_end_matches(']');
    inner
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(unquote)
        .collect()
}

fn unquote(text: &str) -> String {
    text.trim()
        .trim_matches(|c| c == '"' || c == '\'')
        .to_string()
}
