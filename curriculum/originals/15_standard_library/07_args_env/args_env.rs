// args_env: Settings from outside
//
// `std::env::args()` returns the words of the command line. The first one is
// the name of the program. `std::env::var("PORT")` reads an environment
// variable. It is an `Err` if the variable doesn't exist.
//
// Most programs use the same order. The command line wins over the environment,
// and the environment wins over the default.
//
// Environment variables belong to the whole process. Tests run at the same time
// and would disturb each other, and since edition 2024 `set_var` is `unsafe`,
// because other threads might be reading. So we don't let the parser ask for
// variables itself. It gets a function that looks them up:
//
//     Config::parse(std::env::args(), |name| std::env::var(name).ok())
//
// (Chapter 21 shows `clap`, which does all this for you. Knowing how it works
// helps when something goes wrong.)
//
// YOUR TASK: write `parse`. It understands these arguments:
//
//     --port 8080  or  --port=8080     else the variable PORT, else 3000
//     --verbose                        no value, no variable
//     anything without a leading `-`   the folder to serve, at most one,
//                                      else "."
//
// Check it:  cargo run -- check args_env
// Stuck?     cargo run -- hint args_env

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub port: u16,
    pub verbose: bool,
    pub folder: String,
}

impl Config {
    /// `args` starts with the name of the program. The error is a message for
    /// people. It names the argument or variable that is wrong.
    pub fn parse(
        args: impl IntoIterator<Item = String>,
        variable: impl Fn(&str) -> Option<String>,
    ) -> Result<Config, String> {
        let args: Vec<String> = args.into_iter().collect();
        todo!("read {args:?}, and PORT = {:?}", variable("PORT"))
    }
}
