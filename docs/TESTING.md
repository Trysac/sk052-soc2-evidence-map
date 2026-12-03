# Testing

## Running

```sh
cargo test
```

The suite runs unit tests, integration tests, property tests and the README doc test. No test reads the network, the wall clock or the environment; the binary tests pass `--today` where the date matters.

## Files

- `src/date.rs` (unit tests): epoch and neighbouring days, leap years, rejected date shapes.
- `tests/api.rs`: every rule SK052-R01 to SK052-R06 has a case where it fires without its evidence and stays quiet with it; complete repository has no gaps; empty repository reports all gaps; CODEOWNERS and dependabot.yml are not evidence; encryption declarations (`false` and comments are gaps); CI scanner detection only inside CI files; R07 fires only after 180 days; partial scope; scope file parsing and limits; missing directory and file roots; depth limit; skipped folders (node_modules, .git, target); output never contains file contents; deterministic output; renderer escaping; rules listings; malformed data; error codes; property tests for consecutive days and arbitrary text.
- `tests/cli.rs`: exit codes 0, 1 and 2 for both formats; empty repository; default date drives R07; usage errors; missing directory; scope file limits and bad scope files; report evidence index; rules and help output; byte-identical runs; the real `soc2map` binary through `CARGO_BIN_EXE_soc2map`.
- `tests/docs.rs`: README contains the Install, Usage and Exit codes headings, at most 70 lines and the legal notice.
- `tests/common/mod.rs`: shared helpers. `TempDir` creates directories under `CARGO_TARGET_TMPDIR` and removes them on drop; `build` writes the evidence samples of all rules except one.

## Fixtures

No fixture directory is kept. The tests write their sample repositories to temporary directories at run time. Sample files are inert data and are never executed.

## Not measured here

The repository does not record a coverage figure, and the formatter and linter results have not been verified by these files.
