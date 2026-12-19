//! Integration tests for `jmc validate` using the Phase 0 acceptance samples.

use std::path::PathBuf;
use std::process::{Command, Output};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root exists")
}

fn run_validate(relative: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_jmc"))
        .arg("validate")
        .arg(workspace_root().join(relative))
        .output()
        .expect("jmc runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n")
}

#[test]
fn samples_content_passes() {
    let output = run_validate("samples/content");
    let out = stdout(&output);
    assert!(
        output.status.success(),
        "stdout:\n{out}\nstderr:\n{}",
        stderr(&output)
    );
    assert_eq!(out.lines().filter(|l| l.starts_with("OK    ")).count(), 2);
    assert!(!out.contains("ERROR"));
    assert!(out.contains("introduction-to-differentiation.md"));
    assert!(out.contains("differentiation-practice.quiz.md"));
}

#[test]
fn samples_invalid_reports_all_seven_failing_files() {
    let output = run_validate("samples/invalid");
    let out = stdout(&output);
    assert!(
        !output.status.success(),
        "invalid samples must exit non-zero"
    );

    let errors: Vec<&str> = out.lines().filter(|l| l.starts_with("ERROR ")).collect();
    assert_eq!(errors.len(), 7, "stdout:\n{out}");
    assert_eq!(out.lines().filter(|l| l.starts_with("OK    ")).count(), 1);
    assert!(out.contains("OK    ") && out.contains("duplicate-id-a.md"));

    // Every failing file is named with its expected reason.
    let expectations = [
        ("bad-status.md", "is not one of"),
        ("duplicate-id-b.md", "duplicate of duplicate-id-a.md"),
        (
            "id-subject-mismatch.md",
            "first two segments must equal subject and topic",
        ),
        ("missing-id.md", "\"id\" is a required property"),
        (
            "quiz-answer-out-of-range.md",
            "answer 5 is outside the 3 options",
        ),
        (
            "related-missing-target.md",
            "no resource has id mathematics.calculus.does-not-exist",
        ),
        ("unknown-field.md", "'descripton' was unexpected"),
    ];
    for (file, expected) in expectations {
        let line = out
            .lines()
            .find(|l| l.starts_with("ERROR ") && l.ends_with(file))
            .unwrap_or_else(|| panic!("missing ERROR line for {file}\n{out}"));
        let start = out.find(line).expect("line exists");
        let tail = &out[start..];
        let block = match tail.find("\nOK    ").or_else(|| tail.find("\nERROR ")) {
            Some(end) => &tail[..end],
            None => tail,
        };
        assert!(
            block.contains(expected),
            "{file} should report '{expected}', got:\n{block}"
        );
    }

    // The duplicate is reported on the later file, never on duplicate-id-a.md.
    for line in out.lines() {
        if line.starts_with("ERROR ") && line.ends_with("duplicate-id-a.md") {
            panic!("duplicate-id-a.md must be OK, got: {line}");
        }
    }
    let duplicate_block_start = out
        .lines()
        .position(|l| l.starts_with("ERROR ") && l.ends_with("duplicate-id-b.md"))
        .expect("duplicate-id-b reported");
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines[duplicate_block_start + 1].contains("duplicate of duplicate-id-a.md"));
}

#[test]
fn missing_folder_is_reported() {
    let output = Command::new(env!("CARGO_BIN_EXE_jmc"))
        .args(["validate", "does-not-exist"])
        .output()
        .expect("jmc runs");
    assert!(!output.status.success());
    assert!(stderr(&output).contains("content folder not found"));
}
