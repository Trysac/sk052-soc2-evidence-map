//! Command-line front end, free of process and clock access so it can be tested directly.

use std::fs;
use std::path::Path;

use crate::{Error, data, date, render, scan};

const MAX_SCOPE_BYTES: u64 = 65_536;

const USAGE_LINES: [&str; 7] = [
    "soc2-evidence-map (soc2map): map SOC 2 criteria to repo evidence. Not legal advice.",
    "usage:",
    "  soc2map scan <dir> [--scope scope.yaml] [--format json|md] [--today YYYY-MM-DD]",
    "  soc2map report <dir> [--scope scope.yaml] [--today YYYY-MM-DD]",
    "  soc2map rules [--format json|md]",
    "exit codes: 0 no error findings, 1 findings, 2 usage error. R07 is a warning and reads the clock; pin it with --today",
    "",
];

/// The result of one invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// Text for standard output.
    pub stdout: String,
    /// Text for standard error.
    pub stderr: String,
    /// Process exit code: 0 no findings, 1 findings, 2 usage error.
    pub code: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Json,
    Md,
}

#[derive(Default)]
struct Opts {
    dir: Option<String>,
    format: Option<Format>,
    scope: Option<String>,
    today: Option<String>,
}

fn usage_text() -> String {
    USAGE_LINES.join("\n")
}

fn take_value(iter: &mut std::slice::Iter<'_, String>, name: &str) -> Result<String, Error> {
    match iter.next() {
        Some(v) => Ok(v.clone()),
        None => Err(Error::usage(&format!("{name} needs a value"))),
    }
}

fn parse_format(value: &str) -> Result<Format, Error> {
    match value {
        "json" => Ok(Format::Json),
        "md" => Ok(Format::Md),
        _ => Err(Error::usage("--format must be json or md")),
    }
}

fn parse_opts(args: &[String]) -> Result<Opts, Error> {
    let mut opts = Opts::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--format" => {
                let value = take_value(&mut iter, "--format")?;
                opts.format = Some(parse_format(&value)?);
            }
            "--scope" => opts.scope = Some(take_value(&mut iter, "--scope")?),
            "--today" => opts.today = Some(take_value(&mut iter, "--today")?),
            other if other.starts_with("--") => return Err(Error::usage("unknown option")),
            other => {
                if opts.dir.is_some() {
                    return Err(Error::usage("only one directory is accepted"));
                }
                opts.dir = Some(other.to_string());
            }
        }
    }
    Ok(opts)
}

fn read_scope(path: &str) -> Result<String, Error> {
    let meta = fs::metadata(path).map_err(|_| Error::Io)?;
    if meta.len() > MAX_SCOPE_BYTES {
        return Err(Error::LimitExceeded);
    }
    fs::read_to_string(path).map_err(|_| Error::Io)
}

fn scan_command(cmd: &str, opts: &Opts, today: i64) -> Result<(String, i32), Error> {
    let Some(dir) = &opts.dir else {
        return Err(Error::usage("missing directory"));
    };
    if cmd == "report" && opts.format.is_some() {
        return Err(Error::usage("report always writes Markdown"));
    }
    let criteria_data = data::parse(data::EMBEDDED)?;
    let today = match &opts.today {
        Some(text) => date::parse_days(text)?,
        None => today,
    };
    let scope = match &opts.scope {
        Some(path) => Some(scan::parse_scope(&read_scope(path)?)?),
        None => None,
    };
    let root = Path::new(dir);
    let report = scan::scan(root, &criteria_data, scope.as_deref(), today)?;
    let text = match (cmd, opts.format) {
        ("report", _) => render::md(&report, true),
        (_, Some(Format::Md)) => render::md(&report, false),
        _ => render::json(&report),
    };
    let errors = report.gaps.iter().any(|g| g.severity == "error");
    Ok((text, i32::from(errors)))
}

fn rules_command(opts: &Opts) -> Result<(String, i32), Error> {
    if opts.dir.is_some() || opts.scope.is_some() || opts.today.is_some() {
        return Err(Error::usage("rules takes only --format"));
    }
    let criteria_data = data::parse(data::EMBEDDED)?;
    let text = if opts.format == Some(Format::Md) {
        render::rules_md(&criteria_data)
    } else {
        render::rules_json(&criteria_data)
    };
    Ok((text, 0))
}

fn dispatch(args: &[String], today: i64) -> Result<(String, i32), Error> {
    let Some((cmd, rest)) = args.split_first() else {
        return Err(Error::usage("missing command"));
    };
    match cmd.as_str() {
        "-h" | "--help" | "help" => Ok((usage_text(), 0)),
        "scan" | "report" => scan_command(cmd, &parse_opts(rest)?, today),
        "rules" => rules_command(&parse_opts(rest)?),
        _ => Err(Error::usage("unknown command")),
    }
}

/// Runs one command line (without the program name). `default_today` is the day count used
/// when `--today` is absent, so the caller supplies the clock.
#[must_use]
pub fn run(args: &[String], default_today: i64) -> Output {
    match dispatch(args, default_today) {
        Ok((stdout, code)) => Output {
            stdout,
            stderr: String::new(),
            code,
        },
        Err(err) => Output {
            stdout: String::new(),
            stderr: format!("error[{}]: {err}\n{}", err.code(), usage_text()),
            code: 2,
        },
    }
}
