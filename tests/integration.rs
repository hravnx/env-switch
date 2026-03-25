use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn reports_when_no_template_files_exist() {
    let temp_dir = tempdir().unwrap();

    fs::write(temp_dir.path().join(".env"), "CURRENT=value\n").unwrap();
    fs::write(temp_dir.path().join(".env.local"), "LOCAL=value\n").unwrap();

    Command::cargo_bin("env-switch")
        .unwrap()
        .current_dir(temp_dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "No files matching .env.template.* were found in the current directory.",
        ));
}

#[test]
fn lists_only_template_files_and_copies_selection_to_dotenv() {
    let temp_dir = tempdir().unwrap();

    fs::write(temp_dir.path().join(".env.template.prod"), "MODE=prod\n").unwrap();
    fs::write(temp_dir.path().join(".env.template.dev"), "MODE=dev\n").unwrap();
    fs::write(temp_dir.path().join(".env"), "MODE=old\n").unwrap();
    fs::write(temp_dir.path().join(".env.dev"), "IGNORED=1\n").unwrap();
    fs::write(temp_dir.path().join(".env.template"), "IGNORED=2\n").unwrap();
    fs::create_dir(temp_dir.path().join(".env.template.dir")).unwrap();

    Command::cargo_bin("env-switch")
        .unwrap()
        .current_dir(temp_dir.path())
        .write_stdin("1\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("1. .env.template.dev"))
        .stdout(predicate::str::contains("2. .env.template.prod"))
        .stdout(predicate::str::contains("Copied .env.template.dev to .env"))
        .stdout(predicate::str::contains(".env.dev").not())
        .stdout(predicate::str::contains("1. .env.template\n").not());

    assert_eq!(
        fs::read_to_string(temp_dir.path().join(".env")).unwrap(),
        "MODE=dev\n"
    );
}
