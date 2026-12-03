# Deterministic Lexical N-Gram and Pattern Analysis Without External Dependencies

Status: accepted (generated, pending human review)

## Context

Agent skill installations frequently accumulate overlapping descriptions, duplicate activation triggers, shadowed names, shared scripts, and opposing imperative instructions. The tool must run deterministically offline without network access, environment reads, or external crates.

## Decision

Implement the parser, n-gram Jaccard similarity engine, trigger extractor, imperative polarity matcher, and JSON/Markdown renderers using only the Rust standard library with BTreeMap and BTreeSet collections, paired with a POSIX sh/awk implementation for the Lite and Pro skill packs.

## Consequences

Builds are fast, reproducible, and free of third-party supply-chain risk; output is byte-identical across runs; semantic paraphrases without lexical overlap are outside scope and documented as heuristic caveats.
