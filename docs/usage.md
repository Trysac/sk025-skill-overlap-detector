# Usage Guide

`skill-overlap-detector` (`sod`) scans directories containing `SKILL.md` files and reports pairs of skills that overlap in description, share explicit activation triggers, issue opposing instructions, shadow each other by name, or define the same script/command.

## Commands

### `sod scan`

Recursively discovers `SKILL.md` files under one or more paths and compares every unique skill pair.

```bash
sod scan <paths...> [--threshold 0.6] [--format json|md]
```

### `sod pair`

Compares exactly two skill directories or `SKILL.md` files.

```bash
sod pair <skillA> <skillB> [--threshold 0.6] [--format json|md]
```

## Flags

| Flag | Default | Description |
|---|---|---|
| `--threshold <float>` | `0.6` | Lexical n-gram Jaccard similarity threshold in `(0.0, 1.0]` for `SK025-R01`. |
| `--format <json\|md>` | `md` | Output format: human-readable Markdown (`md`) or machine-readable JSON (`json`). |
| `--help`, `-h` | — | Print command synopsis and exit `0`. |

## Exit codes

- `0`: Scan completed with zero findings (includes cases where only 1 skill is present or broken frontmatter files are skipped with a warning).
- `1`: Scan completed and at least one finding (`SK025-R01` through `SK025-R05`) was reported.
- `2`: Usage error (missing arguments, invalid `--threshold`, unknown `--format`, missing path, or file exceeding the 1 MiB size cap).

## Determinism and safety

- `sod` performs no network calls, reads no environment variables for configuration, and never executes scripts found inside analysed skills.
- Output ordering is sorted by `(rule, skill_a, skill_b, line_a, line_b)` so repeated runs on the same input produce byte-identical output.
