// clap_derive_args: Arguments from a struct (one possible solution)

use std::path::PathBuf;

use clap::{ArgAction, Parser};

/// Makes small versions of photos
#[derive(Debug, Parser)]
#[command(name = "thumbs", version)]
pub struct Cli {
    /// The photos
    #[arg(required = true)]
    pub files: Vec<PathBuf>,
    /// The folder for the results
    #[arg(short, long, value_name = "DIR", default_value = "thumbs")]
    pub out: PathBuf,
    /// The width of the results in pixels
    // `value_parser` also puts the allowed range into the error message.
    #[arg(short, long, value_name = "PIXELS", default_value_t = 320,
          value_parser = clap::value_parser!(u32).range(1..=4096))]
    pub width: u32,
    /// Say more
    #[arg(short, long, action = ArgAction::Count)]
    pub verbose: u8,
    /// Say nothing
    #[arg(short, long, conflicts_with = "verbose")]
    pub quiet: bool,
    /// The key for the upload service
    // The variable is the better way: other users of the machine can see the
    // arguments of a running program.
    #[arg(long, value_name = "KEY", env = "THUMBS_API_KEY", hide_env_values = true)]
    pub api_key: Option<String>,
}
