//! Criteria and rule data, parsed from the embedded `criteria.yaml` (data only, never executed).

use std::collections::BTreeMap;

use crate::{Error, date};

/// The embedded criteria data file.
pub const EMBEDDED: &str = include_str!("data/criteria.yaml");

const MAX_DATA_BYTES: usize = 262_144;

type Record = BTreeMap<String, String>;

/// One SOC 2 trust criterion and the rule that checks its evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Criterion {
    /// Criterion id, for example `CC6.1`.
    pub id: String,
    /// Trust services category.
    pub category: String,
    /// Short title.
    pub title: String,
    /// Id of the rule that looks for evidence of this criterion.
    pub rule: String,
    /// Suggested owner of the evidence.
    pub owner: String,
    /// Date (`YYYY-MM-DD`) the criterion data was last verified.
    pub verified: String,
}

/// An evidence rule: what a gap means and which files count as evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// Rule id, for example `SK052-R01`.
    pub id: String,
    /// What is missing when the rule finds no evidence.
    pub title: String,
    /// The minimal artefact that closes the gap.
    pub fix: String,
    /// File extensions (lower case) whose contents are inspected.
    pub exts: Vec<String>,
    /// When not empty, a file path must contain one of these fragments.
    pub path_has: Vec<String>,
    /// Fragments that count as evidence when found in a normalised line.
    pub contains: Vec<String>,
    /// Keys whose value must be a number above zero.
    pub positive: Vec<String>,
    /// Keys whose value must be set (not empty, null, false or none).
    pub nonempty: Vec<String>,
    /// File name fragments that count as evidence on their own.
    pub name_has: Vec<String>,
}

impl Rule {
    /// Whether the rule inspects file contents, as opposed to file names only.
    #[must_use]
    pub fn has_content_patterns(&self) -> bool {
        let none = self.contains.is_empty() && self.positive.is_empty() && self.nonempty.is_empty();
        !none
    }
}

/// The parsed data file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Data {
    /// Date the criteria data was last verified.
    pub verified: String,
    /// The criteria, in file order.
    pub criteria: Vec<Criterion>,
    /// The rules, in file order.
    pub rules: Vec<Rule>,
}

fn field(rec: &Record, key: &str) -> Result<String, Error> {
    match rec.get(key) {
        Some(v) => Ok(v.clone()),
        None => Err(Error::invalid(&format!("missing field {key}"))),
    }
}

fn list(rec: &Record, key: &str) -> Vec<String> {
    let Some(raw) = rec.get(key) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for item in raw.split(';') {
        let item = item.trim().to_lowercase();
        if !item.is_empty() {
            items.push(item);
        }
    }
    items
}

fn build_criterion(rec: &Record) -> Result<Criterion, Error> {
    let criterion = Criterion {
        id: field(rec, "id")?,
        category: field(rec, "category")?,
        title: field(rec, "title")?,
        rule: field(rec, "rule")?,
        owner: field(rec, "owner")?,
        verified: field(rec, "verified")?,
    };
    date::parse_days(&criterion.verified)?;
    Ok(criterion)
}

fn build_rule(rec: &Record) -> Result<Rule, Error> {
    Ok(Rule {
        id: field(rec, "id")?,
        title: field(rec, "title")?,
        fix: field(rec, "fix")?,
        exts: list(rec, "exts"),
        path_has: list(rec, "path_has"),
        contains: list(rec, "contains"),
        positive: list(rec, "positive"),
        nonempty: list(rec, "nonempty"),
        name_has: list(rec, "name_has"),
    })
}

/// Parses the criteria data text.
///
/// # Errors
///
/// Returns [`Error::LimitExceeded`] for text over 256 KiB, [`Error::InvalidData`] for a malformed
/// file and [`Error::InvalidDate`] for a bad verification date.
pub fn parse(text: &str) -> Result<Data, Error> {
    if text.len() > MAX_DATA_BYTES {
        return Err(Error::LimitExceeded);
    }
    let mut verified: Option<String> = None;
    let mut section = String::new();
    let mut criteria_recs: Vec<Record> = Vec::new();
    let mut rule_recs: Vec<Record> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indented = line.len() != trimmed.len();
        let (body, starts_item) = match trimmed.strip_prefix("- ") {
            Some(rest) => (rest, true),
            None => (trimmed, false),
        };
        let Some((key, value)) = body.split_once(':') else {
            return Err(Error::invalid("expected key: value"));
        };
        let (key, value) = (key.trim(), value.trim());
        if !indented {
            if value.is_empty() {
                section = key.to_string();
            } else if key == "criteria_verified" {
                verified = Some(value.to_string());
            }
            continue;
        }
        let target = match section.as_str() {
            "criteria" => &mut criteria_recs,
            "rules" => &mut rule_recs,
            _ => return Err(Error::invalid("item outside a known section")),
        };
        if starts_item {
            target.push(Record::new());
        }
        let Some(rec) = target.last_mut() else {
            return Err(Error::invalid("field before the first item"));
        };
        rec.insert(key.to_string(), value.to_string());
    }
    let Some(verified) = verified else {
        return Err(Error::invalid("missing criteria_verified"));
    };
    date::parse_days(&verified)?;
    let mut criteria = Vec::new();
    for rec in &criteria_recs {
        criteria.push(build_criterion(rec)?);
    }
    if criteria.is_empty() {
        return Err(Error::invalid("no criteria"));
    }
    let mut rules = Vec::new();
    for rec in &rule_recs {
        rules.push(build_rule(rec)?);
    }
    Ok(Data {
        verified,
        criteria,
        rules,
    })
}
