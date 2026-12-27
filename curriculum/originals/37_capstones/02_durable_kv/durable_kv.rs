// durable_kv: Capstone: a store that survives crashes
//
// "Saved" is a promise: after the answer the data must be there, even if the
// power fails one millisecond later. Overwriting a file can't promise that. A
// crash in the middle leaves half old and half new data.
//
// So databases append. Every change is a record at the end of a log file, and
// old data is never touched. After a restart the store reads the log from the
// beginning and has everything again. A crash can only damage the last record,
// and a checksum shows whether that has happened.
//
//     | set a=1 | set b=2 | set a=3 | delete b | set c=     <- crash
//                                              ^ cut off here
//
// The log grows for ever, although most of it is outdated. So from time to time
// the store writes a new log with only the present data, and puts it into the
// place of the old one in a single step.
//
// The files:
//
//     record.rs       one record: to bytes and back
//     durable_kv.rs   the store: open, write, compact
//
// YOUR TASK: fill in every `todo!()`. Suggested order:
//
// 1. record.rs: `encode`, then `decode`.
// 2. `write` below, which `set` and `delete` use. Then `open`.
// 3. `compact`.
//
// About `sync_data`: `write_all` only hands the bytes to the operating system,
// which writes them to the disk some seconds later. `sync_data` waits until
// they are really there. No test can check this for you, so think of it.
//
// Check it:  cargo run -- check durable_kv
// Stuck?     cargo run -- hint durable_kv

pub mod record;

use record::{CorruptRecord, Record};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io;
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
        todo!(
            "open {:?} and forget {:?}",
            dir.join(LOG),
            dir.join(NEW_LOG)
        )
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
        todo!("delete {key}")
    }

    /// Appends the record to the log, waits until it is on the disk, and then
    /// changes `data`.
    fn write(&mut self, record: Record) -> Result<(), Error> {
        todo!(
            "append {record:?} to {:?} behind {} bytes",
            self.log,
            self.log_bytes
        )
    }

    /// Replaces the log with a new one that has one record for each present
    /// key. A crash at any moment leaves the old log or the new one, and both
    /// contain all the data.
    pub fn compact(&mut self) -> Result<(), Error> {
        todo!("compact {} keys in {:?}", self.data.len(), self.dir)
    }
}

/// Opens the log for appending. Creates it if it does not exist.
#[allow(dead_code)] // remove this line when you use it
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
#[allow(dead_code)] // remove this line when you use it
fn cut(dir: &Path, len: u64) -> io::Result<()> {
    let file = OpenOptions::new().write(true).open(dir.join(LOG))?;
    file.set_len(len)?;
    file.sync_all()
}

/// The name of a file is stored in its directory, which has to reach the disk
/// as well. Windows can't open directories like that and does it on its own.
#[allow(dead_code)] // remove this line when you use it
fn sync_dir(dir: &Path) -> io::Result<()> {
    if cfg!(unix) {
        File::open(dir)?.sync_all()
    } else {
        Ok(())
    }
}
