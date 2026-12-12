//! Unit tests for command-line argument parsing (`src/args.rs`).

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};
use rpwd::args::Args;

fn parse(args: &[&str]) -> Args {
    let argv = std::iter::once("rpwd").chain(args.iter().copied());
    match Args::try_parse_from(argv) {
        Ok(parsed) => parsed,
        Err(e) => panic!("failed to parse {args:?}: {e}"),
    }
}

fn parse_err(args: &[&str]) -> ErrorKind {
    let argv = std::iter::once("rpwd").chain(args.iter().copied());
    match Args::try_parse_from(argv) {
        Ok(_) => panic!("expected {args:?} to be rejected"),
        Err(e) => e.kind(),
    }
}

/// (logical, physical, divide, color, stairs)
fn flags(a: &Args) -> (bool, bool, bool, bool, bool) {
    (a.logical, a.physical, a.divide, a.color, a.stairs)
}

#[test]
fn verify_cli_definition() {
    Args::command().debug_assert();
}

#[test]
fn no_flags_by_default() {
    assert_eq!(flags(&parse(&[])), (false, false, false, false, false));
}

#[test]
fn short_flags() {
    assert_eq!(flags(&parse(&["-L"])), (true, false, false, false, false));
    assert_eq!(flags(&parse(&["-P"])), (false, true, false, false, false));
    assert_eq!(flags(&parse(&["-d"])), (false, false, true, false, false));
    assert_eq!(flags(&parse(&["-c"])), (false, false, false, true, false));
    assert_eq!(flags(&parse(&["-s"])), (false, false, false, false, true));
}

#[test]
fn long_flags() {
    assert_eq!(
        flags(&parse(&["--logical"])),
        (true, false, false, false, false)
    );
    assert_eq!(
        flags(&parse(&["--physical"])),
        (false, true, false, false, false)
    );
    assert_eq!(
        flags(&parse(&["--divide"])),
        (false, false, true, false, false)
    );
    assert_eq!(
        flags(&parse(&["--color"])),
        (false, false, false, true, false)
    );
    assert_eq!(
        flags(&parse(&["--stairs"])),
        (false, false, false, false, true)
    );
}

#[test]
fn combined_short_flags() {
    assert_eq!(flags(&parse(&["-dcs"])), (false, false, true, true, true));
}

/// POSIX: "If both -L and -P are specified, the last one shall apply."
#[test]
fn last_of_logical_and_physical_wins() {
    assert_eq!(
        flags(&parse(&["-L", "-P"])),
        (false, true, false, false, false)
    );
    assert_eq!(
        flags(&parse(&["-P", "-L"])),
        (true, false, false, false, false)
    );
    assert_eq!(flags(&parse(&["-LPL"])), (true, false, false, false, false));
    assert_eq!(
        flags(&parse(&["--physical", "--logical", "--physical"])),
        (false, true, false, false, false)
    );
}

#[test]
fn repeated_flags_are_accepted() {
    assert_eq!(
        flags(&parse(&["-d", "-d", "-L", "-L"])),
        (true, false, true, false, false)
    );
    assert_eq!(flags(&parse(&["-ss"])), (false, false, false, false, true));
}

#[test]
fn rejects_unknown_option() {
    assert_eq!(parse_err(&["-x"]), ErrorKind::UnknownArgument);
    assert_eq!(parse_err(&["--bogus"]), ErrorKind::UnknownArgument);
}

#[test]
fn rejects_positional_argument() {
    assert_eq!(parse_err(&["extra"]), ErrorKind::UnknownArgument);
}

#[test]
fn help_flag_requests_help() {
    assert_eq!(parse_err(&["-h"]), ErrorKind::DisplayHelp);
    assert_eq!(parse_err(&["--help"]), ErrorKind::DisplayHelp);
}

#[test]
fn version_flag_requests_version() {
    assert_eq!(parse_err(&["-V"]), ErrorKind::DisplayVersion);
    assert_eq!(parse_err(&["--version"]), ErrorKind::DisplayVersion);
}
