//! The `soc2map` command-line entry point.

use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use soc2_evidence_map::{cli, date};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let secs = now.map_or(0, |d| d.as_secs());
    let out = cli::run(&args, date::today_from_unix(secs));
    let _ = std::io::stdout().write_all(out.stdout.as_bytes());
    let _ = std::io::stderr().write_all(out.stderr.as_bytes());
    std::process::exit(out.code);
}
