// clap_derive_args: Arguments from a struct
//
// With `clap` you describe the command line as a struct, and you get parsing,
// error messages and `--help` for free:
//
//     #[derive(Parser)]
//     struct Cli {
//         /// The file to read              (this comment becomes the help text)
//         input: PathBuf,                // a required argument: `tool a.txt`
//         #[arg(short, long)]
//         output: Option<PathBuf>,       // `-o b.txt` or `--output b.txt`
//         #[arg(long, default_value_t = 3)]
//         retries: u32,                  // `--retries 5`, or 3
//     }
//
// Let clap refuse bad values. Then the rest of your program never sees them,
// and the user gets a message that names the option.
//
// YOUR TASK: `thumbs` makes small versions of photos. Add the attributes, so
// that it works like this:
//
//     thumbs a.jpg b.jpg              one or more files, but not zero
//     -o, --out <DIR>                 default: thumbs
//     -w, --width <PIXELS>            1 to 4096, default: 320
//     -v, --verbose                   may be repeated: -vv gives 2
//     -q, --quiet                     not together with --verbose
//     --api-key <KEY>                 or from the variable THUMBS_API_KEY.
//                                     The help must not show the key itself.
//
// Check it:  cargo run -- check clap_derive_args
// Stuck?     cargo run -- hint clap_derive_args

use std::path::PathBuf;

use clap::Parser;

/// Makes small versions of photos
#[derive(Debug, Parser)]
#[command(name = "thumbs", version)]
pub struct Cli {
    /// The photos
    pub files: Vec<PathBuf>,
    /// The folder for the results
    pub out: PathBuf,
    /// The width of the results in pixels
    pub width: u32,
    /// Say more
    pub verbose: u8,
    /// Say nothing
    pub quiet: bool,
    /// The key for the upload service
    pub api_key: Option<String>,
}
