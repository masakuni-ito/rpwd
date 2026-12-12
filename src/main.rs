use clap::Parser;
use rpwd::{args::Args, format, path};
use std::io;
use std::process;

fn run() -> Result<(), io::Error> {
    let args = Args::parse();

    let path_components = path::get_current_dir(args.physical)?;

    let path_components = format::add_separator(args.divide, path_components);

    let path_components = format::format_color(args.color, path_components);

    let path_components = format::format_stairs(args.stairs, path_components);

    println!("{}", path_components.join(""));

    Ok(())
}

fn main() {
    if run().is_err() {
        process::exit(1);
    }
}
