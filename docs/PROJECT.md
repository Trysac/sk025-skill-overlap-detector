# Project Objective

Detect installed skills that overlap or contradict: duplicate triggers, near-identical descriptions, and opposing instructions. Use when many skills are installed or the agent picks the wrong one.

## Scope

- **In scope**: The public CLI and library API, including logic for rules R01 through R05, as documented and tested.
- **Out of scope**: Deciding which skill is superior, automatic uninstallation of conflicting skills, and semantic analysis using AI models.

## Effort metrics

| Metric | Value |
|---|---|
| Tokens (input / output) | 2865435 / 75843 |
| Hours (human) | pending measurement |
| Cost (USD) | 1.9467 |

## Factory run sk025 (measured from API usage)

| Date (UTC) | Phase | Model | Batch | Input | Output | Cache write | Cache read | Cost (USD) |
|---|---|---|---|---|---|---|---|---|
| 2026-12-03 | generation | google/gemini-4-argon | yes | 6991 | 32513 | 0 | 0 | 0.6782 |
| 2026-12-03 | generation | google/gemini-4-argon | yes | 6991 | 25805 | 0 | 0 | 0.5441 |
| 2026-12-03 | fix-1 | google/gemini-3.8-flash | no | 172699 | 9219 | 0 | 621144 | 0.2107 |
| 2026-12-03 | fix-2 | google/gemini-3.8-flash | no | 38603 | 3186 | 0 | 97113 | 0.0482 |
| 2026-12-03 | fix-3 | google/gemini-3.8-flash | no | 158296 | 2122 | 0 | 523243 | 0.1659 |
| 2026-12-03 | fix-4 | google/gemini-3.8-flash | no | 126425 | 915 | 0 | 344659 | 0.1241 |
| 2026-12-03 | audit | google/gemini-3.8-flash | no | 161161 | 816 | 0 | 584808 | 0.1678 |
| 2026-12-03 | docs | google/gemini-3.1-flash-lite | no | 23302 | 1267 | 0 | 0 | 0.0077 |

Total: $1.9467. Prices: vertex line, as measured by its adapter. Providers serve the current version of each model id, so the date tells which version answered; versions, launch stages and price sources per line are in the factory's model register (docs/MODELS.md).
