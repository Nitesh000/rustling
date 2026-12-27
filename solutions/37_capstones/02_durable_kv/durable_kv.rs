// durable_kv: Capstone: a store that survives crashes (one possible solution)

pub mod record;

use record::{CorruptRecord, Decoded, Record, decode, encode};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    /// There is a damaged record at this position of the log, and good data
    /// may follow. A human has to decide, for example to take a backup.
    Corrupt {
        offset: u64,
    },
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

pub struct Store {
    dir: PathBuf,
    /// Opened for appending.
    log: File,
    data: BTreeMap<String, Vec<u8>>,
    log_bytes: u64,
}

/// The log inside of the directory of the store.
pub const LOG: &str = "store.log";
/// The new log while `compact` is writing it.
pub const NEW_LOG: &str = "store.new";

impl Store {
    /// Opens the store in this directory, and creates both if necessary.
    ///
    /// - A `NEW_LOG` is the rest of a compaction that crashed. Delete it.
    /// - Then read all records of the log. If the last one is incomplete, or if
    ///   its payload is damaged and it ends exactly with the file, then it was
    ///   never finished: cut it off, so that new records follow good ones.
    /// - Any other damage is `Error::Corrupt`, and the file stays as it is.
    pub fn open(dir: &Path) -> Result<Store, Error> {
        fs::create_dir_all(dir)?;
        match fs::remove_file(dir.join(NEW_LOG)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        let log = open_log(dir)?;
        let bytes = fs::read(dir.join(LOG))?;
        let mut data = BTreeMap::new();
        let mut pos = 0;
        while pos < bytes.len() {
            let offset = pos as u64;
            match decode(&bytes[pos..]) {
                Ok(Decoded::Record { record, size }) => {
                    apply(&mut data, record);
                    pos += size;
                }
                Ok(Decoded::Incomplete) => break,
                // The disk may write the pieces of one record in any order.
                // So the last one can have its full length and still be broken.
                Err(CorruptRecord::Payload { size }) if pos + size == bytes.len() => break,
                Err(_) => return Err(Error::Corrupt { offset }),
            }
        }
        if pos < bytes.len() {
            cut(dir, pos as u64)?;
        }
        Ok(Store {
            dir: dir.to_path_buf(),
            log,
            data,
            log_bytes: pos as u64,
        })
    }

    pub fn get(&self, key: &str) -> Option<&[u8]> {
        self.data.get(key).map(Vec::as_slice)
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.data.keys().map(String::as_str)
    }

    /// Size of the log file.
    pub fn log_bytes(&self) -> u64 {
        self.log_bytes
    }

    /// When this returns `Ok`, the value is safe on the disk.
    pub fn set(&mut self, key: &str, value: &[u8]) -> Result<(), Error> {
        self.write(Record::Set {
            key: key.to_string(),
            value: value.to_vec(),
        })
    }

    /// Returns whether the key existed. If not, nothing is written.
    pub fn delete(&mut self, key: &str) -> Result<bool, Error> {
        if !self.data.contains_key(key) {
            return Ok(false);
        }
        self.write(Record::Delete {
            key: key.to_string(),
        })?;
        Ok(true)
    }

    /// Appends the record to the log, waits until it is on the disk, and then
    /// changes `data`.
    fn write(&mut self, record: Record) -> Result<(), Error> {
        let bytes = encode(&record);
        // One call for the whole record, and the file is in append mode.
        let written = self
            .log
            .write_all(&bytes)
            .and_then(|()| self.log.sync_data());
        if let Err(e) = written {
            // Half a record may be in the file (a full disk, for example). The
            // next one must not come behind it.
            let _ = cut(&self.dir, self.log_bytes);
            return Err(e.into());
        }
        self.log_bytes += bytes.len() as u64;
        apply(&mut self.data, record);
        Ok(())
    }

    /// Replaces the log with a new one that has one record for each present
    /// key. A crash at any moment leaves the old log or the new one, and both
    /// contain all the data.
    pub fn compact(&mut self) -> Result<(), Error> {
        let (path, new_path) = (self.dir.join(LOG), self.dir.join(NEW_LOG));
        let mut bytes = Vec::new();
        for (key, value) in &self.data {
            bytes.extend(encode(&Record::Set {
                key: key.clone(),
                value: value.clone(),
            }));
        }
        let mut new = File::create(&new_path)?;
        new.write_all(&bytes)?;
        // Before the rename! Otherwise the new name could be on the disk
        // earlier than the content, and a crash would leave an empty log.
        new.sync_all()?;

        // Windows replaces a file only if nobody has it open, so our handle of
        // the old log goes first. Opening it again is right in both cases:
        // whichever file has the name now is the log.
        self.log = new;
        let renamed = fs::rename(&new_path, &path);
        self.log = open_log(&self.dir)?;
        renamed?;
        sync_dir(&self.dir)?;
        self.log_bytes = bytes.len() as u64;
        Ok(())
    }
}

/// Opens the log for appending. Creates it if it does not exist.
fn open_log(dir: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(dir.join(LOG))?;
    sync_dir(dir)?;
    Ok(file)
}

/// Shortens the log to `len` bytes. It opens the file once more, because on
/// Windows a file that is open for appending can't be shortened.
fn cut(dir: &Path, len: u64) -> io::Result<()> {
    let file = OpenOptions::new().write(true).open(dir.join(LOG))?;
    file.set_len(len)?;
    file.sync_all()
}

/// The name of a file is stored in its directory, which has to reach the disk
/// as well. Windows can't open directories like that and does it on its own.
fn sync_dir(dir: &Path) -> io::Result<()> {
    if cfg!(unix) {
        File::open(dir)?.sync_all()
    } else {
        Ok(())
    }
}

fn apply(data: &mut BTreeMap<String, Vec<u8>>, record: Record) {
    match record {
        Record::Set { key, value } => {
            data.insert(key, value);
        }
        Record::Delete { key } => {
            data.remove(&key);
        }
    }
}
