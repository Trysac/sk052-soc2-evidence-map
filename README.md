# trysac-soc2-evidence-map

Map SOC 2 trust criteria (Security, Availability, Confidentiality) to evidence found in a repository, its infrastructure-as-code and its CI configuration, and list gaps with suggested owners. The scan is file-only: no network, no cloud access, no execution of the analysed code. Only file names and rule ids are printed, never file contents.

> Not legal advice. Criteria data last verified 2026-12-03 (re-check before each delivery). The map is not an audit, an attestation or a certification; a human auditor must review it.

## Problem

A startup that must show SOC 2 to B2B customers often reaches the audit without knowing which evidence its code already produces. soc2map checks six criteria against the files of a repository and reports which are covered and which have gaps.

## Install

The library crate is `soc2_evidence_map` and the binary is `soc2map`. The code uses only the Rust standard library (edition 2024, rust-version 1.88). From a checkout run `cargo build --release`; the binary is `target/release/soc2map`.

## Use it in an agent

The skill is the folder `skill/soc2-evidence-map/`. Copy it to where your agent looks for skills; for Claude Code:

```sh
git clone --depth 1 https://github.com/Trysac/sk052-soc2-evidence-map.git
mkdir -p ~/.claude/skills
cp -r sk052-soc2-evidence-map/skill/soc2-evidence-map ~/.claude/skills/
```

Start a new session and ask for the task ("Prepare me for SOC 2.") or call it by name: `/soc2-evidence-map`.

## Usage

Library use (this example runs as a doc test):

```rust
use soc2_evidence_map::{data, date, render, scan};
use std::path::Path;
fn main() -> Result<(), soc2_evidence_map::Error> {
    let criteria = data::parse(data::EMBEDDED)?;
    let today = date::parse_days("2026-12-04")?;
    let report = scan::scan(Path::new("."), &criteria, None, today)?;
    println!("{}", render::md(&report, false));
    Ok(())
}
```

Command line: `soc2map scan <dir> [--scope scope.yaml] [--format json|md] [--today YYYY-MM-DD]` prints the criteria matrix and gaps; `soc2map report <dir> [--scope scope.yaml] [--today YYYY-MM-DD]` writes Markdown with an evidence index; `soc2map rules [--format json|md]` lists the rules. A scope file lists criteria as `- CC6.1` items or as `criteria: [CC6.1, A1.3]`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | no error-severity gap; a warning (R07) alone keeps exit code 0 |
| 1 | at least one error-severity gap (rules R01 to R06) |
| 2 | usage error: bad flag or value, missing directory, unreadable or oversized scope file, invalid date, malformed data |

## Public API

- `scan::scan(root, &data, scope, today) -> Result<Report, Error>`, `scan::parse_scope(text)`.
- `data::parse(text)`, `data::EMBEDDED`, `date::parse_days(text)`, `date::today_from_unix(secs)`.
- `render::json`, `render::md`, `render::rules_json`, `render::rules_md`, `render::notice`.
- `cli::run(args, default_today) -> Output` with `stdout`, `stderr` and `code`.
- `Error` is `#[non_exhaustive]` with `code()`: `usage`, `not_a_directory`, `io`, `invalid_date`, `invalid_data`, `limit_exceeded`.
- Limits: directory depth 20; 50,000 files; 1 MiB read per file; 20 evidence files per rule; criteria data 256 KiB; scope file 64 KiB and 100 ids; dates from 1970-01-01 to 9999-12-31.
- Options: `--today` pins the date; without it the binary uses the system clock, and the library requires `today` as an argument.

## Security

The threat model, with its defended and undefended risks, is in [docs/SECURITY.md](docs/SECURITY.md).
