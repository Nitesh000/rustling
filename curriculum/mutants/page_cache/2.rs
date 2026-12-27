// Using a page again doesn't make it younger: the page that came first leaves first

pub mod disk;

use std::collections::HashMap;
use std::io;

use disk::{MemDisk, Page, PageId};

struct Frame {
    page: Page,
    /// Changed, and not yet on the disk.
    dirty: bool,
    pins: u32,
    /// The time of the last use.
    used: u64,
}

pub struct PageCache {
    disk: MemDisk,
    capacity: usize,
    frames: HashMap<PageId, Frame>,
    /// Counts up with each use.
    clock: u64,
}

impl PageCache {
    /// A cache for at most `capacity` pages.
    pub fn new(disk: MemDisk, capacity: usize) -> PageCache {
        PageCache { disk, capacity, frames: HashMap::new(), clock: 0 }
    }

    pub fn read(&mut self, id: PageId) -> io::Result<&Page> {
        self.load(id).map(|frame| &frame.page)
    }

    /// Changes the page in memory.
    pub fn write(&mut self, id: PageId, page: Page) -> io::Result<()> {
        let frame = self.load(id)?;
        frame.page = page;
        frame.dirty = true;
        Ok(())
    }

    /// Loads the page and keeps it in memory until `unpin`.
    pub fn pin(&mut self, id: PageId) -> io::Result<()> {
        self.load(id)?.pins += 1;
        Ok(())
    }

    pub fn unpin(&mut self, id: PageId) {
        if let Some(frame) = self.frames.get_mut(&id) {
            frame.pins = frame.pins.saturating_sub(1);
        }
    }

    /// Writes all changes to the disk, sorted by page.
    pub fn flush(&mut self) -> io::Result<()> {
        let mut dirty: Vec<_> = self.frames.iter_mut().filter(|(_, f)| f.dirty).collect();
        dirty.sort_by_key(|(id, _)| **id);
        for (id, frame) in dirty {
            self.disk.write(*id, &frame.page)?;
            frame.dirty = false;
        }
        Ok(())
    }

    pub fn disk(&self) -> &MemDisk {
        &self.disk
    }

    pub fn disk_mut(&mut self) -> &mut MemDisk {
        &mut self.disk
    }

    fn load(&mut self, id: PageId) -> io::Result<&mut Frame> {
        self.clock += 1;
        if self.frames.contains_key(&id) {
            return Ok(self.frames.get_mut(&id).expect("checked above"));
        } else {
            self.make_room()?;
            let page = self.disk.read(id)?;
            self.frames.insert(id, Frame { page, dirty: false, pins: 0, used: 0 });
        }
        let frame = self.frames.get_mut(&id).expect("it was there or has just been inserted");
        frame.used = self.clock;
        Ok(frame)
    }

    /// Throws out the page that wasn't used for the longest time.
    fn make_room(&mut self) -> io::Result<()> {
        if self.frames.len() < self.capacity {
            return Ok(());
        }
        let oldest = self.frames.iter().filter(|(_, f)| f.pins == 0).min_by_key(|(_, f)| f.used);
        let Some((&id, frame)) = oldest else {
            return Err(io::Error::other("all pages are pinned"));
        };
        if frame.dirty {
            self.disk.write(id, &frame.page)?;
        }
        self.frames.remove(&id);
        Ok(())
    }
}
