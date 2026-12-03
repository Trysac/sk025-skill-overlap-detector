// The README is the crate documentation, so its usage example runs as a doc test.
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};

/// Maximum allowed size of a single `SKILL.md` file in bytes (1 MiB).
pub const MAX_SKILL_FILE_BYTES: usize = 1_048_576;

/// Maximum directory traversal depth when discovering skills.
pub const MAX_SCAN_DEPTH: usize = 16;

/// Maximum number of skills loaded in a single scan.
pub const MAX_SKILLS: usize = 2_048;

/// Default similarity threshold for `SK025-R01`.
pub const DEFAULT_THRESHOLD: f64 = 0.6;

/// Rule identifiers supported by `skill-overlap-detector`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RuleId {
    /// `SK025-R01`: Descriptions with n-gram similarity above the threshold.
    R01,
    /// `SK025-R02`: Identical explicit triggers (`Use when...`) across two skills.
    R02,
    /// `SK025-R03`: Opposing instructions (`always X` vs `never X` or antonym verbs on the same target).
    R03,
    /// `SK025-R04`: Identical skill `name` in different paths (shadowing).
    R04,
    /// `SK025-R05`: Both skills define the same command or script.
    R05,
}

impl RuleId {
    /// Returns the canonical string identifier for the rule.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::R01 => "SK025-R01",
            Self::R02 => "SK025-R02",
            Self::R03 => "SK025-R03",
            Self::R04 => "SK025-R04",
            Self::R05 => "SK025-R05",
        }
    }
}

impl fmt::Display for RuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Output format for reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Human-readable Markdown report.
    Markdown,
    /// Machine-readable JSON report.
    Json,
}

/// Error type returned by `skill-overlap-detector` operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Invalid CLI arguments or configuration.
    Usage(String),
    /// Input file exceeds [`MAX_SKILL_FILE_BYTES`].
    InputTooLarge {
        /// Path of the oversized file.
        path: String,
        /// Size in bytes.
        size: usize,
    },
    /// Too many skills discovered.
    TooManySkills(usize),
    /// I/O or filesystem failure.
    Io(String),
}

impl Error {
    /// Returns a stable machine-readable error code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Usage(_) => "ERR_USAGE",
            Self::InputTooLarge { .. } => "ERR_INPUT_TOO_LARGE",
            Self::TooManySkills(_) => "ERR_TOO_MANY_SKILLS",
            Self::Io(_) => "ERR_IO",
        }
    }

    fn truncate_msg(s: &str) -> String {
        if s.chars().count() <= 180 {
            s.to_string()
        } else {
            let prefix: String = s.chars().take(180).collect();
            format!("{prefix}...")
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(msg) => write!(f, "usage error: {}", Self::truncate_msg(msg)),
            Self::InputTooLarge { path, size } => write!(
                f,
                "file {} exceeds maximum size ({} > {MAX_SKILL_FILE_BYTES})",
                Self::truncate_msg(path),
                size
            ),
            Self::TooManySkills(count) => write!(
                f,
                "discovered {count} skills, exceeding limit of {MAX_SKILLS}"
            ),
            Self::Io(msg) => write!(f, "i/o error: {}", Self::truncate_msg(msg)),
        }
    }
}

impl std::error::Error for Error {}

/// An instruction extracted from a skill body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    /// 1-based line number in `SKILL.md`.
    pub line: usize,
    /// Polarity: `true` for affirmative/always, `false` for negative/never.
    pub polarity: bool,
    /// Normalized target action or object (e.g. `use tabs`).
    pub target: String,
    /// Original trimmed line text.
    pub raw: String,
}

/// A script or command defined by a skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinedCommand {
    /// 1-based line number in `SKILL.md` (0 if discovered from `scripts/` directory).
    pub line: usize,
    /// Canonical command or script basename (e.g. `scripts/overlap.sh` or `deploy.sh`).
    pub command: String,
    /// Original line or file path.
    pub raw: String,
}

/// Parsed representation of a single skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDoc {
    /// Path to `SKILL.md` (normalized with forward slashes for deterministic output).
    pub path: String,
    /// Skill `name` from YAML frontmatter.
    pub name: String,
    /// 1-based line of `name:` in `SKILL.md`.
    pub name_line: usize,
    /// Skill `description` from YAML frontmatter.
    pub description: String,
    /// 1-based line of `description:` in `SKILL.md`.
    pub description_line: usize,
    /// Explicit trigger clauses (`Use when ...`), with their 1-based line numbers.
    pub triggers: Vec<(usize, String, String)>,
    /// Polarized instructions (`Always ...` / `Never ...`).
    pub instructions: Vec<Instruction>,
    /// Commands or scripts defined by the skill.
    pub commands: Vec<DefinedCommand>,
}

/// A single overlap or contradiction finding between two skills.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// Triggered rule.
    pub rule: RuleId,
    /// Path to first `SKILL.md`.
    pub skill_a: String,
    /// Line number in first `SKILL.md`.
    pub line_a: usize,
    /// Quoted evidence from first skill.
    pub evidence_a: String,
    /// Path to second `SKILL.md`.
    pub skill_b: String,
    /// Line number in second `SKILL.md`.
    pub line_b: usize,
    /// Quoted evidence from second skill.
    pub evidence_b: String,
    /// Numeric score (`0.0..=1.0`).
    pub score: f64,
    /// Human-readable explanation.
    pub message: String,
    /// Suggested remediation action.
    pub suggestion: String,
}

/// Result of scanning skills.
#[derive(Debug, Clone, PartialEq)]
pub struct ScanReport {
    /// Number of valid skills analyzed.
    pub skills_count: usize,
    /// Non-fatal warnings (e.g. broken frontmatter or only a single skill found).
    pub warnings: Vec<String>,
    /// Sorted findings.
    pub findings: Vec<Finding>,
}

impl ScanReport {
    /// Renders the report in the requested [`OutputFormat`].
    #[must_use]
    pub fn render(&self, format: OutputFormat) -> String {
        match format {
            OutputFormat::Markdown => self.render_markdown(),
            OutputFormat::Json => self.render_json(),
        }
    }

    /// Renders the report as deterministic Markdown.
    #[must_use]
    pub fn render_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("# Skill Overlap Report\n\n");
        let _ = writeln!(out, "- Skills scanned: {}", self.skills_count);
        let _ = writeln!(out, "- Findings: {}", self.findings.len());
        if !self.warnings.is_empty() {
            out.push_str("\n## Warnings\n\n");
            for w in &self.warnings {
                let _ = writeln!(out, "- {w}");
            }
        }
        if !self.findings.is_empty() {
            out.push_str("\n## Findings\n\n");
            for f in &self.findings {
                let _ = write!(
                    out,
                    "### {} (score: {:.2})\n- Skill A: `{}:{}` — `{}`\n- Skill B: `{}:{}` — `{}`\n- Details: {}\n- Action: {}\n\n",
                    f.rule,
                    f.score,
                    f.skill_a,
                    f.line_a,
                    f.evidence_a,
                    f.skill_b,
                    f.line_b,
                    f.evidence_b,
                    f.message,
                    f.suggestion
                );
            }
        }
        out
    }

    /// Renders the report as deterministic JSON.
    #[must_use]
    pub fn render_json(&self) -> String {
        let mut out = String::new();
        out.push_str("{\n");
        let _ = writeln!(out, "  \"skills_count\": {},", self.skills_count);
        out.push_str("  \"warnings\": [");
        if !self.warnings.is_empty() {
            out.push('\n');
            for (i, w) in self.warnings.iter().enumerate() {
                let comma = if i + 1 == self.warnings.len() {
                    ""
                } else {
                    ","
                };
                let _ = writeln!(out, "    \"{}\"{comma}", json_escape(w));
            }
            out.push_str("  ");
        }
        out.push_str("],\n");
        out.push_str("  \"findings\": [");
        if !self.findings.is_empty() {
            out.push('\n');
            for (i, f) in self.findings.iter().enumerate() {
                let comma = if i + 1 == self.findings.len() {
                    ""
                } else {
                    ","
                };
                out.push_str("    {\n");
                let _ = writeln!(out, "      \"rule\": \"{}\",", f.rule);
                let _ = writeln!(out, "      \"skill_a\": \"{}\",", json_escape(&f.skill_a));
                let _ = writeln!(out, "      \"line_a\": {},", f.line_a);
                let _ = writeln!(
                    out,
                    "      \"evidence_a\": \"{}\",",
                    json_escape(&f.evidence_a)
                );
                let _ = writeln!(out, "      \"skill_b\": \"{}\",", json_escape(&f.skill_b));
                let _ = writeln!(out, "      \"line_b\": {},", f.line_b);
                let _ = writeln!(
                    out,
                    "      \"evidence_b\": \"{}\",",
                    json_escape(&f.evidence_b)
                );
                let _ = writeln!(out, "      \"score\": {:.4},", f.score);
                let _ = writeln!(out, "      \"message\": \"{}\",", json_escape(&f.message));
                let _ = writeln!(
                    out,
                    "      \"suggestion\": \"{}\"",
                    json_escape(&f.suggestion)
                );
                let _ = writeln!(out, "    }}{comma}");
            }
            out.push_str("  ");
        }
        out.push_str("]\n}\n");
        out
    }
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

struct Frontmatter {
    name: String,
    name_line: usize,
    description: String,
    description_line: usize,
}

fn parse_frontmatter(logical_path: &str, lines: &[&str]) -> Result<(Frontmatter, usize), String> {
    if lines.first().map(|s| s.trim()) != Some("---") {
        return Err(format!(
            "{logical_path}: skipped (missing opening YAML frontmatter delimiter '---')"
        ));
    }

    let mut fm_end = None;
    for (idx, line) in lines.iter().enumerate().skip(1) {
        if line.trim() == "---" {
            fm_end = Some(idx);
            break;
        }
    }
    let Some(end_idx) = fm_end else {
        return Err(format!(
            "{logical_path}: skipped (unclosed YAML frontmatter)"
        ));
    };

    let mut name: Option<(usize, String)> = None;
    let mut description: Option<(usize, String)> = None;

    for (idx, raw_line) in lines[1..end_idx].iter().enumerate() {
        let line_no = idx + 2;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, val)) = trimmed.split_once(':') else {
            return Err(format!(
                "{logical_path}:{line_no}: skipped (malformed frontmatter line)"
            ));
        };
        let key = key.trim();
        let val = unquote(val.trim());
        match key {
            "name" if !val.is_empty() => name = Some((line_no, val)),
            "description" if !val.is_empty() => description = Some((line_no, val)),
            _ => {}
        }
    }

    let Some((name_line, name_val)) = name else {
        return Err(format!(
            "{logical_path}: skipped (missing required frontmatter field 'name')"
        ));
    };
    let Some((description_line, desc_val)) = description else {
        return Err(format!(
            "{logical_path}: skipped (missing required frontmatter field 'description')"
        ));
    };

    Ok((
        Frontmatter {
            name: name_val,
            name_line,
            description: desc_val,
            description_line,
        },
        end_idx,
    ))
}

/// Parses a single `SKILL.md` document from memory.
///
/// Returns `Ok(Ok(SkillDoc))` if valid, `Ok(Err(warning))` if frontmatter is missing/broken,
/// or `Err(Error)` if the input exceeds [`MAX_SKILL_FILE_BYTES`].
///
/// # Errors
///
/// Returns [`Error::InputTooLarge`] when `content.len() > MAX_SKILL_FILE_BYTES`.
pub fn parse_skill_str(
    logical_path: &str,
    content: &str,
    extra_scripts: &[String],
) -> Result<Result<SkillDoc, String>, Error> {
    if content.len() > MAX_SKILL_FILE_BYTES {
        return Err(Error::InputTooLarge {
            path: logical_path.to_string(),
            size: content.len(),
        });
    }

    let lines: Vec<&str> = content.lines().collect();
    let (fm, end_idx) = match parse_frontmatter(logical_path, &lines) {
        Ok(res) => res,
        Err(w) => return Ok(Err(w)),
    };

    let mut triggers = Vec::new();
    for clause in extract_trigger_clauses(&fm.description) {
        triggers.push((fm.description_line, clause, fm.description.clone()));
    }

    let mut instructions = Vec::new();
    let mut commands = Vec::new();
    let mut seen_cmds = BTreeSet::new();

    for s in extra_scripts {
        let norm = normalize_command_name(s);
        if !norm.is_empty() && seen_cmds.insert(norm.clone()) {
            commands.push(DefinedCommand {
                line: 1,
                command: norm,
                raw: s.clone(),
            });
        }
    }

    for (idx, raw_line) in lines.iter().enumerate().skip(end_idx + 1) {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        for clause in extract_trigger_clauses(trimmed) {
            triggers.push((line_no, clause, trimmed.to_string()));
        }
        if let Some(inst) = extract_instruction(line_no, trimmed) {
            instructions.push(inst);
        }
        for cmd in extract_commands_from_line(trimmed) {
            if seen_cmds.insert(cmd.clone()) {
                commands.push(DefinedCommand {
                    line: line_no,
                    command: cmd,
                    raw: trimmed.to_string(),
                });
            }
        }
    }

    Ok(Ok(SkillDoc {
        path: logical_path.to_string(),
        name: fm.name,
        name_line: fm.name_line,
        description: fm.description,
        description_line: fm.description_line,
        triggers,
        instructions,
        commands,
    }))
}

fn unquote(s: &str) -> String {
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        s[1..s.len() - 1].trim().to_string()
    } else {
        s.to_string()
    }
}

fn normalize_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            current.push(ch.to_ascii_lowercase());
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

fn extract_trigger_clauses(text: &str) -> Vec<String> {
    let lower = text.to_ascii_lowercase();
    let mut clauses = Vec::new();
    for marker in ["use when ", "trigger when ", "activate when "] {
        let mut search_from = 0;
        while let Some(pos) = lower[search_from..].find(marker) {
            let start = search_from + pos + marker.len();
            let rest = &lower[start..];
            let end = rest.find(['.', ';', '\n']).unwrap_or(rest.len());
            let words = normalize_words(&rest[..end]);
            if words.len() >= 2 {
                clauses.push(words.join(" "));
            }
            search_from = start + end;
        }
    }
    clauses
}

fn extract_instruction(line_no: usize, trimmed: &str) -> Option<Instruction> {
    let words = normalize_words(trimmed);
    if words.len() < 2 {
        return None;
    }
    let first = words[0].as_str();
    let second = words.get(1).map_or("", String::as_str);

    let (polarity, rest_idx) = if first == "always" || first == "must" {
        (true, 1)
    } else if first == "never" || first == "forbid" || first == "prohibit" {
        (false, 1)
    } else if (first == "must" || first == "do") && second == "not" {
        (false, 2)
    } else if first == "dont" {
        (false, 1)
    } else if let Some((pol, canonical_verb)) = antonym_verb(first) {
        let mut target_words = vec![canonical_verb.to_string()];
        target_words.extend(words[1..].iter().cloned());
        return Some(Instruction {
            line: line_no,
            polarity: pol,
            target: canonicalize_target(&target_words),
            raw: trimmed.to_string(),
        });
    } else {
        return None;
    };

    if words.len() <= rest_idx {
        return None;
    }
    let target = canonicalize_target(&words[rest_idx..]);
    if target.is_empty() {
        return None;
    }
    Some(Instruction {
        line: line_no,
        polarity,
        target,
        raw: trimmed.to_string(),
    })
}

fn antonym_verb(word: &str) -> Option<(bool, &'static str)> {
    match word {
        "enable" => Some((true, "enable")),
        "disable" => Some((false, "enable")),
        "allow" => Some((true, "allow")),
        "disallow" => Some((false, "allow")),
        "include" => Some((true, "include")),
        "exclude" => Some((false, "include")),
        "prefer" => Some((true, "prefer")),
        "avoid" => Some((false, "prefer")),
        _ => None,
    }
}

fn canonicalize_target(words: &[String]) -> String {
    let filtered: Vec<&str> = words
        .iter()
        .map(String::as_str)
        .filter(|w| !matches!(*w, "the" | "a" | "an" | "please"))
        .collect();
    filtered.join(" ")
}

fn extract_commands_from_line(trimmed: &str) -> Vec<String> {
    let mut out = Vec::new();
    for token in trimmed.split(|c: char| {
        c.is_whitespace() || matches!(c, '`' | '"' | '\'' | '(' | ')' | '[' | ']' | ',')
    }) {
        let clean = token.trim_matches(|c: char| {
            !c.is_ascii_alphanumeric() && c != '.' && c != '_' && c != '-' && c != '/'
        });
        if clean.is_empty() {
            continue;
        }
        let has_script_ext = std::path::Path::new(clean).extension().is_some_and(|ext| {
            ext.eq_ignore_ascii_case("sh")
                || ext.eq_ignore_ascii_case("awk")
                || ext.eq_ignore_ascii_case("py")
        });
        if has_script_ext || clean.starts_with("scripts/") {
            let norm = normalize_command_name(clean);
            if !norm.is_empty() {
                out.push(norm);
            }
        }
    }
    if let Some(rest) = trimmed.strip_prefix("command:") {
        let val = unquote(rest.trim());
        if !val.is_empty() {
            out.push(val.to_ascii_lowercase());
        }
    }
    out
}

fn normalize_command_name(raw: &str) -> String {
    let normalized = raw.replace('\\', "/");
    let base = normalized.rsplit('/').next().unwrap_or(&normalized);
    base.to_ascii_lowercase()
}

/// Computes deterministic lexical similarity between two descriptions using word unigrams and 2-grams.
#[must_use]
pub fn description_similarity(desc_a: &str, desc_b: &str) -> f64 {
    let words_a = content_words(desc_a);
    let words_b = content_words(desc_b);
    if words_a.is_empty() || words_b.is_empty() {
        return 0.0;
    }
    let grams_a = build_ngrams(&words_a);
    let grams_b = build_ngrams(&words_b);
    let intersection = grams_a.intersection(&grams_b).count();
    let union = grams_a.union(&grams_b).count();
    if union == 0 {
        0.0
    } else {
        #[allow(clippy::cast_precision_loss)]
        {
            intersection as f64 / union as f64
        }
    }
}

fn content_words(text: &str) -> Vec<String> {
    normalize_words(text)
        .into_iter()
        .filter(|w| {
            !matches!(
                w.as_str(),
                "a" | "an" | "the" | "to" | "of" | "in" | "for" | "on" | "and" | "or"
            )
        })
        .collect()
}

fn build_ngrams(words: &[String]) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for w in words {
        set.insert(w.clone());
    }
    for pair in words.windows(2) {
        set.insert(format!("{} {}", pair[0], pair[1]));
    }
    set
}

fn check_r01(first: &SkillDoc, second: &SkillDoc, threshold: f64) -> Option<Finding> {
    let sim = description_similarity(&first.description, &second.description);
    if sim >= threshold {
        Some(Finding {
            rule: RuleId::R01,
            skill_a: first.path.clone(),
            line_a: first.description_line,
            evidence_a: first.description.clone(),
            skill_b: second.path.clone(),
            line_b: second.description_line,
            evidence_b: second.description.clone(),
            score: sim,
            message: format!(
                "Descriptions have high lexical n-gram overlap (similarity {sim:.2} >= {threshold:.2})"
            ),
            suggestion:
                "Merge the skills, narrow one description, or uninstall the redundant skill."
                    .to_string(),
        })
    } else {
        None
    }
}

fn check_r02(first: &SkillDoc, second: &SkillDoc) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut reported_triggers = BTreeSet::new();
    for (line_a, trig_a, raw_a) in &first.triggers {
        for (line_b, trig_b, raw_b) in &second.triggers {
            if trig_a == trig_b && reported_triggers.insert(trig_a.clone()) {
                findings.push(Finding {
                    rule: RuleId::R02,
                    skill_a: first.path.clone(),
                    line_a: *line_a,
                    evidence_a: raw_a.clone(),
                    skill_b: second.path.clone(),
                    line_b: *line_b,
                    evidence_b: raw_b.clone(),
                    score: 1.0,
                    message: format!("Both skills declare the same explicit trigger: 'when {trig_a}'"),
                    suggestion: "Differentiate 'Use when...' triggers so the agent can disambiguate activation.".to_string(),
                });
            }
        }
    }
    findings
}

fn check_r03(first: &SkillDoc, second: &SkillDoc) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut reported_targets = BTreeSet::new();
    for inst_a in &first.instructions {
        for inst_b in &second.instructions {
            if inst_a.target == inst_b.target
                && inst_a.polarity != inst_b.polarity
                && reported_targets.insert(inst_a.target.clone())
            {
                findings.push(Finding {
                    rule: RuleId::R03,
                    skill_a: first.path.clone(),
                    line_a: inst_a.line,
                    evidence_a: inst_a.raw.clone(),
                    skill_b: second.path.clone(),
                    line_b: inst_b.line,
                    evidence_b: inst_b.raw.clone(),
                    score: 1.0,
                    message: format!(
                        "Opposing instructions on target '{}': one mandates while the other forbids",
                        inst_a.target
                    ),
                    suggestion: "Align the policy across both skills or scope when each rule applies.".to_string(),
                });
            }
        }
    }
    findings
}

fn check_r04_r05(first: &SkillDoc, second: &SkillDoc) -> Vec<Finding> {
    let mut findings = Vec::new();
    if first.name == second.name && first.path != second.path {
        findings.push(Finding {
            rule: RuleId::R04,
            skill_a: first.path.clone(),
            line_a: first.name_line,
            evidence_a: format!("name: {}", first.name),
            skill_b: second.path.clone(),
            line_b: second.name_line,
            evidence_b: format!("name: {}", second.name),
            score: 1.0,
            message: format!(
                "Duplicate skill name '{}' in multiple paths causes shadowing",
                first.name
            ),
            suggestion: "Rename one skill or remove the shadowed installation.".to_string(),
        });
    }

    let mut reported_cmds = BTreeSet::new();
    for cmd_a in &first.commands {
        for cmd_b in &second.commands {
            if cmd_a.command == cmd_b.command && reported_cmds.insert(cmd_a.command.clone()) {
                findings.push(Finding {
                    rule: RuleId::R05,
                    skill_a: first.path.clone(),
                    line_a: cmd_a.line,
                    evidence_a: cmd_a.raw.clone(),
                    skill_b: second.path.clone(),
                    line_b: cmd_b.line,
                    evidence_b: cmd_b.raw.clone(),
                    score: 1.0,
                    message: format!(
                        "Both skills define or invoke the same script/command '{}'",
                        cmd_a.command
                    ),
                    suggestion: "Consolidate shared scripts into one skill or give each script a distinct name.".to_string(),
                });
            }
        }
    }
    findings
}

/// Compares two parsed [`SkillDoc`] instances and returns all findings between them.
#[must_use]
pub fn compare_pair(a: &SkillDoc, b: &SkillDoc, threshold: f64) -> Vec<Finding> {
    let (first, second) = if a.path <= b.path { (a, b) } else { (b, a) };
    let mut findings = Vec::new();

    if let Some(r01) = check_r01(first, second, threshold) {
        findings.push(r01);
    }
    findings.extend(check_r02(first, second));
    findings.extend(check_r03(first, second));
    findings.extend(check_r04_r05(first, second));

    findings
}

/// Scans the given filesystem paths for `SKILL.md` files and evaluates rules `SK025-R01`..`SK025-R05`.
///
/// # Errors
///
/// Returns [`Error`] if `paths` is empty, `threshold` is outside `(0.0, 1.0]`, a path does not
/// exist, or a file exceeds [`MAX_SKILL_FILE_BYTES`].
pub fn scan_paths(paths: &[PathBuf], threshold: f64) -> Result<ScanReport, Error> {
    if paths.is_empty() {
        return Err(Error::Usage("at least one path is required".to_string()));
    }
    if !(threshold > 0.0 && threshold <= 1.0) || threshold.is_nan() {
        return Err(Error::Usage(
            "threshold must be a number in (0.0, 1.0]".to_string(),
        ));
    }

    let mut skill_files = BTreeSet::new();
    for p in paths {
        if !p.exists() {
            return Err(Error::Usage(format!(
                "path does not exist: {}",
                normalize_path(p)
            )));
        }
        collect_skill_files(p, 0, &mut skill_files)?;
    }

    if skill_files.len() > MAX_SKILLS {
        return Err(Error::TooManySkills(skill_files.len()));
    }

    let mut docs_by_path: BTreeMap<String, SkillDoc> = BTreeMap::new();
    let mut warnings = Vec::new();

    for file_path in skill_files {
        let norm_path = normalize_path(&file_path);
        let metadata = fs::metadata(&file_path).map_err(|e| Error::Io(e.to_string()))?;
        let len = usize::try_from(metadata.len()).unwrap_or(usize::MAX);
        if len > MAX_SKILL_FILE_BYTES {
            return Err(Error::InputTooLarge {
                path: norm_path,
                size: len,
            });
        }
        let content = fs::read_to_string(&file_path).map_err(|e| Error::Io(e.to_string()))?;
        let extra_scripts = discover_sibling_scripts(&file_path);
        match parse_skill_str(&norm_path, &content, &extra_scripts)? {
            Ok(doc) => {
                docs_by_path.insert(norm_path, doc);
            }
            Err(warning) => warnings.push(warning),
        }
    }

    let docs: Vec<SkillDoc> = docs_by_path.into_values().collect();
    if docs.len() == 1 {
        warnings.push(format!(
            "Only 1 valid skill found ({}); at least 2 skills are required to detect overlaps.",
            docs[0].path
        ));
    } else if docs.is_empty() {
        warnings.push("No valid skills found in the provided paths.".to_string());
    }

    let mut findings = Vec::new();
    for i in 0..docs.len() {
        for j in (i + 1)..docs.len() {
            findings.extend(compare_pair(&docs[i], &docs[j], threshold));
        }
    }

    findings.sort_by(|a, b| {
        a.rule
            .cmp(&b.rule)
            .then_with(|| a.skill_a.cmp(&b.skill_a))
            .then_with(|| a.skill_b.cmp(&b.skill_b))
            .then_with(|| a.line_a.cmp(&b.line_a))
            .then_with(|| a.line_b.cmp(&b.line_b))
    });

    Ok(ScanReport {
        skills_count: docs.len(),
        warnings,
        findings,
    })
}

fn collect_skill_files(
    path: &Path,
    depth: usize,
    out: &mut BTreeSet<PathBuf>,
) -> Result<(), Error> {
    if depth > MAX_SCAN_DEPTH {
        return Ok(());
    }
    if path.is_file() {
        if path
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("SKILL.md"))
        {
            out.insert(path.to_path_buf());
        }
        return Ok(());
    }
    if path.is_dir() {
        let entries = fs::read_dir(path).map_err(|e| Error::Io(e.to_string()))?;
        let mut sorted_entries = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| Error::Io(e.to_string()))?;
            sorted_entries.push(entry.path());
        }
        sorted_entries.sort();
        for child in sorted_entries {
            collect_skill_files(&child, depth + 1, out)?;
        }
    }
    Ok(())
}

fn discover_sibling_scripts(skill_md: &Path) -> Vec<String> {
    let mut scripts = Vec::new();
    let Some(parent) = skill_md.parent() else {
        return scripts;
    };
    let scripts_dir = parent.join("scripts");
    if !scripts_dir.is_dir() {
        return scripts;
    }
    if let Ok(entries) = fs::read_dir(scripts_dir) {
        let mut names = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file()
                && let Some(name) = p.file_name().and_then(|n| n.to_str())
            {
                names.push(format!("scripts/{name}"));
            }
        }
        names.sort();
        scripts.extend(names);
    }
    scripts
}

fn normalize_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Runs the CLI from an iterator of arguments, writing output to a `String` and returning `(exit_code, output)`.
///
/// Exit codes:
/// - `0`: No findings
/// - `1`: One or more findings detected
/// - `2`: Usage or input error
#[must_use]
pub fn run_cli<I, S>(args: I) -> (i32, String)
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let collected: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    match execute_cli(&collected) {
        Ok((code, text)) => (code, text),
        Err(err) => (2, format!("{err}\n")),
    }
}

fn execute_cli(args: &[String]) -> Result<(i32, String), Error> {
    let slice = if args
        .first()
        .is_some_and(|a| a.ends_with("sod") || a.ends_with("skill-overlap-detector"))
    {
        &args[1..]
    } else {
        args
    };

    if slice.is_empty() {
        return Err(Error::Usage(
            "missing command (expected 'scan' or 'pair')".to_string(),
        ));
    }

    let cmd = slice[0].as_str();
    if cmd == "--help" || cmd == "-h" || cmd == "help" {
        return Ok((0, help_text()));
    }

    let mut format = OutputFormat::Markdown;
    let mut threshold = DEFAULT_THRESHOLD;
    let mut positional = Vec::new();

    let mut i = 1;
    while i < slice.len() {
        let flag = slice[i].as_str();
        if flag == "--format" {
            i += 1;
            let Some(val) = slice.get(i) else {
                return Err(Error::Usage(
                    "--format requires a value (json|md)".to_string(),
                ));
            };
            format = parse_format_arg(val)?;
        } else if let Some(val) = flag.strip_prefix("--format=") {
            format = parse_format_arg(val)?;
        } else if let Some(val) = flag.strip_prefix("--format ") {
            format = parse_format_arg(val.trim())?;
        } else if flag == "--threshold" {
            i += 1;
            let Some(val) = slice.get(i) else {
                return Err(Error::Usage(
                    "--threshold requires a float value in (0.0, 1.0]".to_string(),
                ));
            };
            threshold = parse_threshold_arg(val)?;
        } else if let Some(val) = flag.strip_prefix("--threshold=") {
            threshold = parse_threshold_arg(val)?;
        } else if flag.starts_with('-') {
            return Err(Error::Usage(format!("unknown flag '{flag}'")));
        } else {
            positional.push(PathBuf::from(flag));
        }
        i += 1;
    }

    match cmd {
        "scan" => {
            if positional.is_empty() {
                return Err(Error::Usage(
                    "scan requires at least one <path>".to_string(),
                ));
            }
            let report = scan_paths(&positional, threshold)?;
            let code = i32::from(!report.findings.is_empty());
            Ok((code, report.render(format)))
        }
        "pair" => {
            if positional.len() != 2 {
                return Err(Error::Usage(
                    "pair requires exactly two paths: <skillA> <skillB>".to_string(),
                ));
            }
            let report = scan_paths(&positional, threshold)?;
            let code = i32::from(!report.findings.is_empty());
            Ok((code, report.render(format)))
        }
        other => Err(Error::Usage(format!(
            "unknown command '{other}' (expected 'scan' or 'pair')"
        ))),
    }
}

fn parse_format_arg(val: &str) -> Result<OutputFormat, Error> {
    match val {
        "json" => Ok(OutputFormat::Json),
        "md" | "markdown" => Ok(OutputFormat::Markdown),
        other => Err(Error::Usage(format!(
            "unsupported format '{other}' (expected 'json' or 'md')"
        ))),
    }
}

fn parse_threshold_arg(val: &str) -> Result<f64, Error> {
    val.parse::<f64>()
        .map_err(|_| Error::Usage(format!("invalid threshold '{val}' (expected float)")))
}

fn help_text() -> String {
    "Usage:\n  sod scan <paths...> [--threshold 0.6] [--format json|md]\n  sod pair <skillA> <skillB> [--threshold 0.6] [--format json|md]\n"
        .to_string()
}
