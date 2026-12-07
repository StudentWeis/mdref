//! Command-line output and error handling.

#![expect(
    clippy::unwrap_used,
    reason = "fixture and assertion failures must fail the test"
)]
#[path = "common/fixture.rs"]
mod common;

use common::{read_file, run_cli, temp_dir, write_file};
use serde_json::Value;

// CLI tests only cover process-level contracts: argument wiring, exit codes,
// stdout/stderr output, and one representative end-to-end flow per command.
// Core path rewriting and error-branch behavior stays in lib_* and error tests.

// ============= find command tests =============

#[test]
fn test_cli_find_examples_root_reports_references_and_links() {
    let output = run_cli(&["find", "examples/main.md", "--root", "examples"]);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("References to"));
    assert!(stdout.contains("Links in"));
}

#[test]
fn test_cli_find_no_references() {
    let temp_dir = temp_dir();
    let file = temp_dir.path().join("lonely.md");
    write_file(&file, "# Lonely file");

    let output = run_cli(&[
        "find",
        file.to_str().unwrap(),
        "--root",
        temp_dir.path().to_str().unwrap(),
    ]);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("No references found"));
}

#[test]
fn test_cli_find_json_format_outputs_machine_readable_payload() {
    let temp_dir = temp_dir();
    let target = temp_dir.path().join("target.md");
    let reference = temp_dir.path().join("index.md");
    write_file(&target, "[Guide](guide.md)");
    write_file(&reference, "See [target](target.md)");

    let output = run_cli(&[
        "find",
        target.to_str().unwrap(),
        "--root",
        temp_dir.path().to_str().unwrap(),
        "--format",
        "json",
    ]);

    assert!(output.status.success());
    assert_eq!(output.stderr.as_slice(), b"");

    let payload: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["operation"], "find");
    assert_eq!(payload["target"], target.to_str().unwrap());
    assert_eq!(payload["references"].as_array().unwrap().len(), 1);
    assert_eq!(payload["links"].as_array().unwrap().len(), 1);
}

#[test]
fn test_cli_find_json_format_outputs_machine_readable_error() {
    let temp_dir = temp_dir();
    let missing = temp_dir.path().join("missing.md");

    let output = run_cli(&[
        "find",
        missing.to_str().unwrap(),
        "--root",
        temp_dir.path().to_str().unwrap(),
        "--format",
        "json",
    ]);

    assert!(!output.status.success());
    assert_eq!(output.stdout.as_slice(), b"");

    let payload: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(payload["operation"], "find");
    assert_eq!(payload["target"], missing.to_str().unwrap());
    assert!(payload["error"].as_str().unwrap().contains("IO error"));
}

#[test]
fn test_cli_mv_json_format_outputs_machine_readable_payload() {
    let temp_dir = temp_dir();
    let source = temp_dir.path().join("doc.md");
    let target = temp_dir.path().join("archive").join("doc.md");
    let reference = temp_dir.path().join("index.md");
    write_file(&source, "# Document");
    write_file(&reference, "See [doc](doc.md) for details.");

    let output = run_cli(&[
        "mv",
        source.to_str().unwrap(),
        target.to_str().unwrap(),
        "--root",
        temp_dir.path().to_str().unwrap(),
        "--format",
        "json",
    ]);

    assert!(output.status.success());
    assert_eq!(output.stderr.as_slice(), b"");

    let payload: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["operation"], "mv");
    assert_eq!(payload["source"], source.to_str().unwrap());
    assert_eq!(payload["destination"], target.to_str().unwrap());
    assert_eq!(payload["dry_run"], false);
    assert_eq!(payload["changes"].as_array().unwrap().len(), 1);

    let ref_content = read_file(&reference);
    assert!(ref_content.contains("archive/doc.md"));
}

#[test]
fn test_cli_mv_json_format_outputs_machine_readable_error() {
    let temp_dir = temp_dir();
    let source = temp_dir.path().join("missing.md");
    let target = temp_dir.path().join("archive").join("missing.md");

    let output = run_cli(&[
        "mv",
        source.to_str().unwrap(),
        target.to_str().unwrap(),
        "--root",
        temp_dir.path().to_str().unwrap(),
        "--format",
        "json",
    ]);

    assert!(!output.status.success());
    assert_eq!(output.stdout.as_slice(), b"");

    let payload: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(payload["operation"], "mv");
    assert_eq!(payload["source"], source.to_str().unwrap());
    assert_eq!(payload["destination"], target.to_str().unwrap());
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("source path does not exist")
    );
}

#[test]
fn test_cli_rename_json_format_outputs_machine_readable_payload() {
    let temp_dir = temp_dir();
    let source = temp_dir.path().join("old_doc.md");
    let reference = temp_dir.path().join("index.md");
    write_file(&source, "# Old Document");
    write_file(&reference, "See [doc](old_doc.md) for info.");

    let output = run_cli(&[
        "rename",
        source.to_str().unwrap(),
        "new_doc.md",
        "--root",
        temp_dir.path().to_str().unwrap(),
        "--format",
        "json",
    ]);

    assert!(output.status.success());
    assert_eq!(output.stderr.as_slice(), b"");

    let payload: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["operation"], "rename");
    assert_eq!(payload["source"], source.to_str().unwrap());
    assert_eq!(payload["new_name"], "new_doc.md");
    assert_eq!(payload["dry_run"], false);
    assert_eq!(payload["changes"].as_array().unwrap().len(), 1);

    let ref_content = read_file(&reference);
    assert!(ref_content.contains("new_doc.md"));
}

#[test]
fn test_cli_rename_json_format_outputs_machine_readable_error() {
    let temp_dir = temp_dir();
    let source = temp_dir.path().join("missing.md");

    let output = run_cli(&[
        "rename",
        source.to_str().unwrap(),
        "new_doc.md",
        "--root",
        temp_dir.path().to_str().unwrap(),
        "--format",
        "json",
    ]);

    assert!(!output.status.success());
    assert_eq!(output.stdout.as_slice(), b"");

    let payload: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(payload["operation"], "rename");
    assert_eq!(payload["source"], source.to_str().unwrap());
    assert_eq!(payload["new_name"], "new_doc.md");
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("source path does not exist")
    );
}

// ============= mv command tests =============

#[test]
fn test_cli_mv_runtime_error_reports_exit_code_and_stderr() {
    let temp_dir = temp_dir();
    let output = run_cli(&[
        "mv",
        temp_dir.path().join("ghost.md").to_str().unwrap(),
        temp_dir.path().join("target.md").to_str().unwrap(),
        "--root",
        temp_dir.path().to_str().unwrap(),
    ]);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Error:"));
}

// ============= version and help =============

#[test]
fn test_cli_version_flag_prints_binary_version() {
    let output = run_cli(&["--version"]);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mdref"));
}

#[test]
fn test_cli_help_flag_lists_available_commands() {
    let output = run_cli(&["--help"]);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("find"));
    assert!(stdout.contains("mv"));
    assert!(stdout.contains("rename"));
}

#[test]
fn test_cli_no_args_returns_nonzero_exit_status() {
    let output = run_cli(&[]);

    // clap should print usage/help and exit with error
    assert!(!output.status.success());
}

// ============= End-to-end: mv with reference update =============

#[test]
fn test_cli_mv_updates_references_e2e() {
    let temp_dir = temp_dir();
    let source = temp_dir.path().join("doc.md");
    let ref_file = temp_dir.path().join("index.md");
    write_file(&source, "# Document");
    write_file(&ref_file, "See [doc](doc.md) for details.");

    let target = temp_dir.path().join("archive").join("doc.md");
    let output = run_cli(&[
        "mv",
        source.to_str().unwrap(),
        target.to_str().unwrap(),
        "--root",
        temp_dir.path().to_str().unwrap(),
    ]);

    assert!(output.status.success());

    // Verify reference was updated
    let ref_content = read_file(&ref_file);
    assert!(ref_content.contains("archive/doc.md"));
    assert!(!ref_content.contains("](doc.md)"));
}

// ============= End-to-end: rename with reference update =============

#[test]
fn test_cli_rename_updates_references_e2e() {
    let temp_dir = temp_dir();
    let source = temp_dir.path().join("old_doc.md");
    let ref_file = temp_dir.path().join("index.md");
    write_file(&source, "# Old Document");
    write_file(&ref_file, "See [doc](old_doc.md) for info.");

    let output = run_cli(&[
        "rename",
        source.to_str().unwrap(),
        "new_doc.md",
        "--root",
        temp_dir.path().to_str().unwrap(),
    ]);

    assert!(output.status.success());

    let ref_content = read_file(&ref_file);
    assert!(ref_content.contains("new_doc.md"));
    assert!(!ref_content.contains("old_doc.md"));
}

// ============= dry-run CLI tests =============

#[test]
fn test_cli_mv_dry_run_does_not_move() {
    let temp_dir = temp_dir();
    let source = temp_dir.path().join("source.md");
    let target = temp_dir.path().join("target.md");
    write_file(&source, "# Source");

    let ref_file = temp_dir.path().join("ref.md");
    write_file(&ref_file, "[Source](source.md)");

    let output = run_cli(&[
        "mv",
        source.to_str().unwrap(),
        target.to_str().unwrap(),
        "--root",
        temp_dir.path().to_str().unwrap(),
        "--dry-run",
    ]);

    assert!(output.status.success());

    // Source should still exist, target should not
    assert!(source.exists(), "Source should still exist after dry-run");
    assert!(
        !target.exists(),
        "Target should not be created during dry-run"
    );

    // Reference should be unchanged
    let ref_content = read_file(&ref_file);
    assert_eq!(ref_content, "[Source](source.md)");

    // Stdout should contain dry-run output
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("[dry-run]"),
        "Dry-run output should contain [dry-run] prefix. Got: {stdout}"
    );
}

#[rstest::rstest]
#[case::file_default_root(false, false)]
#[case::file_explicit_root(false, true)]
#[case::directory_default_root(true, false)]
#[case::directory_explicit_root(true, true)]
fn test_cli_mv_preserves_inbound_path_style(#[case] directory: bool, #[case] explicit_root: bool) {
    let fixture = temp_dir();
    let root = fixture.path();
    let source = root.join("docs/old.md");
    let reference = root.join("index.md");
    let (source_arg, destination_arg, destination) = if directory {
        ("docs", "archive/moved", "archive/moved/old.md")
    } else {
        ("docs/old.md", "archive/new.md", "archive/new.md")
    };
    let absolute_source = root
        .join("docs/old.md")
        .to_string_lossy()
        .replace('\\', "/");
    let initial = format!("[Relative](docs/old.md#topic)\n[Absolute](<{absolute_source}#topic>)");
    std::fs::create_dir(root.join("archive")).unwrap();
    write_file(&source, "# Topic");
    write_file(&reference, &initial);

    let run = |dry_run| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_mdref"));
        command
            .current_dir(root)
            .args(["mv", source_arg, destination_arg, "--format", "json"]);
        if explicit_root {
            command.arg("--root").arg(root);
        }
        if dry_run {
            command.arg("--dry-run");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };

    let plan = run(true);
    assert!(source.exists());
    assert!(!root.join(destination).exists());
    assert_eq!(read_file(&reference), initial);
    assert_eq!(
        plan["changes"][0]["replacements"][0]["new_pattern"],
        format!("]({destination}#topic)")
    );

    let applied = run(false);
    assert_eq!(applied["changes"], plan["changes"]);
    let content = read_file(&reference);
    let (relative, absolute) = content.split_once('\n').unwrap();
    assert_eq!(relative, format!("[Relative]({destination}#topic)"));
    let absolute = absolute
        .strip_prefix("[Absolute](<")
        .unwrap()
        .strip_suffix("#topic>)")
        .unwrap();
    let link_path = mdref::core::util::url_decode_link(absolute);
    let link_path = std::path::Path::new(&link_path);
    assert!(link_path.is_absolute(), "{absolute}");
    assert!(!absolute.starts_with("//%3F/"), "{absolute}");
    assert_eq!(
        link_path.canonicalize().unwrap(),
        root.join(destination).canonicalize().unwrap()
    );
    assert!(!source.exists());
    assert!(root.join(destination).is_file());
}

#[test]
fn test_cli_rename_dry_run_does_not_rename() {
    let temp_dir = temp_dir();
    let source = temp_dir.path().join("old.md");
    write_file(&source, "# Old name");

    let ref_file = temp_dir.path().join("ref.md");
    write_file(&ref_file, "[Old](old.md)");

    let output = run_cli(&[
        "rename",
        source.to_str().unwrap(),
        "new.md",
        "--root",
        temp_dir.path().to_str().unwrap(),
        "--dry-run",
    ]);

    assert!(output.status.success());

    // Source should still exist, new name should not
    assert!(source.exists(), "Source should still exist after dry-run");
    assert!(
        !temp_dir.path().join("new.md").exists(),
        "Renamed file should not be created during dry-run"
    );

    // Reference should be unchanged
    let ref_content = read_file(&ref_file);
    assert_eq!(ref_content, "[Old](old.md)");

    // Stdout should contain dry-run output
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("[dry-run]"),
        "Dry-run output should contain [dry-run] prefix. Got: {stdout}"
    );
}
