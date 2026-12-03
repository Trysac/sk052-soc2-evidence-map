# Usage

Not legal advice. Criteria data last verified 2026-12-03.

## Commands

- `soc2map scan <dir> [--scope scope.yaml] [--format json|md] [--today YYYY-MM-DD]` maps criteria to
  evidence and lists gaps. The default format is JSON.
- `soc2map report <dir> [--scope scope.yaml] [--today YYYY-MM-DD]` writes Markdown with an extra
  `## Evidence index` section. It does not accept `--format`.
- `soc2map rules [--format json|md]` lists the rules (JSON by default).
- `soc2map --help` prints the usage.

## Flags

- `--format json|md`: output format. The Markdown matrix omits out-of-scope criteria.
- `--scope <file>`: limits the scan to the criteria listed in the file, as `- CC6.1` items or a
  `criteria: [CC6.1, A1.3]` line. Unknown ids are a usage error. The file is capped at 64 KiB.
- `--today YYYY-MM-DD`: the date used for rule R07. Without it the system date is used.

## Output

JSON holds `tool`, `criteria_verified`, `notice`, `criteria[]` (status `covered`, `gap` or
`out_of_scope`), `evidence[]` (criterion, rule, file) and `gaps[]` (rule, criterion, severity, file,
message, owner). Gaps without a file cite `.`; R07 cites `data/criteria.yaml`. Only file names are
written, never file contents. The order is stable across runs.

## Limits

Depth 20, 50,000 files and 1 MiB read per file. `.git`, `node_modules` and `target` are skipped and
symbolic links are not followed. Exceeding a limit is a usage error (exit 2).

## Exit codes

- 0: no findings.
- 1: findings (any gap, including stale criteria data).
- 2: usage error (bad flag, missing directory, bad scope file or date, limit exceeded).
