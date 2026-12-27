// write_ahead_log: Surviving a power failure (one possible solution)

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

const HEADER: usize = 8;

pub struct Wal {
    file: File,
}

fn checksum(size: [u8; 4], data: &[u8]) -> u32 {
    let mut h = crc32fast::Hasher::new();
    h.update(&size);
    h.update(data);
    h.finalize()
}

/// Returns the data of the first record, or `None` if it isn't valid.
fn first_record(input: &[u8]) -> Option<&[u8]> {
    let (size, rest) = input.split_first_chunk::<4>()?;
    let (sum, rest) = rest.split_first_chunk::<4>()?;
    // A broken length can be any number. `get` returns None if it points
    // behind the end. Allocating that many bytes first could use 4 GB.
    let data = rest.get(..u32::from_le_bytes(*size) as usize)?;
    (checksum(*size, data) == u32::from_le_bytes(*sum)).then_some(data)
}

impl Wal {
    /// Opens or creates the log. Returns it with the data of all valid records.
    pub fn open(path: &Path) -> io::Result<(Wal, Vec<Vec<u8>>)> {
        let mut file = File::options().read(true).write(true).create(true).truncate(false).open(path)?;
        // Databases keep this file short, so reading it all at once is fine.
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;

        let mut records = Vec::new();
        let mut pos = 0;
        while let Some(data) = first_record(&bytes[pos..]) {
            pos += HEADER + data.len();
            records.push(data.to_vec());
        }
        if pos < bytes.len() {
            file.set_len(pos as u64)?;
            file.sync_data()?;
        }
        // `set_len` doesn't move the position. Writing at the old one would
        // leave a hole full of zeros.
        file.seek(SeekFrom::Start(pos as u64))?;
        Ok((Wal { file }, records))
    }

    /// Adds a record. When this returns `Ok`, the record survives a crash.
    pub fn append(&mut self, data: &[u8]) -> io::Result<()> {
        let size = u32::try_from(data.len()).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        let size = size.to_le_bytes();
        let record = [&size, &checksum(size, data).to_le_bytes(), data].concat();
        self.file.write_all(&record)?;
        // Without this, the data may still be in the memory of the operating
        // system when the power fails.
        self.file.sync_data()
    }
}
