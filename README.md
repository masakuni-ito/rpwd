# rpwd

A Rust-based pwd alternative with advanced display options.

## Supported platforms

macOS and Linux. Windows is not supported.

## Installation

```bash
brew tap masakuni-ito/rpwd
brew install rpwd
```

From Source

To build and install this utility, ensure you have [Rust](https://www.rust-lang.org/) installed, then run:

```bash
git clone https://github.com/masakuni-ito/rpwd.git
cd rpwd
cargo install --path .
```

## options

| Option         | Description                                       |
|----------------|---------------------------------------------------|
| `-L, --logical` | Display the logical current working directory (default). |
| `-P, --physical` | Display the physical current working directory. |
| `-d, --divide`  | Divide path components with spaces.              |
| `-c, --color`   | Display the path with colored components.        |
| `-s, --stairs`  | Display the path in staircase format.            |
| `-h, --help`    | Print help.                                      |
| `-V, --version` | Print version.                                   |

`-L` and `-P` follow POSIX `pwd`:

- `-L` prints `$PWD` if it is an absolute path of the current directory without `.` or `..` components. Otherwise it behaves as `-P`.
- `-P` prints the path with all symbolic links resolved.
- If both are given, the last one applies.
- On error, nothing is written to stdout, a message is written to stderr and the exit status is 1.

## License

MIT
