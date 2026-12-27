// anyhow_context: Errors that help at 3 am
//
// "No such file or directory (os error 2)". Which file? `?` alone passes on an
// error without saying what the program was doing. With the `anyhow` crate,
// an application can collect any kind of error and add that information:
//
//     let text = fs::read_to_string(path)
//         .with_context(|| format!("can't read {}", path.display()))?;
//
//     bail!("no users");                 // return an error right now
//     ensure!(n > 0, "n must be > 0");   // the same, if the condition is false
//
// `{err}` prints the newest message only. `{err:#}` prints the whole chain:
// "can't read a.txt: No such file or directory (os error 2)".
//
// YOUR TASK: this code works, but its errors are useless. Give them context.
// The chains should read like this:
//
//     can't load the settings from /etc/app.conf: No such file ...
//     can't load the settings from /etc/app.conf: line 3: port: invalid digit ...
//     can't load the settings from /etc/app.conf: line 2: expected `key = value`
//     can't load the settings from /etc/app.conf: line 1: unknown key `prot`
//     can't load the settings from /etc/app.conf: workers must be at least 1
//     can't load the settings from /etc/app.conf: port is missing
//
// Check it:  cargo run -- check anyhow_context
// Stuck?     cargo run -- hint anyhow_context

use std::fs;
use std::path::Path;

use anyhow::{Result, anyhow};

#[derive(Debug, PartialEq)]
pub struct Settings {
    pub port: u16,
    pub workers: usize,
}

pub fn load(path: &Path) -> Result<Settings> {
    let text = fs::read_to_string(path)?;
    parse(&text)
}

/// Reads lines like `port = 8080`. `workers` is optional, with 4 as default.
fn parse(text: &str) -> Result<Settings> {
    let mut port = None;
    let mut workers = 4;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (key, value) = line.split_once('=').ok_or(anyhow!("bad line"))?;
        match key.trim() {
            "port" => port = Some(value.trim().parse()?),
            "workers" => workers = value.trim().parse()?,
            _ => return Err(anyhow!("bad key")),
        }
    }
    Ok(Settings { port: port.ok_or(anyhow!("bad file"))?, workers })
}
