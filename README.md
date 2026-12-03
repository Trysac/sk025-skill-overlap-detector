# skill-overlap-detector

Detects conflicts in installed agent skills, including duplicate triggers, near-identical descriptions, and opposing instructions. This tool helps users with large skill collections clean their environment when agents behave unpredictably.

## Install

```bash
cargo install --path .
```

## Usage

Scan a directory or compare two specific skills:

```bash
sod scan ./skills --threshold 0.6 --format md
```

Example library usage:

```rust
use skill_overlap_detector::{DEFAULT_THRESHOLD, compare_pair, parse_skill_str};
let a = "---\nname: a\ndescription: \"Format files\"\n---\nAlways use tabs\n";
let b = "---\nname: b\ndescription: \"Clean code\"\n---\nNever use tabs\n";
let doc_a = parse_skill_str("a/SKILL.md", a, &[]).unwrap().unwrap();
let doc_b = parse_skill_str("b/SKILL.md", b, &[]).unwrap().unwrap();
let findings = compare_pair(&doc_a, &doc_b, DEFAULT_THRESHOLD);
assert_eq!(findings[0].rule.as_str(), "SK025-R03");
```

## Exit codes

- `0`: No findings detected.
- `1`: One or more findings detected.
- `2`: Usage error, invalid configuration, or unreadable input.

## Why not <best-known alternative>

While tools like `skill-linter` validate individual skills, this utility specifically targets pair-wise conflicts and overlaps, which are not visible when analyzing files in isolation.

See [docs/SECURITY.md](docs/SECURITY.md) for security information.