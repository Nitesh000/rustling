// anyhow_context: Errors that help at 3 am (one possible solution)

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};

#[derive(Debug, PartialEq)]
pub struct Settings {
    pub port: u16,
    pub workers: usize,
}

pub fn load(path: &Path) -> Result<Settings> {
    // One context for reading and parsing: only this function knows the path.
    // `with_context` takes a closure, so the text is only built on an error.
    fs::read_to_string(path)
        .map_err(anyhow::Error::from)
        .and_then(|text| parse(&text))
        .with_context(|| format!("can't load the settings from {}", path.display()))
}

/// Reads lines like `port = 8080`. `workers` is optional, with 4 as default.
fn parse(text: &str) -> Result<Settings> {
    let mut port = None;
    let mut workers = 4;
    // Number the lines before the empty ones are filtered out.
    for (i, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        parse_line(line, &mut port, &mut workers).with_context(|| format!("line {}", i + 1))?;
    }
    ensure!(workers > 0, "workers must be at least 1");
    // `context` works for Option too.
    Ok(Settings { port: port.context("port is missing")?, workers })
}

/// A function of its own, so that all its errors get the line number in one
/// place.
fn parse_line(line: &str, port: &mut Option<u16>, workers: &mut usize) -> Result<()> {
    let (key, value) = line.split_once('=').context("expected `key = value`")?;
    match key.trim() {
        "port" => *port = Some(value.trim().parse().context("port")?),
        "workers" => *workers = value.trim().parse().context("workers")?,
        other => bail!("unknown key `{other}`"),
    }
    Ok(())
}
