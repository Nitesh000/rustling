// write_ahead_log: Surviving a power failure
//
// Before a database changes its data, it writes the change to a log. After a
// crash it reads the log and does the changes again. PostgreSQL, SQLite and
// nearly all others work like this.
//
// But the crash can also hit the log itself. The last record may be cut off.
// Or the file already has its new length, but the disk still holds zeros or
// old rubbish there. So each record has a checksum:
//
//     length (u32) | checksum (u32) | data          (little endian)
//
// The checksum is the CRC-32 of the 4 length bytes and the data together. Why
// the length too? The CRC-32 of nothing is 0. Without it, 8 zero bytes would
// be a valid, empty record.
//
//     let mut h = crc32fast::Hasher::new();
//     h.update(part_one);  h.update(part_two);
//     h.finalize()                                  // u32
//
// Reading stops at the first record that isn't valid. It and everything after
// it was never confirmed, so it is cut off (`set_len`). Otherwise new records
// would stand behind the rubbish, and the next start would never reach them.
//
// YOUR TASK: this version has no checksums, and it doesn't start after a
// crash. Change `append` and `open`.
//
// Check it:  cargo run -- check write_ahead_log
// Stuck?     cargo run -- hint write_ahead_log

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

pub struct Wal {
    file: File,
}

impl Wal {
    /// Opens or creates the log. Returns it with the data of all valid records.
    pub fn open(path: &Path) -> io::Result<(Wal, Vec<Vec<u8>>)> {
        let mut file = File::options().read(true).write(true).create(true).truncate(false).open(path)?;
        let len = file.metadata()?.len();
        let mut records = Vec::new();
        let mut pos = 0;
        while pos < len {
            let mut size = [0; 4];
            file.read_exact(&mut size)?;
            let mut data = vec![0; u32::from_le_bytes(size) as usize];
            file.read_exact(&mut data)?;
            pos += 4 + data.len() as u64;
            records.push(data);
        }
        Ok((Wal { file }, records))
    }

    /// Adds a record. When this returns `Ok`, the record survives a crash.
    pub fn append(&mut self, data: &[u8]) -> io::Result<()> {
        let size = u32::try_from(data.len()).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        self.file.write_all(&size.to_le_bytes())?;
        self.file.write_all(data)?;
        self.file.sync_data()
    }
}
