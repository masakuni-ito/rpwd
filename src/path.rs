use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// Returns the current directory split into components.
///
/// With `physical` (`-P`), the directory is resolved by the OS (no symlinks).
/// Otherwise (`-L`, the default) `$PWD` is used when it is valid; see [`logical_current_dir`].
pub fn get_current_dir(physical: bool) -> io::Result<Vec<String>> {
    let path = if physical {
        env::current_dir()?
    } else {
        logical_current_dir()?
    };

    Ok(path
        .iter()
        .map(|component| component.to_string_lossy().into_owned())
        .collect())
}

/// `pwd -L` as specified by POSIX.1-2024: use `$PWD` if it is an absolute pathname
/// of the current directory without `.` or `..` components. Otherwise behave as `-P`.
fn logical_current_dir() -> io::Result<PathBuf> {
    match env::var_os("PWD") {
        Some(pwd) if is_logical_pathname(&pwd) && refers_to_current_dir(Path::new(&pwd)) => {
            Ok(PathBuf::from(pwd))
        }
        _ => env::current_dir(),
    }
}

/// Checks the textual part of the `-L` rule: the value is absolute and has no
/// `.` or `..` components. Whether it points to the current directory is checked separately.
///
/// This works on raw bytes because `Path::components` silently drops `.` components.
pub fn is_logical_pathname(pwd: &OsStr) -> bool {
    let bytes = pwd.as_bytes();
    bytes.first() == Some(&b'/')
        && bytes
            .split(|&b| b == b'/')
            .all(|component| component != b"." && component != b"..")
}

/// True if `path` and `.` are the same directory (same device and inode).
fn refers_to_current_dir(path: &Path) -> bool {
    match (fs::metadata(path), fs::metadata(".")) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}
