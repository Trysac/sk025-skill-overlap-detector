# skill-overlap-detector

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/Trysac/sk025-skill-overlap-detector/actions/workflows/ci.yml/badge.svg)](https://github.com/Trysac/sk025-skill-overlap-detector/actions/workflows/ci.yml)

Detect installed skills that overlap or contradict: duplicate triggers, near-identical descriptions and opposing instructions. Use when many skills are installed or the agent picks the wrong one

## Problem

Describe in two or three sentences the concrete problem this utility solves, who hits it, and what
they do today without it. Replace this paragraph when the first real feature lands.

## Install

```sh
cargo add trysac-skill-overlap-detector --git https://github.com/Trysac/sk025-skill-overlap-detector
```

Requires Rust 1.88 or newer. No dependencies outside the standard library.

## Usage

```rust
use skill_overlap_detector::{Error, normalize};

// normalize trims surrounding whitespace and lower-cases the text.
assert_eq!(normalize("  Hello World ").as_deref(), Ok("hello world"));

// Blank input is rejected explicitly instead of returning an empty string.
assert_eq!(skill_overlap_detector::normalize("   "), Err(Error::Blank));
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) and [decisions](docs/decisions/)
- [Testing](docs/TESTING.md) and [security](docs/SECURITY.md)
- [Project record](docs/PROJECT.md) and [stack](docs/STACK.md)
- [Changelog](CHANGELOG.md) and [contributing guide](CONTRIBUTING.md)

## License

[MIT](LICENSE) (c) 2026 Miguel Gomez
