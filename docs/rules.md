# Rules

Not legal advice. Criteria data last verified 2026-12-03. Every rule is a heuristic over file names
and declarations; a human must confirm that the evidence is real and in force. The patterns live in
`src/data/criteria.yaml` (data only, never executed). Comments are ignored in content checks.

## SK052-R01

- What: no mandatory pull request review is declared (criterion CC8.1).
- Why: change management evidence needs reviews that cannot be skipped.
- Fix: declare branch protection with `required_approving_review_count` above 0 or
  `require_code_owner_reviews = true`, in `.tf`, `.yml`, `.yaml` or `.json` files.
- Caveat: a CODEOWNERS file only assigns reviewers and is not evidence. Settings made in a web
  console are invisible to a file scan.

## SK052-R02

- What: no dependency scanning runs in CI (CC7.1).
- Why: vulnerability monitoring must be shown to run continuously.
- Fix: add a scanner step (audit command, osv-scanner, trivy, snyk, dependency review) to a CI file.
- Caveat: only CI files count. A dependabot file alone updates versions and is not evidence.

## SK052-R03

- What: no access policy is documented (CC6.1).
- Why: logical access controls need a written policy.
- Fix: add a file such as `docs/access-control-policy.md`.
- Caveat: only the file name is checked, not its quality.

## SK052-R04

- What: IaC declares no encryption (C1.1).
- Why: confidential data needs protection at rest.
- Fix: declare `encrypted = true` or a non-empty `kms_key_id` (or the YAML equivalent).
- Caveat: `encrypted = false`, empty values and comments do not count. Fires also when the repo has
  no IaC at all.

## SK052-R05

- What: no incident response plan is documented (CC7.4).
- Why: incident handling must be defined before an incident.
- Fix: add a file such as `docs/incident-response-plan.md`.
- Caveat: only the file name is checked.

## SK052-R06

- What: no restore test is recorded (A1.3).
- Why: availability evidence needs proof that backups restore.
- Fix: run a restore test and keep a file such as `docs/restore-test-log.md`.
- Caveat: only the file name is checked.

## SK052-R07

- What: the criteria data is older than 180 days at the scan date.
- Why: the criteria change; stale data may be wrong.
- Fix: re-verify the criteria data and update its verification date.
- Caveat: the scan date is the system date unless `--today` is given. The finding is a warning and
  still exits 1.
