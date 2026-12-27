// layered_config: Who has the last word? (one possible solution)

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
    // From weak to strong. The code reads in the same order as the manual.
    let mut figment = Figment::new().merge(Serialized::defaults(Config::default()));
    if let Some(path) = flags.config {
        // By default a missing file counts as an empty one. That is right for a
        // file that we look for ourselves, but wrong for one the user names.
        if !path.is_file() {
            return Err(format!("the config file {} doesn't exist", path.display()).into());
        }
        figment = figment.merge(Toml::file(path));
    }
    figment = figment.merge(Env::prefixed("SHOP_").split("__"));
    // A `None` in a layer is a value like any other, and would overwrite the
    // port with "nothing". A layer must leave out what wasn't given.
    if let Some(port) = flags.port {
        figment = figment.merge(("server.port", port));
    }
    figment.extract()
}
