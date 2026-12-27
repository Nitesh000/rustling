// page_cache: Test the heart of a database
//
// A database reads and writes its file in pages of a fixed size. The page
// cache keeps some of them in memory. Mistakes here are the worst kind: they
// lose data, and somebody notices weeks later.
//
// - `write` changes only the page in memory. The page is now "dirty". It goes
//   to the disk when it has to leave the cache, or with `flush`.
// - If the cache is full, the page that wasn't used for the longest time
//   leaves. Reading and writing both count as use.
// - A pinned page may not leave, because somebody is working with it. Two
//   pins need two unpins.
// - If the disk reports an error, no data may be lost.
//
// `MemDisk` in disk.rs plays the disk. It remembers what was read and written,
// and `broken = true` makes every write fail.
//
// YOUR TASK: page_cache.rs is correct. Write tests that pass on it and fail on
// every version with a bug. Read page_cache.rs and disk.rs first.
//
// Check it:  cargo run -- check page_cache
// Stuck?     cargo run -- hint page_cache

use page_cache::disk::{MemDisk, PAGE_SIZE};
use page_cache::PageCache;

/// A page full of `n`.
fn page(n: u8) -> [u8; PAGE_SIZE] {
    [n; PAGE_SIZE]
}

#[test]
fn a_second_read_comes_from_memory() {
    let mut cache = PageCache::new(MemDisk::default(), 2);
    cache.read(1).unwrap();
    cache.read(1).unwrap();
    assert_eq!(cache.disk().reads, [1]);
}

#[test]
fn a_written_page_can_be_read() {
    let mut cache = PageCache::new(MemDisk::default(), 2);
    cache.write(1, page(7)).unwrap();
    assert_eq!(cache.read(1).unwrap(), &page(7));
}

// TODO: more tests
