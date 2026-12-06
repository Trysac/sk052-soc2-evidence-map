---
name: soc2-evidence-map
description: "Map SOC 2 trust criteria to evidence found in a repo, IaC and CI config, and list gaps with suggested owners. File-only, no cloud access. Not legal or audit advice; criteria data carries a verification date. Use when preparing for a SOC 2 audit or checking which evidence a repo already holds."
metadata:
  version: "1.0.0"
---

# soc2-evidence-map (Lite)

Not legal advice. Criteria data last verified 2026-12-03 (re-check before each delivery). This skill
never certifies conformity; it says what the check covers and what needs a human review.

## When to use

- "Prepare me for SOC 2." / "Which evidence do I hold in the repo for CC6?" / "Which gaps before the audit?"
- A repo with CI workflow folders, `terraform/` or `SECURITY.md`.

## When NOT to use

- An audit opinion or readiness sign-off: the map lists evidence and gaps; an auditor decides.
- Evidence that lives only in cloud consoles or HR systems: the scan is file-only and never queries cloud accounts.
- AI governance frameworks: use iso42001-evidence-pack or nist-ai-rmf-control-map.
- Secrets found in IaC during the scan: review them with iac-secrets-review.
- Privacy impact assessments: use dpia-privacy-by-design.

## Agent flow

1. Confirm the scope: criteria and system.
2. Run `sh scripts/scan.sh <repo-dir>`; each line is `file:line: RULE message` and a gap cites `.`.
3. Read `references/criteria.md` to match each finding to its criterion and owner.
4. For each gap, propose the minimal artefact and its owner.
5. Draft the missing policy documents with the user.
6. Remind the user that this does not replace an auditor and quote the verification date.

## Scripts

`scripts/scan.sh <dir>` uses only POSIX grep, find and awk-free shell, reads file names and
declarations, never prints file contents, and needs no network or build. Exit 0 no findings, 1
findings, 2 usage error. It covers rules R01-R06; stale criteria data (R07) needs the full CLI.

## Limits

Heuristics only. Comments are not excluded by the script. File-only: settings made in a cloud
console are not visible. Use it on your own code only.
