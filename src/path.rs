use std::env;
use std::io;
use std::path::PathBuf;

/// Returns the current directory split into components.
///
/// With `physical`, the directory is resolved by the OS (symlinks resolved).
/// Otherwise the logical path from `$PWD` is used, which is also the default (`-L`).
pub fn get_current_dir(physical: bool) -> Result<Vec<String>, io::Error> {
    let path_components = if physical {
        env::current_dir()?
    } else {
        PathBuf::from(env::var("PWD").map_err(io::Error::other)?)
    };

    Ok(path_components
        .iter()
        .map(|component| component.to_string_lossy().to_string())
        .collect())
}
