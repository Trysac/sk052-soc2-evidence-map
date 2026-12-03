# Data-driven file-only evidence rules with positive-declaration matching

Status: accepted (generated, pending human review)

## Context

A SOC 2 evidence map must work from files alone, be deterministic and never leak file contents. An earlier attempt treated a CODEOWNERS or dependabot file as proof of review or scanning, matched the bare word encrypted (so `encrypted = false` counted), and defaulted the scan date to the newest data date, so the stale-data rule could not fire.

## Decision

Rules live in src/data/criteria.yaml (data only, never executed) and are matched by a std-only engine. Evidence is either a file name or a declaration: a normalised line (comments, quotes and whitespace removed) containing a positive pattern, a key with a numeric value above zero, or a key with a set value. CODEOWNERS and update bots are never evidence. R07 compares each criterion's verification date to a day count injected by the caller; the binary supplies the system clock and --today overrides it. Gaps without a file cite `.`. The CLI core is a pure function over arguments and a day count, so it is testable without a process.

## Consequences

False negatives from `= false` and comments are avoided, and R07 fires in normal runs once data is over 180 days old. Results depend on declared text, so settings made in a cloud console are invisible and unusual spellings need new data entries. The binary reads the clock, so output for the same input differs only when the date crosses the 180-day limit; tests use --today.
