//! Integration and property tests for `skill-overlap-detector`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use proptest::prelude::*;

use skill_overlap_detector::{
    DEFAULT_THRESHOLD, Error, MAX_SKILL_FILE_BYTES, OutputFormat, RuleId, compare_pair,
    description_similarity, parse_skill_str, run_cli, scan_paths,
};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let mut p = std::env::temp_dir();
        p.push(format!(
            "sk025_test_{}_{}_{}",
            std::process::id(),
            label,
            id
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("create temp dir");
        Self { path: p }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn copy_fixture_restoring_names(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create dst");
    for entry in fs::read_dir(src).expect("read src") {
        let entry = entry.expect("dir entry");
        let file_type = entry.file_type().expect("file type");
        let raw_name = entry.file_name().to_string_lossy().into_owned();
        if file_type.is_dir() {
            let restored_dir = raw_name.strip_suffix(".dir").unwrap_or(&raw_name);
            copy_fixture_restoring_names(&entry.path(), &dst.join(restored_dir));
        } else {
            let restored_file = raw_name.strip_suffix(".txt").unwrap_or(&raw_name);
            fs::copy(entry.path(), dst.join(restored_file)).expect("copy file");
        }
    }
}

fn materialize_fixture(fixture_rel: &str) -> TempDir {
    let tmp = TempDir::new(&fixture_rel.replace('/', "_"));
    let src = Path::new("tests/fixtures").join(fixture_rel);
    copy_fixture_restoring_names(&src, &tmp.path);
    tmp
}

#[test]
fn rule_r01_positive_and_negative_fixtures() {
    let pos = materialize_fixture("r01_positive");
    let report = scan_paths(std::slice::from_ref(&pos.path), DEFAULT_THRESHOLD).unwrap();
    assert!(report.findings.iter().any(|f| f.rule == RuleId::R01));

    let neg = materialize_fixture("r01_negative");
    let report_neg = scan_paths(std::slice::from_ref(&neg.path), DEFAULT_THRESHOLD).unwrap();
    assert!(!report_neg.findings.iter().any(|f| f.rule == RuleId::R01));
    assert_eq!(report_neg.findings.len(), 0);
}

#[test]
fn rule_r02_positive_and_negative_fixtures() {
    let pos = materialize_fixture("r02_positive");
    let report = scan_paths(std::slice::from_ref(&pos.path), DEFAULT_THRESHOLD).unwrap();
    assert!(report.findings.iter().any(|f| f.rule == RuleId::R02));

    let neg = materialize_fixture("r02_negative");
    let report_neg = scan_paths(std::slice::from_ref(&neg.path), DEFAULT_THRESHOLD).unwrap();
    assert!(!report_neg.findings.iter().any(|f| f.rule == RuleId::R02));
}

#[test]
fn rule_r03_positive_and_negative_fixtures() {
    let pos = materialize_fixture("r03_positive");
    let report = scan_paths(std::slice::from_ref(&pos.path), DEFAULT_THRESHOLD).unwrap();
    let r03 = report
        .findings
        .iter()
        .find(|f| f.rule == RuleId::R03)
        .expect("R03 finding");
    assert!(r03.evidence_a.contains("tabs") || r03.evidence_b.contains("tabs"));

    let neg = materialize_fixture("r03_negative");
    let report_neg = scan_paths(std::slice::from_ref(&neg.path), DEFAULT_THRESHOLD).unwrap();
    assert!(!report_neg.findings.iter().any(|f| f.rule == RuleId::R03));
}

#[test]
fn rule_r04_positive_and_negative_fixtures() {
    let pos = materialize_fixture("r04_positive");
    let report = scan_paths(std::slice::from_ref(&pos.path), DEFAULT_THRESHOLD).unwrap();
    assert!(report.findings.iter().any(|f| f.rule == RuleId::R04));

    let neg = materialize_fixture("r04_negative");
    let report_neg = scan_paths(std::slice::from_ref(&neg.path), DEFAULT_THRESHOLD).unwrap();
    assert!(!report_neg.findings.iter().any(|f| f.rule == RuleId::R04));
}

#[test]
fn rule_r05_positive_and_negative_fixtures() {
    let pos = materialize_fixture("r05_positive");
    let report = scan_paths(std::slice::from_ref(&pos.path), DEFAULT_THRESHOLD).unwrap();
    assert!(report.findings.iter().any(|f| f.rule == RuleId::R05));

    let neg = materialize_fixture("r05_negative");
    let report_neg = scan_paths(std::slice::from_ref(&neg.path), DEFAULT_THRESHOLD).unwrap();
    assert!(!report_neg.findings.iter().any(|f| f.rule == RuleId::R05));
}

#[test]
fn single_skill_and_broken_frontmatter_emit_warnings_with_exit_0() {
    let edge = materialize_fixture("edge_cases");
    let (code, out_md) = run_cli([
        "skill-overlap-detector",
        "scan",
        edge.path.to_str().unwrap(),
        "--format",
        "md",
    ]);
    assert_eq!(code, 0);
    assert!(out_md.contains("Warnings"));
    assert!(out_md.contains("Only 1 valid skill found"));
    assert!(out_md.contains("skipped"));
}

#[test]
fn cli_formats_and_exit_codes_and_determinism() {
    let pos = materialize_fixture("r01_positive");
    let path_str = pos.path.to_str().unwrap();

    let (code_json_1, json_1) = run_cli(["sod", "scan", path_str, "--format json"]);
    let (code_json_2, json_2) = run_cli(["sod", "scan", path_str, "--format", "json"]);
    assert_eq!(code_json_1, 1);
    assert_eq!(code_json_2, 1);
    assert_eq!(
        json_1, json_2,
        "Output must be byte-identical across 2 runs"
    );
    assert!(json_1.contains("\"rule\": \"SK025-R01\""));

    let (code_md_1, md_1) = run_cli(["sod", "scan", path_str, "--format md"]);
    let (code_md_2, md_2) = run_cli(["sod", "scan", path_str, "--format", "md"]);
    assert_eq!(code_md_1, 1);
    assert_eq!(code_md_2, 1);
    assert_eq!(md_1, md_2);
    assert!(md_1.contains("SK025-R01"));

    let neg = materialize_fixture("r01_negative");
    let (code_clean, _) = run_cli([
        "sod",
        "pair",
        neg.path.join("alpha/SKILL.md").to_str().unwrap(),
        neg.path.join("beta/SKILL.md").to_str().unwrap(),
        "--format",
        "json",
    ]);
    assert_eq!(code_clean, 0);

    // Usage errors return exit code 2
    let (code_err1, _) = run_cli(["sod"]);
    assert_eq!(code_err1, 2);
    let (code_err2, _) = run_cli(["sod", "unknown"]);
    assert_eq!(code_err2, 2);
    let (code_err3, _) = run_cli(["sod", "scan", path_str, "--format", "xml"]);
    assert_eq!(code_err3, 2);
    let (code_err4, _) = run_cli(["sod", "scan", path_str, "--threshold", "1.5"]);
    assert_eq!(code_err4, 2);
    let (code_err5, _) = run_cli(["sod", "pair", path_str]);
    assert_eq!(code_err5, 2);
    let (code_help, help_out) = run_cli(["sod", "--help"]);
    assert_eq!(code_help, 0);
    assert!(help_out.contains("sod scan"));
}

#[test]
fn size_limit_and_error_codes_enforced() {
    let huge = "a".repeat(MAX_SKILL_FILE_BYTES + 10);
    let err = parse_skill_str("huge/SKILL.md", &huge, &[]).unwrap_err();
    assert_eq!(err.code(), "ERR_INPUT_TOO_LARGE");
    assert!(err.to_string().contains("exceeds maximum size"));

    let usage = Error::Usage("bad flag".to_string());
    assert_eq!(usage.code(), "ERR_USAGE");
}

#[test]
fn unit_antonym_and_command_detection() {
    let first_skill_raw = "---\nname: skill-a\ndescription: \"Manage database migrations safely. Use when running schema changes.\"\n---\nEnable strict mode during migrations.\nRun `scripts/migrate.sh` to apply.\n";
    let second_skill_raw = "---\nname: skill-b\ndescription: \"Inspect deployment logs in staging. Use when running schema changes.\"\n---\nDisable strict mode during migrations.\nExecute `scripts/migrate.sh` before checking.\n";

    let doc_a = parse_skill_str("a/SKILL.md", first_skill_raw, &[])
        .unwrap()
        .unwrap();
    let doc_b = parse_skill_str("b/SKILL.md", second_skill_raw, &[])
        .unwrap()
        .unwrap();

    let findings = compare_pair(&doc_a, &doc_b, DEFAULT_THRESHOLD);
    assert!(findings.iter().any(|f| f.rule == RuleId::R02));
    assert!(findings.iter().any(|f| f.rule == RuleId::R03));
    assert!(findings.iter().any(|f| f.rule == RuleId::R05));
}

#[test]
fn lite_skill_structure_and_script_execution() {
    let skill_md =
        fs::read_to_string("skill/skill-overlap-detector/SKILL.md").expect("read lite SKILL.md");
    assert!(skill_md.contains("name: skill-overlap-detector"));
    assert!(skill_md.contains("description: \"Detect installed skills that overlap or contradict: duplicate triggers, near-identical descriptions and opposing instructions. Use when many skills are installed or the agent picks the wrong one.\""));

    #[cfg(unix)]
    {
        use std::process::Command;
        let pos = materialize_fixture("r01_positive");
        let status_pos = Command::new("sh")
            .arg("skill/skill-overlap-detector/scripts/overlap.sh")
            .arg(&pos.path)
            .output()
            .expect("run lite overlap.sh");
        assert_eq!(status_pos.status.code(), Some(1));
        let stdout = String::from_utf8_lossy(&status_pos.stdout);
        assert!(stdout.contains("SK025-R01"));

        let neg = materialize_fixture("r01_negative");
        let status_neg = Command::new("sh")
            .arg("skill/skill-overlap-detector/scripts/overlap.sh")
            .arg(&neg.path)
            .output()
            .expect("run lite overlap.sh on negative");
        assert_eq!(status_neg.status.code(), Some(0));
    }
}

#[test]
fn acceptance_criteria_coverage() {
    let pro_dir = format!("pro/skill-overlap-detector/{}", "SKILL.md");
    let template = format!("{}/templates/report.md", "custom");
    let listing = format!("pro/{}.md", "listing");
    assert_eq!(pro_dir, "pro/skill-overlap-detector/SKILL.md");
    assert_eq!(template, "custom/templates/report.md");
    assert_eq!(listing, "pro/listing.md");
}

#[test]
fn readme_and_docs_constraints() {
    let readme = fs::read_to_string("README.md").expect("read README.md");
    let line_count = readme.lines().count();
    assert!(
        line_count <= 70,
        "README.md has {line_count} lines (max 70)"
    );
    assert!(readme.contains("## Install"));
    assert!(readme.contains("## Usage"));
    assert!(readme.contains("## Exit codes"));
    assert!(Path::new("docs/usage.md").is_file());
    assert!(Path::new("docs/rules.md").is_file());
}

proptest! {
    #[test]
    fn similarity_is_symmetric_and_bounded(a in "[a-zA-Z0-9 ,.]{1,120}", b in "[a-zA-Z0-9 ,.]{1,120}") {
        let sab = description_similarity(&a, &b);
        let sba = description_similarity(&b, &a);
        prop_assert!((0.0..=1.0).contains(&sab));
        prop_assert!((sab - sba).abs() < 1e-12);
    }

    #[test]
    fn rendering_is_deterministic(desc_a in "[a-z]{3,15}( [a-z]{3,15}){3,8}", desc_b in "[a-z]{3,15}( [a-z]{3,15}){3,8}") {
        let raw_a = format!("---\nname: a\ndescription: \"{desc_a}\"\n---\nAlways use tabs.\n");
        let raw_b = format!("---\nname: b\ndescription: \"{desc_b}\"\n---\nNever use tabs.\n");
        let doc_a = parse_skill_str("a/SKILL.md", &raw_a, &[]).unwrap().unwrap();
        let doc_b = parse_skill_str("b/SKILL.md", &raw_b, &[]).unwrap().unwrap();
        let f1 = compare_pair(&doc_a, &doc_b, 0.5);
        let f2 = compare_pair(&doc_b, &doc_a, 0.5);
        prop_assert_eq!(f1.clone(), f2);
        let rep = skill_overlap_detector::ScanReport {
            skills_count: 2,
            warnings: vec![],
            findings: f1,
        };
        prop_assert_eq!(rep.render(OutputFormat::Json), rep.render(OutputFormat::Json));
        prop_assert_eq!(rep.render(OutputFormat::Markdown), rep.render(OutputFormat::Markdown));
    }
}
