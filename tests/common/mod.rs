//! Shared helpers for the integration tests: temporary directories and sample repositories.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// Evidence files, one per rule: (rule, path, content). Inert samples, never executed.
pub const PARTS: [(&str, &str, &str); 6] = [
    (
        "SK052-R01",
        "infra/branch.tf",
        "# inert sample, never executed\nrequired_approving_review_count = 1\n",
    ),
    (
        "SK052-R02",
        ".github/workflows/ci.yml",
        "# inert sample, never executed\njobs:\n  audit:\n    steps:\n      - run: cargo audit\n",
    ),
    (
        "SK052-R03",
        "docs/access-control-policy.md",
        "# Access control policy (inert sample)\n",
    ),
    (
        "SK052-R04",
        "infra/storage.tf",
        "# inert sample, never executed\nstorage_encrypted = true\n",
    ),
    (
        "SK052-R05",
        "docs/incident-response-plan.md",
        "# Incident response plan (inert sample)\n",
    ),
    (
        "SK052-R06",
        "docs/restore-test-log.md",
        "# Restore test log (inert sample)\n",
    ),
];

/// A temporary directory removed on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn create() -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let name = format!("soc2-{}-{n}", std::process::id());
        let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn write(&self, rel: &str, content: &str) {
        let target = self.0.join(rel);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, content).unwrap();
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Writes every evidence file except the one of rule `skip`.
pub fn build(dir: &TempDir, skip: Option<&str>) {
    for (rule, path, content) in PARTS {
        if Some(rule) != skip {
            dir.write(path, content);
        }
    }
}
