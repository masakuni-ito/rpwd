use clap::Parser;
use rpwd::{args::Args, format, path};
use std::io::{self, Write};
use std::process;

fn run() -> io::Result<()> {
    let args = Args::parse();

    let path_components = path::get_current_dir(args.physical)?;

    let path_components = format::add_separator(args.divide, path_components);

    let path_components = format::format_color(args.color, path_components);

    let path_components = format::format_stairs(args.stairs, path_components);

    // Unlike println!, a write error (e.g. a closed pipe) is returned instead of panicking.
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{}", path_components.join(""))?;
    stdout.flush()
}

fn main() {
    // POSIX: on error, nothing on stdout, a diagnostic on stderr and a non-zero exit status.
    if let Err(e) = run() {
        eprintln!("rpwd: {e}");
        process::exit(1);
    }
}
