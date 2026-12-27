// layered_config: Who has the last word?
//
// Programs get their settings from several places. The usual order, from the
// weakest to the strongest:
//
//     defaults  <  config file  <  environment variables  <  command line
//
// Each layer only contains what it wants to change. The crate `figment` stacks
// such layers. With `merge` the new layer wins, with `join` the old one wins:
//
//     Figment::new()
//         .merge(Serialized::defaults(Config::default()))
//         .merge(Toml::file("app.toml"))
//         .extract::<Config>()?
//
// YOUR TASK: operations reports three problems.
// - `SHOP_LOG_LEVEL=debug` has no effect if the file sets a log level too.
// - `SHOP_SERVER__PORT=9000` has no effect at all. Two underscores mean
//   "one level deeper" (one underscore is part of names like log_level).
// - Without `--port`, the program doesn't start any more.
// And they wish for something: if somebody names a file that doesn't exist, that
// must be an error, instead of a silent start with the defaults.
//
// Check it:  cargo run -- check layered_config
// Stuck?     cargo run -- hint layered_config

use std::path::Path;

use figment::Figment;
use figment::providers::{Env, Format, Serialized, Toml};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub log_level: String,
    pub server: Server,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Server {
    pub host: String,
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Config { log_level: "info".into(), server: Server { host: "127.0.0.1".into(), port: 8080 } }
    }
}

/// What the user typed on the command line. `None` means: not given.
#[derive(Debug, Default)]
pub struct Flags<'a> {
    pub config: Option<&'a Path>,
    pub port: Option<u16>,
}

// A figment::Error is big, but this runs only once.
#[allow(clippy::result_large_err)]
pub fn load(flags: &Flags) -> Result<Config, figment::Error> {
    let mut figment = Figment::new()
        .merge(Serialized::defaults(Config::default()))
        .merge(Env::prefixed("SHOP_"));
    if let Some(path) = flags.config {
        figment = figment.merge(Toml::file(path));
    }
    figment.merge(("server.port", flags.port)).extract()
}
