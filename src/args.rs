use clap::Parser;

#[derive(Parser)]
#[command(version)]
// Like POSIX getopt-based utilities, repeating a flag is allowed (e.g. `-d -d`).
#[command(args_override_self = true)]
pub struct Args {
    // `-L` and `-P` override each other: the last one given applies (POSIX).
    #[arg(
        short = 'L',
        long,
        overrides_with = "physical",
        help = "Display the logical current working directory (default)"
    )]
    pub logical: bool,

    #[arg(
        short = 'P',
        long,
        overrides_with = "logical",
        help = "Display the physical current working directory"
    )]
    pub physical: bool,

    #[arg(short, long, help = "Divide path components with spaces")]
    pub divide: bool,

    #[arg(short, long, help = "Display the path with colored components")]
    pub color: bool,

    #[arg(short, long, help = "Display the path in stairs format")]
    pub stairs: bool,
}
