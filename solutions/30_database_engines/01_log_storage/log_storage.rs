// log_storage: The simplest fast database (one possible solution)

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, BufReader, ErrorKind, Read, Seek, SeekFrom, Write};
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
        let file_len = file.metadata()?.len();
        let mut index = HashMap::new();
        let mut end = 0;

        let mut input = BufReader::new(&file);
        while end < file_len {
            let (mut key_len, mut value_len) = ([0; 4], [0; 4]);
            input.read_exact(&mut key_len)?;
            input.read_exact(&mut value_len)?;
            let (key_len, value_len) = (u32::from_le_bytes(key_len), u32::from_le_bytes(value_len));

            let mut key = vec![0; key_len as usize];
            input.read_exact(&mut key)?;
            let key = String::from_utf8(key).map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;

            let start = end + 8 + u64::from(key_len);
            if value_len == TOMBSTONE {
                index.remove(&key);
                end = start;
            } else {
                // Skip the value. Only its place is needed.
                input.seek_relative(i64::from(value_len))?;
                index.insert(key, Place { start, len: value_len });
                end = start + u64::from(value_len);
            }
        }
        Ok(LogStore { path: path.to_path_buf(), file, index, end })
    }

    /// Adds a record and returns where its value starts.
    fn append(&mut self, key: &str, value_len: u32, value: &[u8]) -> io::Result<u64> {
        let key_len = u32::try_from(key.len()).map_err(|e| io::Error::new(ErrorKind::InvalidInput, e))?;
        let record = [&key_len.to_le_bytes(), &value_len.to_le_bytes(), key.as_bytes(), value].concat();
        // `get` moves the position in the file, so go back to the end.
        self.file.seek(SeekFrom::Start(self.end))?;
        self.file.write_all(&record)?;
        self.end += record.len() as u64;
        Ok(self.end - value.len() as u64)
    }

    pub fn set(&mut self, key: &str, value: &[u8]) -> io::Result<()> {
        let len = u32::try_from(value.len()).ok().filter(|&n| n != TOMBSTONE);
        let len = len.ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "the value is too long"))?;
        let start = self.append(key, len, value)?;
        self.index.insert(key.to_string(), Place { start, len });
        Ok(())
    }

    pub fn get(&mut self, key: &str) -> io::Result<Option<Vec<u8>>> {
        let Some(&Place { start, len }) = self.index.get(key) else { return Ok(None) };
        self.file.seek(SeekFrom::Start(start))?;
        let mut value = vec![0; len as usize];
        self.file.read_exact(&mut value)?;
        Ok(Some(value))
    }

    /// Returns whether the key existed. If not, the file doesn't grow.
    pub fn remove(&mut self, key: &str) -> io::Result<bool> {
        if !self.index.contains_key(key) {
            return Ok(false);
        }
        // First the log, then the index. If writing fails, the key is still there.
        self.append(key, TOMBSTONE, &[])?;
        self.index.remove(key);
        Ok(true)
    }

    /// Writes only the current values to a new file and replaces the old one.
    pub fn compact(&mut self) -> io::Result<()> {
        let new_path = self.path.with_extension("compact");
        // A crash may have left such a file behind. It is worthless.
        match fs::remove_file(&new_path) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        let mut new = LogStore::open(&new_path)?;
        let keys: Vec<String> = self.index.keys().cloned().collect();
        for key in keys {
            if let Some(value) = self.get(&key)? {
                new.set(&key, &value)?;
            }
        }
        // The new data has to be on the disk before the name points to it.
        new.file.sync_all()?;
        fs::rename(&new_path, &self.path)?;
        // `new.file` is the same file under its new name.
        new.path = self.path.clone();
        *self = new;
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
}
