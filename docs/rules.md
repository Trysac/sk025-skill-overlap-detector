# Rules Reference

Every finding emitted by `skill-overlap-detector` identifies the two competing skills, the exact line numbers and quoted lines in each `SKILL.md`, a similarity or confidence score, and a suggested remediation.

## SK025-R01 — Overlapping skill descriptions

- **What it detects:** Pairs of skills whose YAML frontmatter `description` fields share a lexical word unigram + bigram Jaccard similarity greater than or equal to `--threshold` (default `0.6`).
- **Why it matters:** Coding agents route user prompts primarily by matching against frontmatter `description`. Near-identical descriptions cause non-deterministic skill selection.
- **How to fix:** Merge the two skills into one, narrow each skill's `description` to its specific domain or file type, or uninstall the redundant skill.
- **Heuristic caveat:** Similarity is strictly lexical over normalized content words and 2-grams; two descriptions using completely different synonyms for the same task will not trigger `SK025-R01`.

## SK025-R02 — Duplicate explicit triggers

- **What it detects:** Two skills that contain the same normalized trigger clause after `Use when ...`, `Trigger when ...`, or `Activate when ...` in their description or body.
- **Why it matters:** Explicit trigger phrases tell the agent when to invoke a skill. Identical triggers make both skills fire simultaneously.
- **How to fix:** Scope each `Use when ...` clause to distinct user intents, project stages, or languages.
- **Heuristic caveat:** Clauses are normalized by lowercase alphanumeric tokens up to the next clause delimiter (`.`, `;`, or newline).

## SK025-R03 — Opposing instructions

- **What it detects:** Pairs of skills issuing opposite imperatives on the same normalized target object (for example `Always use tabs` vs `Never use tabs`, `Do not ...` vs `Must ...`, or antonym verb pairs `Enable X` vs `Disable X`, `Allow X` vs `Disallow X`, `Include X` vs `Exclude X`, `Prefer X` vs `Avoid X`).
- **Why it matters:** When two active skills give contradictory orders, the agent either oscillates between edits or follows whichever skill was loaded last.
- **How to fix:** Standardize the rule across skills or add explicit file/context conditions so the instructions no longer apply to the same target.
- **Heuristic caveat:** Pattern-based contradiction detection surfaces candidates for human review; if two skills apply to different languages, the opposition may be intentional once scoped.

## SK025-R04 — Duplicate skill name (shadowing)

- **What it detects:** Two `SKILL.md` files at different paths declaring the exact same `name:` in YAML frontmatter.
- **Why it matters:** Agent skill loaders index skills by `name`. Duplicate names across global and project folders silently shadow one another.
- **How to fix:** Uninstall the duplicate copy or rename one skill so both can coexist clearly.
- **Heuristic caveat:** If a project intentionally overrides a global skill of the same name, confirm that shadowing is desired and remove stale copies.

## SK025-R05 — Shared command or script definition

- **What it detects:** Two skills that bundle or reference the same script basename (e.g., `scripts/overlap.sh`, `deploy.sh`, or `command:` entry).
- **Why it matters:** Duplicate helper scripts drift out of sync and create ambiguity about which skill owns the automation.
- **How to fix:** Extract the shared script into a single skill or rename the scripts to reflect their specific purpose.
- **Heuristic caveat:** Matches by normalized script basename (`*.sh`, `*.awk`, `*.py`, or `scripts/*`).
