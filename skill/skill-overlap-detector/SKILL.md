---
name: skill-overlap-detector
description: "Detect installed skills that overlap or contradict: duplicate triggers, near-identical descriptions and opposing instructions. Use when many skills are installed or the agent picks the wrong one."
metadata:
  version: "1.0.0"
---

# Skill Overlap Detector (Lite)

Use this skill when a workspace or user profile has accumulated multiple installed skills and you need to identify skills that compete for the same requests or issue conflicting rules.

## When to use

- "Do my installed skills overlap with each other?"
- "I have two code review skills, which one is redundant?"
- "Find contradictory instructions across my skills."
- "Clean up my installed skills folder."

## When NOT to use

- Fixing a single skill that never triggers: use skill-trigger-writer.
- Ranking skills by context cost: use skill-context-budget.
- Security review of a downloaded skill: use skill-supply-guard.
- Semantic overlap phrased in very different words: the lite script compares text, so read the pairs it misses by hand.
- Deciding which skill wins at runtime: the detector reports overlaps; resolving them means editing descriptions yourself.

## Agent workflow

1. Locate installed skill directories (project-level and user-level skill folders).
2. Run `sh skill/skill-overlap-detector/scripts/overlap.sh <skills-dir>` (or `sod scan <skills-dir>` if the Rust CLI is installed).
3. Review pairs reported with `SK025-R01` (description overlap) and `SK025-R04` (duplicate skill name).
4. Inspect the quoted lines in both `SKILL.md` files.
5. Recommend one action per pair: merge both skills, narrow one `description`, or uninstall the redundant skill.
6. Apply changes only after explicit user approval.
7. Re-run the scan to confirm all overlaps are resolved.

## How to run the Lite script

The Lite script requires only POSIX `sh` and `awk` (no Rust build needed):

```sh
sh skill/skill-overlap-detector/scripts/overlap.sh ./path/to/skills
```

Exit codes:
- `0`: No overlapping pairs found.
- `1`: One or more overlapping pairs found (`file:line: RULE message`).
- `2`: Usage error (missing or invalid directory).
