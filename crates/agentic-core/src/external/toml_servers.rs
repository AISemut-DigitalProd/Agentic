use std::collections::BTreeMap;

use toml::{Table, Value};

const SERVERS_KEY: &str = "mcp_servers";
const COMMAND_KEY: &str = "command";
const ARGS_KEY: &str = "args";
const URL_KEY: &str = "url";
const ENV_KEY: &str = "env";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TomlServer {
    pub name: String,
    pub command: Option<String>,
    pub args: Vec<String>,
    pub url: Option<String>,
    pub env: BTreeMap<String, String>,
}

pub fn parse_toml_servers(text: &str) -> Vec<TomlServer> {
    let Ok(document) = text.parse::<Table>() else {
        return Vec::new();
    };
    let Some(Value::Table(servers)) = document.get(SERVERS_KEY) else {
        return Vec::new();
    };
    servers
        .iter()
        .filter_map(|(name, value)| server_from(name, value.as_table()?))
        .collect()
}

fn server_from(name: &str, table: &Table) -> Option<TomlServer> {
    let command = string_at(table, COMMAND_KEY);
    let url = string_at(table, URL_KEY);
    if command.is_none() && url.is_none() {
        return None;
    }
    Some(TomlServer {
        name: name.to_string(),
        command,
        args: strings_at(table, ARGS_KEY),
        url,
        env: env_at(table),
    })
}

fn string_at(table: &Table, key: &str) -> Option<String> {
    table.get(key)?.as_str().map(str::to_string)
}

fn strings_at(table: &Table, key: &str) -> Vec<String> {
    let Some(Value::Array(items)) = table.get(key) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect()
}

fn env_at(table: &Table) -> BTreeMap<String, String> {
    let Some(Value::Table(env)) = table.get(ENV_KEY) else {
        return BTreeMap::new();
    };
    env.iter()
        .filter_map(|(key, value)| Some((key.clone(), value.as_str()?.to_string())))
        .collect()
}
