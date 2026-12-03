# Testing Strategy

- **Integration Tests (`tests/api.rs`)**: Verifies the full pipeline from file discovery to reporting. Every rule (`SK025-R01` to `SK025-R05`) has dedicated positive and negative fixtures to ensure accuracy.
- **Unit Tests**: Coverage for individual components including frontmatter parsing, antonym detection, and command extraction.
- **Determinism Tests**: Ensures byte-identical output for JSON and Markdown reports across multiple runs with identical inputs.
- **Property Tests**: Uses `proptest` to verify that `description_similarity` is bounded (0.0 to 1.0), symmetric, and order-independent.
- **Lite Skill Verification**: Confirms that the provided `scripts/overlap.sh` (POSIX sh) functions against fixtures without requiring a Rust build.