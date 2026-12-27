// subcommands: One tool, many verbs
//
// `git commit`, `cargo build`: big tools have subcommands. In clap a subcommand
// is a variant of an enum, and its options are the fields. So a wrong mix, like
// an option of `restore` given to `list`, can't even be stored.
//
//     #[derive(Parser)]
//     struct Cli {
//         #[command(subcommand)]
//         command: Command,
//     }
//
//     #[derive(Subcommand)]
//     enum Command {
//         /// Upload a file
//         Push { file: PathBuf, #[arg(long)] force: bool },
//     }
//
// A choice between a few words is an enum with `#[derive(ValueEnum)]`.
//
// YOUR TASK: turn these types into the command line of a backup tool, and write
// `parse`. Don't change the names or types of the fields.
//
//     backup create photos --compress zstd --exclude tmp --exclude cache
//     backup restore photos --to /home/ada
//     backup list
//     backup server add home 10.0.0.5
//     backup server remove home
//
// `--compress` is none, gzip or zstd, with gzip as default. `restore` needs a
// `--to`. The option `--store <DIR>` (default: ./backups) works for all
// commands, before AND after the verb.
//
// Check it:  cargo run -- check subcommands
// Stuck?     cargo run -- hint subcommands

use std::net::IpAddr;
use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub struct Cli {
    pub store: PathBuf,
    pub command: Command,
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Create { name: String, compress: Compression, exclude: Vec<String> },
    Restore { name: String, to: PathBuf },
    List,
    Server(ServerCommand),
}

#[derive(Debug, PartialEq)]
pub enum ServerCommand {
    Add { name: String, address: IpAddr },
    Remove { name: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Compression {
    None,
    Gzip,
    Zstd,
}

/// `args` are the words behind the name of the program.
pub fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
    // TODO: `Cli::try_parse_from` wants the name of the program first.
    todo!("parse {args:?}")
}
