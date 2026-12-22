pub const DEFAULT_PORT: u16 = 8787;
pub const LOOPBACK: &str = "127.0.0.1";
pub const TOKEN_ENV: &str = "AGENTIC_API_TOKEN";
pub const USAGE: &str =
    "usage: agentic run <task> | agentic serve [--port N] [--host ADDR] | agentic mcp";

const PORT_FLAG: &str = "--port";
const HOST_FLAG: &str = "--host";

#[derive(Debug, PartialEq)]
pub enum Command {
    Run { task: String },
    Serve { host: String, port: u16 },
    Mcp,
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    let (name, rest) = args.split_first().ok_or(USAGE)?;
    match name.as_str() {
        "run" => parse_run(rest),
        "serve" => parse_serve(rest),
        "mcp" if rest.is_empty() => Ok(Command::Mcp),
        _ => Err(USAGE.to_string()),
    }
}

fn parse_run(rest: &[String]) -> Result<Command, String> {
    let task = rest.join(" ");
    if task.trim().is_empty() {
        return Err(USAGE.to_string());
    }
    Ok(Command::Run { task })
}

fn parse_serve(rest: &[String]) -> Result<Command, String> {
    let mut host = LOOPBACK.to_string();
    let mut port = DEFAULT_PORT;
    let mut iter = rest.iter();
    while let Some(flag) = iter.next() {
        let value = iter.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            PORT_FLAG => port = value.parse().map_err(|_| format!("bad port: {value}"))?,
            HOST_FLAG => host = value.clone(),
            _ => return Err(USAGE.to_string()),
        }
    }
    Ok(Command::Serve { host, port })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn run_joins_words() {
        let parsed = parse(&strings(&["run", "open", "the", "page"]));
        assert_eq!(
            parsed,
            Ok(Command::Run {
                task: "open the page".into()
            })
        );
    }

    #[test]
    fn run_requires_task() {
        assert!(parse(&strings(&["run"])).is_err());
    }

    #[test]
    fn serve_defaults_to_loopback() {
        let parsed = parse(&strings(&["serve"]));
        assert_eq!(
            parsed,
            Ok(Command::Serve {
                host: LOOPBACK.into(),
                port: DEFAULT_PORT
            })
        );
    }

    #[test]
    fn serve_reads_flags() {
        let parsed = parse(&strings(&["serve", "--port", "9000"]));
        assert_eq!(
            parsed,
            Ok(Command::Serve {
                host: LOOPBACK.into(),
                port: 9000
            })
        );
        assert!(parse(&strings(&["serve", "--port", "x"])).is_err());
        assert!(parse(&strings(&["serve", "--port"])).is_err());
    }

    #[test]
    fn mcp_and_unknown() {
        assert_eq!(parse(&strings(&["mcp"])), Ok(Command::Mcp));
        assert!(parse(&strings(&["bogus"])).is_err());
        assert!(parse(&[]).is_err());
    }
}
