# soc2-evidence-map

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/Trysac/sk052-soc2-evidence-map/actions/workflows/ci.yml/badge.svg)](https://github.com/Trysac/sk052-soc2-evidence-map/actions/workflows/ci.yml)

Map SOC 2 trust criteria to evidence found in a repo, IaC and CI config, and list gaps with suggested owners. File-only, no cloud access

## Problem

Describe in two or three sentences the concrete problem this utility solves, who hits it, and what
they do today without it. Replace this paragraph when the first real feature lands.

## Install

```sh
cargo add trysac-soc2-evidence-map --git https://github.com/Trysac/sk052-soc2-evidence-map
```

Requires Rust 1.88 or newer. No dependencies outside the standard library.

## Usage

```rust
use soc2_evidence_map::{Error, normalize};

// normalize trims surrounding whitespace and lower-cases the text.
assert_eq!(normalize("  Hello World ").as_deref(), Ok("hello world"));

// Blank input is rejected explicitly instead of returning an empty string.
assert_eq!(soc2_evidence_map::normalize("   "), Err(Error::Blank));
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) and [decisions](docs/decisions/)
- [Testing](docs/TESTING.md) and [security](docs/SECURITY.md)
- [Project record](docs/PROJECT.md) and [stack](docs/STACK.md)
- [Changelog](CHANGELOG.md) and [contributing guide](CONTRIBUTING.md)

## License

[MIT](LICENSE) (c) 2026 Miguel Gomez
