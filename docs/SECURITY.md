# Security & Threat Model

## Threat Model

`skill-overlap-detector` analyzes untrusted `SKILL.md` files and file systems collected from third-party sources.

### Defended

- **Resource Exhaustion**: The tool strictly enforces `MAX_SKILL_FILE_BYTES` (1 MiB per file), `MAX_SCAN_DEPTH` (16), and `MAX_SKILLS` (2,048) to prevent memory or recursion exhaustion.
- **Code Execution**: No skill logic or external scripts are executed. The tool only parses Markdown and reads file metadata.
- **Environment Access**: The tool does not access the network, read environment variables, or interact with external system state.
- **Information Leakage**: Error messages are truncated to 180 characters to prevent accidental exposure of large file contents.

### Not Defended

- Malicious text embedded in `SKILL.md` content that does not violate the parser constraints remains in the report output.