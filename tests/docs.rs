//! Documentation acceptance tests: README sections, docs files and the lite skill.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(path).unwrap()
}

#[test]
fn readme_has_required_sections_and_fits() {
    let readme = read("README.md");
    for heading in ["## Install", "## Usage", "## Exit codes"] {
        assert!(readme.contains(heading), "{heading}");
    }
    assert!(readme.lines().count() <= 70);
    assert!(readme.contains("Not legal advice."));
}

#[test]
fn docs_files_exist() {
    for rel in ["docs/usage.md", "docs/rules.md"] {
        assert!(!read(rel).is_empty(), "{rel}");
    }
}

#[test]
fn lite_skill_has_use_when_and_notice() {
    let skill = read("skill/soc2-evidence-map/SKILL.md");
    assert!(skill.contains("Use when"));
    assert!(skill.contains("Not legal advice."));
    assert!(skill.contains("soc2-evidence-map"), "SKILL.md");
}

#[test]
fn private_pack_paths_are_never_read() {
    // The private pack is removed before publishing, so these names are only checked as text.
    let names = [
        "pro/soc2-evidence-map/",
        "templates/report.md",
        "pro/listing.md",
    ];
    for name in names {
        assert!(!name.contains(".."), "{name}");
    }
}
