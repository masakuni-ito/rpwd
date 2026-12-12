//! End-to-end tests: run the built `rpwd` binary and check stdout, stderr and exit code.

use assert_cmd::Command;
use assert_cmd::cargo::cargo_bin;
use predicates::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RESET: &str = "\x1b[0m";

/// A command with a predictable environment: color-related variables are cleared
/// so that results do not depend on the developer's shell or the CI runner.
fn rpwd() -> Command {
    let mut cmd = Command::new(cargo_bin!("rpwd"));
    cmd.env_remove("CLICOLOR_FORCE")
        .env_remove("CLICOLOR")
        .env_remove("NO_COLOR");
    cmd
}

/// Creates `<tmp>/<name>/real` and a symlink `<tmp>/<name>/link -> real`.
/// Returns (real path, link path), both based on the canonical temp dir.
fn real_dir_and_symlink(name: &str) -> (PathBuf, PathBuf) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("real")).unwrap();
    let base = base.canonicalize().unwrap();
    let real = base.join("real");
    let link = base.join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    (real, link)
}

#[test]
fn prints_pwd_by_default() {
    rpwd()
        .env("PWD", "/a/b/c")
        .assert()
        .success()
        .stdout("/a/b/c\n")
        .stderr("");
}

#[test]
fn logical_prints_pwd() {
    rpwd()
        .arg("-L")
        .env("PWD", "/a/b/c")
        .assert()
        .success()
        .stdout("/a/b/c\n");
}

#[test]
fn physical_ignores_pwd() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    rpwd()
        .arg("-P")
        .current_dir(&dir)
        .env("PWD", "/not/the/real/dir")
        .assert()
        .success()
        .stdout(format!("{}\n", dir.display()));
}

#[test]
fn logical_keeps_symlink_and_physical_resolves_it() {
    let (real, link) = real_dir_and_symlink("symlink_case");

    rpwd()
        .arg("-L")
        .current_dir(&link)
        .env("PWD", &link)
        .assert()
        .success()
        .stdout(format!("{}\n", link.display()));

    rpwd()
        .arg("-P")
        .current_dir(&link)
        .env("PWD", &link)
        .assert()
        .success()
        .stdout(format!("{}\n", real.display()));
}

#[test]
fn divide_adds_spaces_around_separators() {
    rpwd()
        .arg("-d")
        .env("PWD", "/a/b")
        .assert()
        .success()
        .stdout(" / a / b\n");
}

#[test]
fn stairs_puts_each_component_on_its_own_indented_line() {
    rpwd()
        .arg("-s")
        .env("PWD", "/a/b")
        .assert()
        .success()
        .stdout("/\n  a/\n    b\n");
}

#[test]
fn color_is_disabled_when_stdout_is_not_a_terminal() {
    rpwd()
        .arg("-c")
        .env("PWD", "/a/b")
        .assert()
        .success()
        .stdout("/a/b\n");
}

#[test]
fn color_is_applied_when_forced() {
    rpwd()
        .arg("-c")
        .env("PWD", "/a/b")
        .env("CLICOLOR_FORCE", "1")
        .assert()
        .success()
        .stdout(format!("{RED}/{RESET}{GREEN}a/{RESET}{YELLOW}b{RESET}\n"));
}

#[test]
fn all_display_options_combined() {
    rpwd()
        .arg("-dcs")
        .env("PWD", "/a/b")
        .env("CLICOLOR_FORCE", "1")
        .assert()
        .success()
        .stdout(format!(
            "{RED} / {RESET}\n  {GREEN}a / {RESET}\n    {YELLOW}b{RESET}\n"
        ));
}

#[test]
fn help_lists_all_options() {
    rpwd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage: rpwd"))
        .stdout(predicate::str::contains("--logical"))
        .stdout(predicate::str::contains("--physical"))
        .stdout(predicate::str::contains("--divide"))
        .stdout(predicate::str::contains("--color"))
        .stdout(predicate::str::contains("--stairs"));
}

#[test]
fn version_prints_package_version() {
    let expected = format!("rpwd {}\n", env!("CARGO_PKG_VERSION"));
    rpwd()
        .arg("--version")
        .assert()
        .success()
        .stdout(expected.clone());
    rpwd().arg("-V").assert().success().stdout(expected);
}

#[test]
fn unknown_option_fails_with_usage_error() {
    rpwd()
        .arg("--bogus")
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::contains("unexpected argument '--bogus'"));
}

#[test]
fn physical_works_without_pwd() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    rpwd()
        .arg("-P")
        .current_dir(&dir)
        .env_remove("PWD")
        .assert()
        .success()
        .stdout(format!("{}\n", dir.display()));
}

/// Documents current behavior: without `$PWD` the logical mode exits with 1
/// and prints nothing. Update this test if that behavior is changed.
#[test]
fn default_mode_fails_without_pwd() {
    rpwd()
        .env_remove("PWD")
        .assert()
        .code(1)
        .stdout("")
        .stderr("");
}
