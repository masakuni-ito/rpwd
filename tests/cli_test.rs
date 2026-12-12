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

/// A short real directory that exists on both macOS and Linux and is not a symlink.
/// `-L` only uses `$PWD` when it is the current directory, so display tests run here.
const SHORT_DIR: &str = "/usr/bin";

/// A command with a predictable environment: color-related variables are cleared
/// so that results do not depend on the developer's shell or the CI runner.
fn rpwd() -> Command {
    let mut cmd = Command::new(cargo_bin!("rpwd"));
    cmd.env_remove("CLICOLOR_FORCE")
        .env_remove("CLICOLOR")
        .env_remove("NO_COLOR");
    cmd
}

/// `rpwd()` running in `SHORT_DIR` with a matching `$PWD`.
fn rpwd_in_short_dir() -> Command {
    let mut cmd = rpwd();
    cmd.current_dir(SHORT_DIR).env("PWD", SHORT_DIR);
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

fn line(path: &Path) -> String {
    format!("{}\n", path.display())
}

// --- -L / -P ---------------------------------------------------------------

#[test]
fn prints_pwd_by_default() {
    rpwd_in_short_dir()
        .assert()
        .success()
        .stdout(format!("{SHORT_DIR}\n"))
        .stderr("");
}

#[test]
fn logical_keeps_symlink_and_physical_resolves_it() {
    let (real, link) = real_dir_and_symlink("symlink_case");

    for args in [&[][..], &["-L"][..]] {
        rpwd()
            .args(args)
            .current_dir(&link)
            .env("PWD", &link)
            .assert()
            .success()
            .stdout(line(&link));
    }

    rpwd()
        .arg("-P")
        .current_dir(&link)
        .env("PWD", &link)
        .assert()
        .success()
        .stdout(line(&real));
}

/// POSIX: "If both -L and -P are specified, the last one shall apply."
#[test]
fn last_of_logical_and_physical_wins() {
    let (real, link) = real_dir_and_symlink("last_wins_case");

    rpwd()
        .args(["-L", "-P"])
        .current_dir(&link)
        .env("PWD", &link)
        .assert()
        .success()
        .stdout(line(&real));

    rpwd()
        .args(["-P", "-L"])
        .current_dir(&link)
        .env("PWD", &link)
        .assert()
        .success()
        .stdout(line(&link));
}

/// POSIX: if `$PWD` is not an absolute pathname of the current directory, or contains
/// `.` or `..` components, `-L` behaves as `-P`.
#[test]
fn logical_falls_back_to_physical_when_pwd_is_unusable() {
    let (real, link) = real_dir_and_symlink("fallback_case");
    let link_str = link.to_str().unwrap();

    let unusable = [
        "".to_string(),                // empty
        "real".to_string(),            // relative
        "/".to_string(),               // another directory
        "/does/not/exist".to_string(), // nonexistent
        format!("{link_str}/."),       // dot component
        format!("{link_str}/../link"), // dot-dot component
        format!("{}/./link", link.parent().unwrap().display()),
    ];

    for pwd in unusable {
        rpwd()
            .current_dir(&link)
            .env("PWD", &pwd)
            .assert()
            .success()
            .stdout(line(&real))
            .stderr("");
    }
}

#[test]
fn logical_falls_back_to_physical_without_pwd() {
    let (real, link) = real_dir_and_symlink("unset_case");

    rpwd()
        .current_dir(&link)
        .env_remove("PWD")
        .assert()
        .success()
        .stdout(line(&real))
        .stderr("");
}

#[test]
fn physical_ignores_pwd() {
    rpwd()
        .arg("-P")
        .current_dir(SHORT_DIR)
        .env("PWD", "/")
        .assert()
        .success()
        .stdout(format!("{SHORT_DIR}\n"));
}

// --- display options -------------------------------------------------------

#[test]
fn divide_adds_spaces_around_separators() {
    rpwd_in_short_dir()
        .arg("-d")
        .assert()
        .success()
        .stdout(" / usr / bin\n");
}

#[test]
fn stairs_puts_each_component_on_its_own_indented_line() {
    rpwd_in_short_dir()
        .arg("-s")
        .assert()
        .success()
        .stdout("/\n  usr/\n    bin\n");
}

#[test]
fn color_is_disabled_when_stdout_is_not_a_terminal() {
    rpwd_in_short_dir()
        .arg("-c")
        .assert()
        .success()
        .stdout(format!("{SHORT_DIR}\n"));
}

#[test]
fn color_is_applied_when_forced() {
    rpwd_in_short_dir()
        .arg("-c")
        .env("CLICOLOR_FORCE", "1")
        .assert()
        .success()
        .stdout(format!(
            "{RED}/{RESET}{GREEN}usr/{RESET}{YELLOW}bin{RESET}\n"
        ));
}

#[test]
fn all_display_options_combined() {
    rpwd_in_short_dir()
        .arg("-dcs")
        .env("CLICOLOR_FORCE", "1")
        .assert()
        .success()
        .stdout(format!(
            "{RED} / {RESET}\n  {GREEN}usr / {RESET}\n    {YELLOW}bin{RESET}\n"
        ));
}

#[test]
fn repeated_flags_are_accepted() {
    rpwd_in_short_dir()
        .args(["-d", "-d"])
        .assert()
        .success()
        .stdout(" / usr / bin\n");
}

// --- help, version, errors -------------------------------------------------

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
