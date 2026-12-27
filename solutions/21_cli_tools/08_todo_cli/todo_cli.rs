// todo_cli: A tool that you would use (one possible solution)

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

/// Remembers what you have to do
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// The file with the list
    #[arg(long, global = true, env = "TODO_FILE", default_value = "todo.json")]
    file: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add an item
    Add {
        #[arg(required = true)]
        text: Vec<String>,
    },
    /// Show the open items
    List {
        /// Show the finished items too
        #[arg(long)]
        all: bool,
        /// Print JSON for other programs
        #[arg(long)]
        json: bool,
    },
    /// Mark an item as done
    Done { id: u32 },
    /// Remove an item
    Remove { id: u32 },
}

#[derive(Serialize, Deserialize)]
struct Item {
    id: u32,
    text: String,
    done: bool,
}

/// The content of the file. `last_id` is stored, because the highest id of the
/// items gets smaller when the newest one is removed.
#[derive(Default, Serialize, Deserialize)]
struct Todo {
    last_id: u32,
    items: Vec<Item>,
}

impl Todo {
    fn load(path: &Path) -> Result<Todo> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            // Only THIS error means "empty list". With any other one we would
            // overwrite a list that exists.
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Todo::default()),
            Err(e) => return Err(e).with_context(|| format!("can't read {}", path.display())),
        };
        serde_json::from_str(&text).with_context(|| format!("{} is broken", path.display()))
    }

    fn save(&self, path: &Path) -> Result<()> {
        let write = || -> Result<()> {
            // A rename only works inside of one disk, so the new file must be
            // in the same folder. The parent of "todo.json" is "".
            let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
            let mut file = NamedTempFile::new_in(folder)?;
            serde_json::to_writer_pretty(&mut file, self)?;
            file.flush()?;
            file.as_file().sync_all()?;
            file.persist(path)?;
            Ok(())
        };
        write().with_context(|| format!("can't write {}", path.display()))
    }

    fn position(&self, id: u32) -> Result<usize> {
        self.items.iter().position(|i| i.id == id).with_context(|| format!("there is no item {id}"))
    }
}

// An `Err` from main is printed to stderr, and the exit code is 1.
fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut todo = Todo::load(&cli.file)?;
    let report = match cli.command {
        Command::List { all, json } => {
            let items: Vec<&Item> = todo.items.iter().filter(|i| all || !i.done).collect();
            if json {
                println!("{}", serde_json::to_string(&items)?);
            } else {
                for i in items {
                    println!("{} [{}] {}", i.id, if i.done { 'x' } else { ' ' }, i.text);
                }
            }
            return Ok(()); // nothing to save
        }
        Command::Add { text } => {
            todo.last_id += 1;
            let item = Item { id: todo.last_id, text: text.join(" "), done: false };
            let report = format!("added {}: {}", item.id, item.text);
            todo.items.push(item);
            report
        }
        Command::Done { id } => {
            let index = todo.position(id)?;
            todo.items[index].done = true;
            format!("done {id}: {}", todo.items[index].text)
        }
        Command::Remove { id } => {
            let index = todo.position(id)?;
            format!("removed {id}: {}", todo.items.remove(index).text)
        }
    };
    // First save, then report. "added" must not be a lie.
    todo.save(&cli.file)?;
    println!("{report}");
    Ok(())
}
