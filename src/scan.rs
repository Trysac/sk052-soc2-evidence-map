//! Repository scan: walks files, matches evidence rules and reports gaps. Names only, never contents.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::data::{Criterion, Data, Rule};
use crate::{Error, date};

/// Id of the stale-criteria-data rule.
pub const R07_ID: &str = "SK052-R07";
/// Title of the stale-criteria-data rule.
pub const R07_TITLE: &str = "Criteria data is older than 180 days";
/// Age in days above which criteria data counts as stale.
pub const STALE_AFTER_DAYS: i64 = 180;

const MAX_DEPTH: usize = 20;
const MAX_FILES: usize = 50_000;
const MAX_READ: u64 = 1_048_576;
const MAX_EVIDENCE_PER_RULE: usize = 20;
const MAX_SCOPE_BYTES: usize = 65_536;
const MAX_SCOPE_IDS: usize = 100;
const SKIPPED_DIRS: [&str; 3] = [".git", "node_modules", "target"];

/// A file that counts as evidence for a criterion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    /// Criterion id.
    pub criterion: String,
    /// Rule id.
    pub rule: String,
    /// Path relative to the scanned directory, with `/` separators.
    pub file: String,
}

/// A finding: missing evidence or stale criteria data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    /// Rule id.
    pub rule: String,
    /// Criterion id.
    pub criterion: String,
    /// `error` or `warning`.
    pub severity: &'static str,
    /// The file the finding cites; `.` for a repository-level gap.
    pub file: String,
    /// What is missing and the minimal fix.
    pub message: String,
    /// Suggested owner.
    pub owner: String,
}

/// One row of the criteria matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The criterion.
    pub criterion: Criterion,
    /// `covered`, `gap` or `out_of_scope`.
    pub status: &'static str,
    /// Number of evidence files found.
    pub evidence_count: usize,
}

/// The result of a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Date the criteria data was last verified.
    pub verified: String,
    /// The criteria matrix.
    pub criteria: Vec<Row>,
    /// Evidence files found.
    pub evidence: Vec<Evidence>,
    /// Findings, sorted by rule then criterion.
    pub gaps: Vec<Gap>,
}

struct FileEntry {
    rel: String,
    path: PathBuf,
}

fn collect(dir: &Path, prefix: &str, depth: usize, out: &mut Vec<FileEntry>) -> Result<(), Error> {
    if depth > MAX_DEPTH {
        return Err(Error::LimitExceeded);
    }
    let reader = fs::read_dir(dir).map_err(|_| Error::Io)?;
    let mut entries: Vec<fs::DirEntry> = reader.filter_map(Result::ok).collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if SKIPPED_DIRS.contains(&name.as_str()) {
                continue;
            }
            let child = format!("{prefix}{name}/");
            collect(&entry.path(), &child, depth + 1, out)?;
        } else if kind.is_file() {
            if out.len() >= MAX_FILES {
                return Err(Error::LimitExceeded);
            }
            out.push(FileEntry {
                rel: format!("{prefix}{name}"),
                path: entry.path(),
            });
        }
    }
    Ok(())
}

fn read_capped(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let mut buf = Vec::new();
    file.take(MAX_READ).read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn normalize_line(line: &str) -> String {
    let code = line.split('#').next().unwrap_or("");
    let mut out = String::new();
    for c in code.chars() {
        if c.is_whitespace() || matches!(c, '"' | '\'' | ',') {
            continue;
        }
        out.extend(c.to_lowercase());
    }
    out
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn has_bounded(hay: &str, pat: &str) -> bool {
    hay.match_indices(pat).any(|(i, _)| {
        let before = hay[..i].chars().last();
        let after = hay[i + pat.len()..].chars().next();
        before.is_none_or(|c| !is_word(c)) && after.is_none_or(|c| !is_word(c))
    })
}

fn key_value(norm: &str, key: &str, pred: fn(&str) -> bool) -> bool {
    for (i, _) in norm.match_indices(key) {
        if norm[..i].chars().last().is_some_and(is_word) {
            continue;
        }
        let rest = &norm[i + key.len()..];
        if let Some(v) = rest.strip_prefix('=').or_else(|| rest.strip_prefix(':'))
            && pred(v)
        {
            return true;
        }
    }
    false
}

fn kv_match(norm: &str, pat: &str) -> bool {
    norm.match_indices(pat).any(|(i, _)| {
        let before = &norm[..i];
        if before.chars().last().is_some_and(char::is_alphanumeric) {
            return false;
        }
        !["not_", "no_", "non_"].iter().any(|s| before.ends_with(s))
    })
}

fn ci_match(raw: &str, pat: &str) -> bool {
    let t = raw.trim();
    let keyed = ["uses:", "run:", "script:"]
        .iter()
        .find_map(|k| t.find(k).map(|i| &t[i + k.len()..]));
    let value = keyed.or_else(|| t.strip_prefix("- ").filter(|r| !r.contains(':')));
    let Some(v) = value else {
        return false;
    };
    let v = v.trim();
    if v.starts_with("echo ") {
        return false;
    }
    if has_bounded(v, pat) {
        return true;
    }
    (1..pat.len())
        .filter(|k| pat.is_char_boundary(*k))
        .any(|k| {
            let spaced = format!("{} {}", &pat[..k], &pat[k..]);
            has_bounded(v, &spaced)
        })
}

fn is_positive(value: &str) -> bool {
    let digits: String = value.chars().take_while(char::is_ascii_digit).collect();
    digits.parse::<u64>().is_ok_and(|n| n > 0)
}

fn is_set(value: &str) -> bool {
    !value.is_empty() && !["null", "false", "none"].contains(&value)
}

fn line_matches(rule: &Rule, line: &str) -> bool {
    let norm = normalize_line(line);
    let raw = line.split('#').next().unwrap_or("").to_lowercase();
    for p in &rule.contains {
        let hit = if p.contains('=') || p.contains(':') {
            kv_match(&norm, p)
        } else if rule.path_has.is_empty() {
            has_bounded(&norm, p)
        } else {
            ci_match(&raw, p)
        };
        if hit {
            return true;
        }
    }
    rule.positive
        .iter()
        .any(|k| key_value(&norm, k, is_positive))
        || rule.nonempty.iter().any(|k| key_value(&norm, k, is_set))
}

fn file_matches(rule: &Rule, file: &FileEntry) -> bool {
    let lower = file.rel.to_lowercase();
    let base = lower.rsplit('/').next().unwrap_or("");
    if rule.name_has.iter().any(|n| base.contains(n.as_str())) {
        return true;
    }
    if !rule.has_content_patterns() {
        return false;
    }
    let ext = base.rsplit_once('.').map_or("", |(_, e)| e);
    if !rule.exts.iter().any(|e| e == ext) {
        return false;
    }
    if !rule.path_has.is_empty() && !rule.path_has.iter().any(|p| lower.contains(p.as_str())) {
        return false;
    }
    let Some(text) = read_capped(&file.path) else {
        return false;
    };
    text.lines().any(|l| line_matches(rule, l))
}

fn expected_path(rule: &Rule) -> String {
    if let Some(n) = rule.name_has.first() {
        return format!("docs/{n}.md");
    }
    if let Some(p) = rule.path_has.first() {
        return if p.ends_with('/') {
            format!("{p}ci.yml")
        } else {
            p.clone()
        };
    }
    let ext = rule.exts.first().map_or("tf", String::as_str);
    format!("infra/main.{ext}")
}

fn rule_gap(c: &Criterion, rule: &Rule) -> Gap {
    Gap {
        rule: rule.id.clone(),
        criterion: c.id.clone(),
        severity: "error",
        file: expected_path(rule),
        message: format!("{}. Fix: {}", rule.title, rule.fix),
        owner: c.owner.clone(),
    }
}

fn stale_gap(c: &Criterion, age: i64) -> Gap {
    Gap {
        rule: R07_ID.to_string(),
        criterion: c.id.clone(),
        severity: "warning",
        file: "data/criteria.yaml".to_string(),
        message: format!(
            "Criterion data verified on {} is {age} days old (limit {STALE_AFTER_DAYS}). \
             Re-verify it before relying on it.",
            c.verified
        ),
        owner: c.owner.clone(),
    }
}

fn assess(
    c: &Criterion,
    data: &Data,
    files: &[FileEntry],
    today: i64,
    report: &mut Report,
) -> Result<(), Error> {
    let Some(rule) = data.rules.iter().find(|r| r.id == c.rule) else {
        return Err(Error::invalid("criterion names an unknown rule"));
    };
    let mut hits: Vec<&FileEntry> = Vec::new();
    for file in files {
        if hits.len() >= MAX_EVIDENCE_PER_RULE {
            break;
        }
        if file_matches(rule, file) {
            hits.push(file);
        }
    }
    let status = if hits.is_empty() {
        report.gaps.push(rule_gap(c, rule));
        "gap"
    } else {
        "covered"
    };
    for hit in &hits {
        report.evidence.push(Evidence {
            criterion: c.id.clone(),
            rule: rule.id.clone(),
            file: hit.rel.clone(),
        });
    }
    let verified = date::parse_days(&c.verified)?;
    let age = today.saturating_sub(verified);
    if age > STALE_AFTER_DAYS {
        report.gaps.push(stale_gap(c, age));
    }
    report.criteria.push(Row {
        criterion: c.clone(),
        status,
        evidence_count: hits.len(),
    });
    Ok(())
}

fn check_scope(data: &Data, scope: Option<&[String]>) -> Result<(), Error> {
    let Some(ids) = scope else {
        return Ok(());
    };
    for id in ids {
        if !data.criteria.iter().any(|c| c.id == *id) {
            return Err(Error::invalid("scope names an unknown criterion"));
        }
    }
    Ok(())
}

/// Scans `root` and maps the criteria in `scope` (all when `None`) to evidence.
///
/// `today` is a day count from [`date::parse_days`] or [`date::today_from_unix`]; criteria
/// data older than 180 days at that day raises `SK052-R07`.
///
/// # Errors
///
/// Returns [`Error::NotADirectory`], [`Error::Io`], [`Error::LimitExceeded`] (depth over 20 or
/// over 50,000 files) or [`Error::InvalidData`] (unknown criterion or rule).
pub fn scan(
    root: &Path,
    data: &Data,
    scope: Option<&[String]>,
    today: i64,
) -> Result<Report, Error> {
    if !root.is_dir() {
        return Err(Error::NotADirectory);
    }
    check_scope(data, scope)?;
    let mut files = Vec::new();
    collect(root, "", 0, &mut files)?;
    let mut report = Report {
        verified: data.verified.clone(),
        criteria: Vec::new(),
        evidence: Vec::new(),
        gaps: Vec::new(),
    };
    for criterion in &data.criteria {
        let in_scope = scope.is_none_or(|s| s.contains(&criterion.id));
        if in_scope {
            assess(criterion, data, &files, today, &mut report)?;
        } else {
            report.criteria.push(Row {
                criterion: criterion.clone(),
                status: "out_of_scope",
                evidence_count: 0,
            });
        }
    }
    let key = |g: &Gap| (g.rule.clone(), g.criterion.clone());
    report.gaps.sort_by_key(key);
    Ok(report)
}

/// Parses a scope file: `- CC6.1` items and a `criteria: [CC6.1, A1.3]` line.
///
/// # Errors
///
/// Returns [`Error::LimitExceeded`] for text over 64 KiB or over 100 ids and
/// [`Error::InvalidData`] when no criterion is listed.
pub fn parse_scope(text: &str) -> Result<Vec<String>, Error> {
    if text.len() > MAX_SCOPE_BYTES {
        return Err(Error::LimitExceeded);
    }
    let mut ids: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        let mut tokens: Vec<&str> = Vec::new();
        if let Some(item) = line.strip_prefix("- ") {
            tokens.push(item);
        } else if let Some((key, value)) = line.split_once(':')
            && key.trim() == "criteria"
        {
            tokens.extend(value.split(','));
        }
        for token in tokens {
            let id = token
                .trim()
                .trim_matches(|c: char| matches!(c, '[' | ']' | '"' | '\''))
                .trim();
            if !id.is_empty() && !ids.iter().any(|x| x == id) {
                ids.push(id.to_string());
            }
        }
        if ids.len() > MAX_SCOPE_IDS {
            return Err(Error::LimitExceeded);
        }
    }
    if ids.is_empty() {
        return Err(Error::invalid("scope lists no criteria"));
    }
    Ok(ids)
}
