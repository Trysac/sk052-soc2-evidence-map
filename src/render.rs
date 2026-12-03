//! Report rendering in JSON and Markdown. Only names and ids are written, never file contents.

use std::fmt::Write;

use crate::data::Data;
use crate::scan::{R07_ID, R07_TITLE, Report};

const BS: char = '\\';

/// The notice carried by every generated report.
#[must_use]
pub fn notice(verified: &str) -> String {
    let a = "Not legal advice. Criteria data last verified";
    let b = "This file-only evidence map is not an audit, attestation";
    let c = "or certification; a human auditor must review it.";
    format!("{a} {verified}. {b} {c}")
}

fn q(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => {
                out.push(BS);
                out.push('"');
            }
            '\\' => {
                out.push(BS);
                out.push(BS);
            }
            '\n' => {
                out.push(BS);
                out.push('n');
            }
            '\r' => {
                out.push(BS);
                out.push('r');
            }
            '\t' => {
                out.push(BS);
                out.push('t');
            }
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "{BS}u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn obj(pairs: &[(&str, String)]) -> String {
    let mut parts = Vec::new();
    for (key, value) in pairs {
        parts.push(format!("{}:{value}", q(key)));
    }
    format!("{{{}}}", parts.join(","))
}

fn arr(items: &[String]) -> String {
    format!("[{}]", items.join(","))
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|")
}

/// Renders the report as one line of JSON ending in a newline.
#[must_use]
pub fn json(report: &Report) -> String {
    let mut criteria = Vec::new();
    for row in &report.criteria {
        let c = &row.criterion;
        criteria.push(obj(&[
            ("id", q(&c.id)),
            ("category", q(&c.category)),
            ("title", q(&c.title)),
            ("rule", q(&c.rule)),
            ("status", q(row.status)),
            ("evidence_count", row.evidence_count.to_string()),
            ("owner", q(&c.owner)),
            ("verified", q(&c.verified)),
        ]));
    }
    let mut evidence = Vec::new();
    for e in &report.evidence {
        evidence.push(obj(&[
            ("criterion", q(&e.criterion)),
            ("rule", q(&e.rule)),
            ("file", q(&e.file)),
        ]));
    }
    let mut gaps = Vec::new();
    for g in &report.gaps {
        gaps.push(obj(&[
            ("rule", q(&g.rule)),
            ("criterion", q(&g.criterion)),
            ("severity", q(g.severity)),
            ("file", q(&g.file)),
            ("message", q(&g.message)),
            ("owner", q(&g.owner)),
        ]));
    }
    let mut out = obj(&[
        ("tool", q("soc2map")),
        ("criteria_verified", q(&report.verified)),
        ("notice", q(&notice(&report.verified))),
        ("criteria", arr(&criteria)),
        ("evidence", arr(&evidence)),
        ("gaps", arr(&gaps)),
    ]);
    out.push('\n');
    out
}

/// Renders the report as Markdown; `with_index` appends the evidence index.
#[must_use]
pub fn md(report: &Report, with_index: bool) -> String {
    let mut l: Vec<String> = vec![
        "# SOC 2 evidence map".to_string(),
        String::new(),
        format!("> {}", notice(&report.verified)),
        String::new(),
        format!("criteria_verified: {}", report.verified),
        String::new(),
        "## Criteria".to_string(),
        String::new(),
        "| Criterion | Category | Status | Evidence files | Owner |".to_string(),
        "|---|---|---|---|---|".to_string(),
    ];
    for row in &report.criteria {
        if row.status == "out_of_scope" {
            continue;
        }
        let c = &row.criterion;
        l.push(format!(
            "| {} | {} | {} | {} | {} |",
            cell(&c.id),
            cell(&c.category),
            row.status,
            row.evidence_count,
            cell(&c.owner)
        ));
    }
    l.push(String::new());
    l.push("## Gaps".to_string());
    l.push(String::new());
    if report.gaps.is_empty() {
        l.push("No gaps.".to_string());
    }
    for g in &report.gaps {
        l.push(format!(
            "- `{}` {} {} ({}): {} Suggested owner: {}",
            cell(&g.file),
            g.criterion,
            g.rule,
            g.severity,
            g.message,
            g.owner
        ));
    }
    if with_index {
        l.push(String::new());
        l.push("## Evidence index".to_string());
        l.push(String::new());
        if report.evidence.is_empty() {
            l.push("No evidence files found.".to_string());
        }
        for e in &report.evidence {
            l.push(format!("- {} {}: `{}`", e.criterion, e.rule, cell(&e.file)));
        }
    }
    let mut out = l.join("\n");
    out.push('\n');
    out
}

fn criterion_of<'a>(data: &'a Data, rule: &str) -> &'a str {
    data.criteria
        .iter()
        .find(|c| c.rule == rule)
        .map_or("*", |c| c.id.as_str())
}

/// Lists the rules as JSON.
#[must_use]
pub fn rules_json(data: &Data) -> String {
    let mut items = Vec::new();
    for r in &data.rules {
        items.push(obj(&[
            ("id", q(&r.id)),
            ("criterion", q(criterion_of(data, &r.id))),
            ("title", q(&r.title)),
            ("fix", q(&r.fix)),
        ]));
    }
    items.push(obj(&[
        ("id", q(R07_ID)),
        ("criterion", q("*")),
        ("title", q(R07_TITLE)),
        (
            "fix",
            q("Re-verify the criteria data and update its verification date."),
        ),
    ]));
    let mut out = obj(&[("rules", arr(&items))]);
    out.push('\n');
    out
}

/// Lists the rules as a Markdown table.
#[must_use]
pub fn rules_md(data: &Data) -> String {
    let mut l = vec![
        "| Rule | Criterion | Title |".to_string(),
        "|---|---|---|".to_string(),
    ];
    for r in &data.rules {
        let c = criterion_of(data, &r.id);
        l.push(format!("| {} | {} | {} |", r.id, c, cell(&r.title)));
    }
    l.push(format!("| {R07_ID} | * | {R07_TITLE} |"));
    let mut out = l.join("\n");
    out.push('\n');
    out
}
