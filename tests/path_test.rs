//! Unit tests for the textual `$PWD` check used by `-L` (`src/path.rs`).
//! Whether `$PWD` points to the current directory is covered by `tests/cli_test.rs`.

use rpwd::path::is_logical_pathname;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

fn ok(s: &str) -> bool {
    is_logical_pathname(OsStr::new(s))
}

#[test]
fn accepts_absolute_pathnames() {
    assert!(ok("/"));
    assert!(ok("/usr/bin"));
    assert!(ok("/usr/bin/"));
    assert!(ok("//usr//bin"));
}

#[test]
fn accepts_names_that_only_start_with_dots() {
    assert!(ok("/home/.config"));
    assert!(ok("/a/..b"));
    assert!(ok("/a/..."));
    assert!(ok("/a.b/c."));
}

#[test]
fn rejects_relative_and_empty() {
    assert!(!ok(""));
    assert!(!ok("a/b"));
    assert!(!ok("./a"));
    assert!(!ok("~/a"));
}

#[test]
fn rejects_dot_components() {
    assert!(!ok("/."));
    assert!(!ok("/a/."));
    assert!(!ok("/a/./b"));
    assert!(!ok("/a/./"));
}

#[test]
fn rejects_dot_dot_components() {
    assert!(!ok("/.."));
    assert!(!ok("/a/.."));
    assert!(!ok("/a/../b"));
    assert!(!ok("/a/../"));
}

#[test]
fn accepts_non_utf8_bytes() {
    assert!(is_logical_pathname(OsStr::from_bytes(b"/a/\xff")));
}
