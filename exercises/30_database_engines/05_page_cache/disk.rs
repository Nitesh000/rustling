//! Plays a disk. You don't change this file.

use std::collections::HashMap;
use std::io;

/// Real pages have 4096 bytes or more.
pub const PAGE_SIZE: usize = 16;

pub type PageId = u32;
pub type Page = [u8; PAGE_SIZE];

/// Pages that were never written are full of zeros.
#[derive(Debug, Default)]
pub struct MemDisk {
    pages: HashMap<PageId, Page>,
    /// The pages that were read, in order.
    pub reads: Vec<PageId>,
    /// The pages that were written, in order.
    pub writes: Vec<PageId>,
    /// Makes every write fail.
    pub broken: bool,
}

impl MemDisk {
    pub fn read(&mut self, id: PageId) -> io::Result<Page> {
        self.reads.push(id);
        Ok(self.pages.get(&id).copied().unwrap_or([0; PAGE_SIZE]))
    }

    pub fn write(&mut self, id: PageId, page: &Page) -> io::Result<()> {
        if self.broken {
            return Err(io::Error::other("the disk is broken"));
        }
        self.writes.push(id);
        self.pages.insert(id, *page);
        Ok(())
    }
}
