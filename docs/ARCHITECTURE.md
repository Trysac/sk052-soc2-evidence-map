# Architecture

## Purpose

`trysac-soc2-evidence-map` is a dependency-free Rust crate (`soc2_evidence_map`) with a command-line binary (`soc2map`). It maps SOC 2 trust criteria to evidence files found in a repository, its IaC and its CI configuration, and lists gaps with suggested owners. It is file-only: no network and no cloud access.

## Shape

```text
soc2map (src/bin/soc2map.rs): reads args, the system clock and writes stdout/stderr
    |
    v
cli::run (src/cli.rs): parses flags, reads the scope file, no clock access
    |
    +-- data::parse (src/data.rs) on data::EMBEDDED (src/data/criteria.yaml)
    +-- scan::scan (src/scan.rs): walks the directory, matches rules, builds Report
    +-- render::json / render::md (src/render.rs)
    +-- date (src/date.rs): day counts, no clock access
```

- Modules: `lib.rs` (crate root, `Error`), `cli.rs`, `data.rs`, `date.rs`, `render.rs`, `scan.rs`.
- The rules are data: `src/data/criteria.yaml` is parsed as data and never executed.
- Errors: invalid input returns `Err(Error)`; the library has no panicking path on input, as checked by property tests.
- Side effects: `scan::scan` reads the directory tree and file contents; `cli` reads the scope file; only the binary reads the clock and writes to the standard streams.
- Output order is stable: rows follow the data file order, gaps are sorted by rule and criterion, and directory entries are sorted by name.

## Decisions

No architecture decision records are kept in this repository.
