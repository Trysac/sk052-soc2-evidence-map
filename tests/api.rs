//! Library tests: every rule with a positive and a negative case, limits, scope and rendering.

mod common;

use common::{PARTS, TempDir, build};
use proptest::prelude::*;
use soc2_evidence_map::{Error, data, date, render, scan};

const ALL_RULES: [&str; 6] = [
    "SK052-R01",
    "SK052-R02",
    "SK052-R03",
    "SK052-R04",
    "SK052-R05",
    "SK052-R06",
];

fn today() -> i64 {
    date::parse_days("2026-12-04").unwrap()
}

fn run_scan(dir: &TempDir, scope: Option<&[String]>, day: i64) -> scan::Report {
    let criteria = data::parse(data::EMBEDDED).unwrap();
    scan::scan(dir.path(), &criteria, scope, day).unwrap()
}

fn gap_rules(report: &scan::Report) -> Vec<&str> {
    report.gaps.iter().map(|g| g.rule.as_str()).collect()
}

fn has_gap(files: &[(&str, &str)], rule: &str) -> bool {
    let dir = TempDir::create();
    for (path, content) in files {
        dir.write(path, content);
    }
    let report = run_scan(&dir, None, today());
    gap_rules(&report).contains(&rule)
}

#[test]
fn complete_repo_has_no_gaps() {
    let dir = TempDir::create();
    build(&dir, None);
    let report = run_scan(&dir, None, today());
    assert_eq!(report.gaps, vec![]);
    assert!(report.criteria.iter().all(|r| r.status == "covered"));
    assert_eq!(report.evidence.len(), 6);
}

#[test]
fn every_rule_fires_without_its_evidence_and_stays_quiet_with_it() {
    for (rule, _, _) in PARTS {
        let without = TempDir::create();
        build(&without, Some(rule));
        let report = run_scan(&without, None, today());
        assert_eq!(gap_rules(&report), vec![rule]);
        let gap = &report.gaps[0];
        assert_ne!(gap.file, ".");
        assert_ne!(gap.owner, "");
        let with = TempDir::create();
        build(&with, None);
        assert_eq!(run_scan(&with, None, today()).gaps, vec![]);
    }
}

#[test]
fn empty_repo_reports_every_gap() {
    let dir = TempDir::create();
    let report = run_scan(&dir, None, today());
    assert_eq!(gap_rules(&report), ALL_RULES);
    assert!(report.criteria.iter().all(|r| r.status == "gap"));
}

#[test]
fn codeowners_and_dependabot_are_not_evidence() {
    let files = [
        (".github/CODEOWNERS", "* @example-team\n"),
        (".github/dependabot.yml", "version: 2\n"),
        ("infra/branch.tf", "required_approving_review_count = 0\n"),
    ];
    assert!(has_gap(&files, "SK052-R01"));
    assert!(has_gap(&files, "SK052-R02"));
}

#[test]
fn code_owner_review_requirement_is_evidence() {
    let files = [("infra/rules.tf", "require_code_owner_reviews = true\n")];
    assert!(!has_gap(&files, "SK052-R01"));
}

#[test]
fn false_or_commented_encryption_is_still_a_gap() {
    let bad = "# not encrypted\nstorage_encrypted = false\nencrypted = false\nkms_key_id = \"\"\n";
    assert!(has_gap(&[("infra/db.tf", bad)], "SK052-R04"));
    let commented = "# storage_encrypted = true\n";
    assert!(has_gap(&[("infra/db.tf", commented)], "SK052-R04"));
}

#[test]
fn declared_encryption_is_evidence() {
    let samples = [
        ("infra/db.tf", "kms_key_id = \"alias/data\"\n"),
        ("cf/db.yaml", "Encrypted: true\n"),
        ("infra/s3.tf", "server_side_encryption_configuration {\n"),
    ];
    for sample in samples {
        assert!(!has_gap(&[sample], "SK052-R04"), "{sample:?}");
    }
}

#[test]
fn scanner_counts_only_inside_ci_files() {
    assert!(has_gap(&[("docs/notes.yml", "cargo audit\n")], "SK052-R02"));
    let commented = [(".github/workflows/ci.yml", "# cargo audit\n")];
    assert!(has_gap(&commented, "SK052-R02"));
    let gitlab = [(".gitlab-ci.yml", "scan:\n  script: trivy fs .\n")];
    assert!(!has_gap(&gitlab, "SK052-R02"));
}

#[test]
fn stale_data_raises_r07_only_after_180_days() {
    let dir = TempDir::create();
    build(&dir, None);
    let edge = date::parse_days("2027-06-01").unwrap();
    assert_eq!(run_scan(&dir, None, edge).gaps, vec![]);
    let late = date::parse_days("2027-06-02").unwrap();
    let report = run_scan(&dir, None, late);
    assert_eq!(report.gaps.len(), 6);
    for gap in &report.gaps {
        assert_eq!(gap.rule, "SK052-R07");
        assert_eq!(gap.severity, "warning");
        assert_eq!(gap.file, "data/criteria.yaml");
    }
}

#[test]
fn partial_scope_limits_the_matrix() {
    let dir = TempDir::create();
    let scope = vec!["CC6.1".to_string()];
    let report = run_scan(&dir, Some(&scope), today());
    assert_eq!(gap_rules(&report), vec!["SK052-R03"]);
    let skipped = report
        .criteria
        .iter()
        .filter(|r| r.status == "out_of_scope");
    assert_eq!(skipped.count(), 5);
}

#[test]
fn scope_errors() {
    let dir = TempDir::create();
    let criteria = data::parse(data::EMBEDDED).unwrap();
    let unknown = vec!["ZZ9.9".to_string()];
    let result = scan::scan(dir.path(), &criteria, Some(&unknown), today());
    assert!(matches!(result, Err(Error::InvalidData(_))));
}

#[test]
fn scope_file_parsing() {
    let text = "system: web\ncriteria: [CC6.1, \"A1.3\"]\n- CC7.4\n- CC7.4 # dup\n";
    assert_eq!(scan::parse_scope(text).unwrap(), ["CC6.1", "A1.3", "CC7.4"]);
    assert!(matches!(scan::parse_scope(""), Err(Error::InvalidData(_))));
    assert!(matches!(
        scan::parse_scope("criteria:\n"),
        Err(Error::InvalidData(_))
    ));
    let big = "#".repeat(70_000);
    assert_eq!(scan::parse_scope(&big), Err(Error::LimitExceeded));
    let ids: Vec<String> = (0..101).map(|i| format!("- X{i}")).collect();
    let many = ids.join("\n");
    assert_eq!(scan::parse_scope(&many), Err(Error::LimitExceeded));
}

#[test]
fn missing_directory_and_file_roots_are_rejected() {
    let dir = TempDir::create();
    let criteria = data::parse(data::EMBEDDED).unwrap();
    let missing = dir.path().join("missing");
    let result = scan::scan(&missing, &criteria, None, today());
    assert_eq!(result, Err(Error::NotADirectory));
    dir.write("file.txt", "x");
    let file = dir.path().join("file.txt");
    assert_eq!(
        scan::scan(&file, &criteria, None, today()),
        Err(Error::NotADirectory)
    );
}

#[test]
fn deep_trees_hit_the_depth_limit() {
    let dir = TempDir::create();
    dir.write(&format!("{}f.txt", "d/".repeat(22)), "x");
    let criteria = data::parse(data::EMBEDDED).unwrap();
    let result = scan::scan(dir.path(), &criteria, None, today());
    assert_eq!(result, Err(Error::LimitExceeded));
}

#[test]
fn vendored_and_vcs_folders_are_skipped() {
    let dir = TempDir::create();
    dir.write("node_modules/docs/access-control-policy.md", "x");
    dir.write(".git/incident-response-plan.md", "x");
    let report = run_scan(&dir, None, today());
    assert_eq!(gap_rules(&report), ALL_RULES);
}

#[test]
fn output_never_contains_file_contents() {
    let dir = TempDir::create();
    let secret = "password = \"hunter2-SECRET\"\nstorage_encrypted = false\n";
    dir.write("infra/secrets.tf", secret);
    dir.write(".env", "TOKEN=abc123xyz\n");
    let report = run_scan(&dir, None, today());
    for text in [render::json(&report), render::md(&report, true)] {
        assert!(!text.contains("hunter2"));
        assert!(!text.contains("abc123xyz"));
    }
}

#[test]
fn output_is_deterministic() {
    let dir = TempDir::create();
    build(&dir, Some("SK052-R03"));
    let a = run_scan(&dir, None, today());
    let b = run_scan(&dir, None, today());
    assert_eq!(render::json(&a), render::json(&b));
    assert_eq!(render::md(&a, true), render::md(&b, true));
}

#[test]
fn renderers_carry_notice_and_date() {
    let dir = TempDir::create();
    let report = run_scan(&dir, None, today());
    let json = render::json(&report);
    assert!(json.contains("Not legal advice."));
    assert!(json.contains("\"criteria_verified\":\"2026-12-03\""));
    assert!(json.ends_with('\n'));
    let md = render::md(&report, false);
    assert!(md.contains("Not legal advice."));
    assert!(md.contains("criteria_verified: 2026-12-03"));
    assert!(!md.contains("Evidence index"));
}

#[test]
fn renderers_escape_special_characters() {
    let gap = scan::Gap {
        rule: "R".to_string(),
        criterion: "C".to_string(),
        severity: "error",
        file: "a|b".to_string(),
        message: "q\"b\\ \n\u{1}\r\t".to_string(),
        owner: "o".to_string(),
    };
    let report = scan::Report {
        verified: "2026-12-03".to_string(),
        criteria: vec![],
        evidence: vec![],
        gaps: vec![gap],
    };
    assert!(render::json(&report).contains(r#"q\"b\\ \n\u0001\r\t"#));
    assert!(render::md(&report, true).contains("`a\\|b`"));
    assert!(render::md(&report, true).contains("No evidence files found."));
}

#[test]
fn rules_listings_include_every_rule() {
    let criteria = data::parse(data::EMBEDDED).unwrap();
    for text in [render::rules_json(&criteria), render::rules_md(&criteria)] {
        for id in ALL_RULES {
            assert!(text.contains(id), "{id}");
        }
        assert!(text.contains("SK052-R07"));
    }
}

#[test]
fn embedded_data_is_consistent() {
    let criteria = data::parse(data::EMBEDDED).unwrap();
    assert_eq!(criteria.criteria.len(), 6);
    assert_eq!(criteria.rules.len(), 6);
    assert_eq!(criteria.verified, "2026-12-03");
}

#[test]
fn malformed_data_is_rejected() {
    let head = "criteria_verified: 2026-12-03\n";
    let cases = [
        "foo\n".to_string(),
        "  x: y\n".to_string(),
        format!("{head}criteria:\n    id: C1\n"),
        format!("{head}criteria:\n  - id: C1\n"),
        format!("{head}rules:\n  - id: R\n"),
        head.to_string(),
        "criteria:\n  - id: C1\n".to_string(),
    ];
    for text in cases {
        assert!(
            matches!(data::parse(&text), Err(Error::InvalidData(_))),
            "{text}"
        );
    }
    let bad_date = "criteria_verified: 2026-13-45\n";
    assert_eq!(data::parse(bad_date), Err(Error::InvalidDate));
    let big = "#".repeat(300_000);
    assert_eq!(data::parse(&big), Err(Error::LimitExceeded));
}

#[test]
fn unknown_rule_reference_is_rejected() {
    let text = "criteria_verified: 2026-12-03\ncriteria:\n  - id: C1\n    category: Security\n    \
title: t\n    rule: NOPE\n    owner: o\n    verified: 2026-12-03\nrules:\n  - id: R\n    title: t\n    fix: f\n";
    let criteria = data::parse(text).unwrap();
    let dir = TempDir::create();
    let result = scan::scan(dir.path(), &criteria, None, today());
    assert!(matches!(result, Err(Error::InvalidData(_))));
}

#[test]
fn errors_have_stable_codes_and_short_messages() {
    let cases = [
        (Error::usage("x"), "usage"),
        (Error::NotADirectory, "not_a_directory"),
        (Error::Io, "io"),
        (Error::InvalidDate, "invalid_date"),
        (Error::invalid("x"), "invalid_data"),
        (Error::LimitExceeded, "limit_exceeded"),
    ];
    for (err, code) in cases {
        assert_eq!(err.code(), code);
        assert_ne!(err.to_string(), "");
    }
    let long = Error::usage(&"x".repeat(500));
    assert!(long.to_string().chars().count() <= 220);
}

proptest! {
    #[test]
    fn consecutive_days_differ_by_one(y in 1970i64..3000, m in 1i64..=12, d in 1i64..28) {
        let a = date::parse_days(&format!("{y:04}-{m:02}-{d:02}")).unwrap();
        let b = date::parse_days(&format!("{y:04}-{m:02}-{:02}", d + 1)).unwrap();
        prop_assert_eq!(b - a, 1);
    }

    #[test]
    fn arbitrary_text_never_panics(s in "\\PC*") {
        let _ = date::parse_days(&s);
        let _ = scan::parse_scope(&s);
        let _ = data::parse(&s);
    }
}
