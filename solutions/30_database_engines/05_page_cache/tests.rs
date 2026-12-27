// page_cache: Test the heart of a database (one possible solution)

use page_cache::PageCache;
use page_cache::disk::{MemDisk, PAGE_SIZE};

/// A page full of `n`.
fn page(n: u8) -> [u8; PAGE_SIZE] {
    [n; PAGE_SIZE]
}

fn cache(capacity: usize) -> PageCache {
    PageCache::new(MemDisk::default(), capacity)
}

#[test]
fn a_second_read_comes_from_memory() {
    let mut c = cache(2);
    c.read(1).unwrap();
    c.read(2).unwrap();
    c.read(1).unwrap();
    assert_eq!(c.disk().reads, [1, 2]);
}

#[test]
fn a_dirty_page_is_saved_before_it_leaves() {
    let mut c = cache(1);
    c.write(1, page(7)).unwrap();
    assert_eq!(c.disk().writes, [], "not yet");
    c.read(2).unwrap();
    assert_eq!(c.read(1).unwrap(), &page(7), "the change must survive outside of the cache");
}

#[test]
fn changing_a_page_that_is_already_cached_makes_it_dirty() {
    // The way to `write` matters: here the page was read first.
    let mut c = cache(1);
    c.read(1).unwrap();
    c.write(1, page(7)).unwrap();
    c.read(2).unwrap();
    assert_eq!(c.read(1).unwrap(), &page(7));
}

#[test]
fn a_clean_page_leaves_without_a_write() {
    let mut c = cache(1);
    c.read(1).unwrap();
    c.read(2).unwrap();
    assert_eq!(c.disk().writes, []);
}

#[test]
fn the_capacity_is_exact() {
    let mut c = cache(2);
    for id in [1, 2, 3, 2, 1] {
        c.read(id).unwrap();
    }
    // 3 pushed out 1, but not 2.
    assert_eq!(c.disk().reads, [1, 2, 3, 1]);
}

#[test]
fn reading_counts_as_use() {
    let mut c = cache(2);
    for id in [1, 2, 1, 3, 1] {
        c.read(id).unwrap();
    }
    assert_eq!(c.disk().reads, [1, 2, 3], "2 was older than 1 when 3 came");
}

#[test]
fn writing_counts_as_use() {
    let mut c = cache(2);
    c.read(1).unwrap();
    c.read(2).unwrap();
    c.write(1, page(7)).unwrap();
    c.read(3).unwrap();
    c.read(1).unwrap();
    assert_eq!(c.disk().reads, [1, 2, 3]);
}

#[test]
fn a_pinned_page_stays_until_the_last_unpin() {
    let mut c = cache(1);
    c.pin(1).unwrap();
    c.pin(1).unwrap();
    assert!(c.read(2).is_err(), "there is no page that may leave");
    c.unpin(1);
    assert!(c.read(2).is_err(), "one pin is left");
    c.unpin(1);
    c.read(2).unwrap();
}

#[test]
fn flush_writes_every_change_once() {
    let mut c = cache(3);
    c.write(2, page(2)).unwrap();
    c.write(1, page(1)).unwrap();
    c.read(3).unwrap();
    c.flush().unwrap();
    assert_eq!(c.disk().writes, [1, 2]);
    c.flush().unwrap();
    assert_eq!(c.disk().writes, [1, 2], "nothing has changed since the last flush");
}

#[test]
fn a_disk_error_loses_nothing() {
    let mut c = cache(1);
    c.write(1, page(7)).unwrap();
    c.disk_mut().broken = true;
    assert!(c.read(2).is_err());
    assert!(c.flush().is_err());
    // After the repair, the change must still be there and still be dirty.
    c.disk_mut().broken = false;
    c.read(2).unwrap();
    assert_eq!(c.read(1).unwrap(), &page(7));
}
