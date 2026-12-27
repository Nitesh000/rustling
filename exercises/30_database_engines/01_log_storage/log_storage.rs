// log_storage: The simplest fast database
//
// Changing data in the middle of a file is slow and dangerous. This store,
// which works like Bitcask, only ever adds to the end. The file is a log of
// all changes, and the newest record for a key counts:
//
//     length of key (u32) | length of value (u32) | key | value
//
// Numbers are little endian. To remove a key, a record without a value is
// added, a tombstone. Its value length is the special number `TOMBSTONE`.
//
// An index in memory says where the current value of each key is, so a read
// needs only one access to the disk. When the store opens, it reads the log
// once from start to end and builds the index again.
//
// Old values stay in the file until `compact` writes a new file with only the
// current ones, and renames it over the old one. Renaming replaces a file in
// one step. After a crash there is either the old file or the new one.
//
// YOUR TASK: write the five functions. You can assume that the log has no
// broken records: the next exercise is about them.
//
// Check it:  cargo run -- check log_storage
// Stuck?     cargo run -- hint log_storage

use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

pub const TOMBSTONE: u32 = u32::MAX;

/// Where a value is in the file.
#[derive(Debug, Clone, Copy)]
struct Place {
    start: u64,
    len: u32,
}

pub struct LogStore {
    path: PathBuf,
    file: File,
    index: HashMap<String, Place>,
    /// The length of the file. The next record starts here.
    end: u64,
}

impl LogStore {
    /// Opens the store, or creates an empty one.
    pub fn open(path: &Path) -> io::Result<LogStore> {
        let file = File::options().read(true).write(true).create(true).truncate(false).open(path)?;
        let store = LogStore { path: path.to_path_buf(), file, index: HashMap::new(), end: 0 };
        todo!("read {:?} with {} keys from {}", store.file, store.index.len(), store.end)
    }

    pub fn set(&mut self, key: &str, value: &[u8]) -> io::Result<()> {
        todo!("add a record for {key} with {} bytes", value.len())
    }

    pub fn get(&mut self, key: &str) -> io::Result<Option<Vec<u8>>> {
        todo!("read the value of {key} at {:?}", self.index.get(key).map(|p| (p.start, p.len)))
    }

    /// Returns whether the key existed. If not, the file doesn't grow.
    pub fn remove(&mut self, key: &str) -> io::Result<bool> {
        todo!("add a tombstone for {key}")
    }

    /// Writes only the current values to a new file and replaces the old one.
    pub fn compact(&mut self) -> io::Result<()> {
        todo!("replace {}", self.path.display())
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
}
