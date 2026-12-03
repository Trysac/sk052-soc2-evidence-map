//! Command-line tests: exit codes 0, 1 and 2, both formats, scope files and the real binary.

mod common;

use std::path::Path;
use std::process::Command;

use common::{PARTS, TempDir, build};
use soc2_evidence_map::cli;

const DAY: i64 = 20_000;
const FORMATS: [&str; 2] = ["--format json", "--format md"];

fn cmd(parts: &str, subs: &[(&str, &Path)]) -> Vec<String> {
    let mut args = Vec::new();
    for word in parts.split_whitespace() {
        let sub = subs.iter().find(|(name, _)| *name == word);
        match sub {
            Some((_, path)) => args.push(path.to_string_lossy().into_owned()),
            None => args.push(word.to_string()),
        }
    }
    args
}

fn run(parts: &str, dir: &Path) -> cli::Output {
    cli::run(&cmd(parts, &[("DIR", dir)]), DAY)
}

#[test]
fn exit_zero_without_findings_in_both_formats() {
    let dir = TempDir::create();
    build(&dir, None);
    for format in FORMATS {
        let out = run(&format!("scan DIR {format}"), dir.path());
        assert_eq!(out.code, 0, "{format}");
        assert_eq!(out.stderr, "");
        assert!(out.stdout.contains("Not legal advice."));
    }
    let json = run("scan DIR --format json", dir.path());
    assert!(json.stdout.starts_with('{'));
    let md = run("scan DIR --format md", dir.path());
    assert!(md.stdout.starts_with("# SOC 2 evidence map"));
    assert!(md.stdout.contains("No gaps."));
    assert_eq!(run("scan DIR", dir.path()), json);
}

#[test]
fn exit_one_when_a_rule_fires() {
    for (rule, _, _) in PARTS {
        let dir = TempDir::create();
        build(&dir, Some(rule));
        let out = run("scan DIR --format md", dir.path());
        assert_eq!(out.code, 1, "{rule}");
        assert!(out.stdout.contains(rule));
    }
}

#[test]
fn empty_repo_lists_every_gap() {
    let dir = TempDir::create();
    let out = run("scan DIR --today 2026-12-04", dir.path());
    assert_eq!(out.code, 1);
    for (rule, _, _) in PARTS {
        assert!(out.stdout.contains(rule), "{rule}");
    }
}

#[test]
fn default_today_drives_r07() {
    let dir = TempDir::create();
    build(&dir, None);
    let args = cmd("scan DIR", &[("DIR", dir.path())]);
    assert_eq!(cli::run(&args, DAY).code, 0);
    let late = cli::run(&args, 30_000);
    assert_eq!(late.code, 0);
    assert!(late.stdout.contains("SK052-R07"));
}

#[test]
fn exit_two_on_usage_errors() {
    let dir = TempDir::create();
    build(&dir, None);
    let cases = [
        "",
        "bogus",
        "scan",
        "scan DIR --format xml",
        "scan DIR --format",
        "scan DIR --bogus",
        "scan DIR DIR",
        "scan DIR --today 2026-02-30",
        "report DIR --format md",
        "rules DIR",
        "scan DIR --scope",
    ];
    for parts in cases {
        let out = run(parts, dir.path());
        assert_eq!(out.code, 2, "{parts}");
        assert!(out.stderr.contains("error["), "{parts}");
        assert_eq!(out.stdout, "", "{parts}");
    }
}

#[test]
fn missing_directory_exits_two() {
    let dir = TempDir::create();
    let missing = dir.path().join("missing");
    let out = cli::run(&cmd("scan DIR", &[("DIR", &missing)]), DAY);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("not_a_directory"));
}

#[test]
fn scope_file_limits_the_scan() {
    let repo = TempDir::create();
    let scope = TempDir::create();
    scope.write("scope.yaml", "criteria: [CC6.1]\n");
    let subs = [
        ("DIR", repo.path()),
        ("SCOPE", &scope.path().join("scope.yaml")),
    ];
    let out = cli::run(&cmd("scan DIR --scope SCOPE --format md", &subs), DAY);
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("SK052-R03"));
    assert!(!out.stdout.contains("SK052-R01"));
}

#[test]
fn bad_scope_files_exit_two() {
    let repo = TempDir::create();
    let scope = TempDir::create();
    scope.write("empty.yaml", "");
    scope.write("big.yaml", &"#".repeat(70_000));
    let cases = [
        ("missing.yaml", "io"),
        ("empty.yaml", "invalid_data"),
        ("big.yaml", "limit_exceeded"),
    ];
    for (file, code) in cases {
        let path = scope.path().join(file);
        let subs = [("DIR", repo.path()), ("SCOPE", path.as_path())];
        let out = cli::run(&cmd("scan DIR --scope SCOPE", &subs), DAY);
        assert_eq!(out.code, 2, "{file}");
        assert!(out.stderr.contains(code), "{file}");
    }
}

#[test]
fn report_adds_the_evidence_index() {
    let dir = TempDir::create();
    build(&dir, None);
    let out = run("report DIR --today 2026-12-04", dir.path());
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("## Evidence index"));
    assert!(out.stdout.contains("docs/access-control-policy.md"));
}

#[test]
fn rules_and_help() {
    let dir = TempDir::create();
    for parts in ["rules", "rules --format md", "rules --format json"] {
        let out = run(parts, dir.path());
        assert_eq!(out.code, 0, "{parts}");
        for id in ["SK052-R01", "SK052-R02", "SK052-R03", "SK052-R04"] {
            assert!(out.stdout.contains(id));
        }
        assert!(out.stdout.contains("SK052-R07"));
    }
    for parts in ["--help", "-h", "help"] {
        let out = run(parts, dir.path());
        assert_eq!(out.code, 0);
        assert!(out.stdout.contains("soc2-evidence-map"));
    }
}

#[test]
fn two_runs_are_byte_identical() {
    let dir = TempDir::create();
    build(&dir, Some("SK052-R05"));
    let a = run("scan DIR --format md", dir.path());
    let b = run("scan DIR --format md", dir.path());
    assert_eq!(a, b);
}

fn bin(args: &[&str]) -> std::process::Output {
    let exe = env!("CARGO_BIN_EXE_soc2map");
    Command::new(exe).args(args).output().unwrap()
}

#[test]
fn the_binary_exits_with_the_documented_codes() {
    let full = TempDir::create();
    build(&full, None);
    let empty = TempDir::create();
    let full_path = full.path().to_str().unwrap();
    let empty_path = empty.path().to_str().unwrap();
    let ok = bin(&[
        "scan",
        full_path,
        "--format",
        "json",
        "--today",
        "2026-12-04",
    ]);
    assert_eq!(ok.status.code(), Some(0));
    let gaps = bin(&["scan", empty_path, "--format", "md"]);
    assert_eq!(gaps.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&gaps.stdout).contains("Not legal advice."));
    let usage = bin(&["scan"]);
    assert_eq!(usage.status.code(), Some(2));
    assert_ne!(usage.stderr.len(), 0);
}
