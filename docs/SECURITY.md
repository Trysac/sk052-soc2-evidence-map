# Security notes

## Threat model

`trysac-soc2-evidence-map` reads local files and writes text. The risks below are those the code addresses and those it does not.

### Defended

- No network: the crate opens no sockets and spawns no process.
- No execution of analysed code: repository files are read as bytes and matched line by line; `criteria.yaml` is parsed as data.
- No content disclosure: output contains criterion ids, rule ids, file paths and messages; file lines are never written to output (tested with a secret-looking file).
- Resource limits: directory depth 20, 50,000 files, 1 MiB read per file, 20 evidence files per rule, 256 KiB criteria data, 64 KiB scope file with at most 100 ids.
- Symlinks: entries are classified without following links, so symlinked files and directories are skipped.
- Skipped folders: `.git`, `node_modules` and `target` are not walked.
- Robust parsing: arbitrary text given to the date, scope and data parsers returns an error rather than panicking (property tests).
- Deterministic output: sorted directory walk and stable gap order; the binary reads the clock only when `--today` is absent.

### Not defended

- Heuristic matching: rules match text patterns. A declaration can satisfy a rule without the control being enforced, and a real control can be missed (false negatives).
- Name-only evidence: R03, R05 and R06 are satisfied by a file name alone, and the file may be empty.
- Comment handling is limited: only `#` starts a comment, so `//` comments are not removed.
- Partial reads: content beyond the first 1 MiB of a file is not inspected; unreadable files count as no evidence.
- Sensitive names: file paths are printed, so a secret encoded in a file name appears in the output.
- Hostile repositories: a repository can make the walk reach its limits (up to 50,000 files) before the scan ends with an error.
- Trust in the local filesystem: the scope file and data are read from the given path without integrity checks.
- Not a compliance control: the output is not an audit, attestation or certification.

## Publishing

The code reads and stores no publishing credential.
