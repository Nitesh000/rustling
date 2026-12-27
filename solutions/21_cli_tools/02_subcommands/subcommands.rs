// subcommands: One tool, many verbs (one possible solution)

use std::net::IpAddr;
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

/// Keeps your files safe
#[derive(Debug, PartialEq, Parser)]
#[command(name = "backup")]
pub struct Cli {
    /// The folder with all backups
    // Without `global` the option would only be allowed in front of the verb.
    #[arg(long, global = true, value_name = "DIR", default_value = "./backups")]
    pub store: PathBuf,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, PartialEq, Subcommand)]
pub enum Command {
    /// Make a new backup
    Create {
        name: String,
        #[arg(long, value_enum, default_value_t = Compression::Gzip)]
        compress: Compression,
        /// Leave out files with this name (can be repeated)
        #[arg(long, value_name = "NAME")]
        exclude: Vec<String>,
    },
    /// Copy the files of a backup back
    Restore {
        name: String,
        // Not an Option and no default: so it is required, although it has a
        // name. A wrong guess here would overwrite files.
        #[arg(long, value_name = "DIR")]
        to: PathBuf,
    },
    /// Show all backups
    List,
    /// Manage the servers
    #[command(subcommand)]
    Server(ServerCommand),
}

#[derive(Debug, PartialEq, Subcommand)]
pub enum ServerCommand {
    /// Add a server
    Add { name: String, address: IpAddr },
    /// Forget a server
    Remove { name: String },
}

#[derive(Debug, Clone, Copy, PartialEq, ValueEnum)]
pub enum Compression {
    None,
    Gzip,
    Zstd,
}

/// `args` are the words behind the name of the program.
pub fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(std::iter::once(&"backup").chain(args))
}
