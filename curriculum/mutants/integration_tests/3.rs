// The last item can never be taken

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// The stock of a shop, kept in a text file with one `name=count` per line.
pub struct Stock {
    file: PathBuf,
    items: BTreeMap<String, u32>,
}

impl Stock {
    /// Opens a stock. A file that doesn't exist yet is an empty stock.
    pub fn open(file: &Path) -> io::Result<Stock> {
        let text = match fs::read_to_string(file) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
            other => other?,
        };
        let items = text.lines().filter_map(parse_line).collect();
        Ok(Stock { file: file.to_path_buf(), items })
    }

    pub fn count(&self, name: &str) -> u32 {
        self.items.get(name).copied().unwrap_or(0)
    }

    /// Adds items and saves the file.
    pub fn add(&mut self, name: &str, count: u32) -> io::Result<()> {
        *self.items.entry(name.to_string()).or_default() += count;
        self.save()
    }

    /// Takes items out and saves the file. Returns false, and changes nothing,
    /// if there aren't enough.
    pub fn take(&mut self, name: &str, count: u32) -> io::Result<bool> {
        let Some(left) = self.count(name).checked_sub(count) else {
            return Ok(false);
        };
        if left == 0 {
            return Ok(false);
        }
        self.items.insert(name.to_string(), left);
        self.save()?;
        Ok(true)
    }

    fn save(&self) -> io::Result<()> {
        let lines: Vec<String> = self.items.iter().map(|(name, n)| format!("{name}={n}\n")).collect();
        fs::write(&self.file, lines.concat())
    }
}

/// The count comes after the last `=`, because a name may contain one too.
fn parse_line(line: &str) -> Option<(String, u32)> {
    let (name, count) = line.rsplit_once('=')?;
    Some((name.to_string(), count.parse().ok()?))
}
