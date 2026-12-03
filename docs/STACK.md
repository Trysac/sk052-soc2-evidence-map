# Stack

## Used

| Tool | Why |
|---|---|
| Rust, edition 2024, rust-version 1.88 | Language of the crate; let-chains and let-else are used in the source. |
| Standard library only | All runtime code uses `std` (fs, path, io, time); no runtime dependency is used by the source. |
| cargo test | Runs unit tests in `src/date.rs`, integration tests in `tests/` and doc tests from the README. |
| proptest | Property-based tests in `tests/api.rs`. |

## Discarded

| Tool | Why not |
|---|---|
| none recorded | The repository does not record any discarded tool or alternative. |
