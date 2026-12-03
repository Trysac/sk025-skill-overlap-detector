# Architecture

## Overview

`skill-overlap-detector` (`trysac-skill-overlap-detector`) is organized as a zero-dependency Rust library (`src/lib.rs`) with a thin binary wrapper (`src/main.rs`), accompanied by a POSIX `sh`/`awk` Lite skill under `skill/skill-overlap-detector/` and an extended Pro pack under `pro/skill-overlap-detector/`.

## Components

1. **Parser (`parse_skill_str`)**: Enforces `MAX_SKILL_FILE_BYTES` (1 MiB), parses the opening and closing `---` YAML frontmatter delimiters, extracts `name` and `description` with their 1-based line numbers, and scans the Markdown body for explicit trigger clauses, polarized instructions, and script references.
2. **Comparison Engine (`compare_pair`, `description_similarity`)**: Evaluates rules `SK025-R01` through `SK025-R05` deterministically using `BTreeSet` and `BTreeMap` collections so output ordering is independent of hash seeds.
3. **Scanner (`scan_paths`)**: Traverses directories up to `MAX_SCAN_DEPTH` (16) and caps total skills at `MAX_SKILLS` (2,048), emitting warnings for malformed frontmatter or single-skill directories without failing the run.
4. **Renderers (`ScanReport::render_markdown`, `ScanReport::render_json`)**: Produce deterministic Markdown and JSON reports without external serialization crates.
