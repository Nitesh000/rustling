use std::io::{self, Read, Write};

use buffered_io::{total_points, write_scores};

/// Stands for a file. It counts requests and has room for `space` bytes.
struct Disk {
    content: Vec<u8>,
    space: usize,
    requests: usize,
}

impl Disk {
    fn with_space(space: usize) -> Disk {
        Disk { content: vec![], space, requests: 0 }
    }
}

impl Write for Disk {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.requests += 1;
        if self.content.len() + buf.len() > self.space {
            return Err(io::Error::other("the disk is full"));
        }
        self.content.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct CountingReader<'a> {
    content: &'a [u8],
    requests: usize,
}

impl Read for CountingReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.requests += 1;
        self.content.read(buf)
    }
}

fn scores(n: u32) -> Vec<(String, u32)> {
    (0..n).map(|i| (format!("player{i}"), i)).collect()
}

#[test]
fn writes_every_line() {
    let mut disk = Disk::with_space(1000);
    write_scores(&mut disk, &scores(2)).unwrap();
    assert_eq!(String::from_utf8(disk.content).unwrap(), "player0;0\nplayer1;1\n");
}

#[test]
fn writes_in_big_blocks() {
    let mut disk = Disk::with_space(usize::MAX);
    write_scores(&mut disk, &scores(5000)).unwrap();
    assert!(
        disk.requests <= 20,
        "{} requests for {} bytes. In blocks of 8 KiB, 20 would be plenty",
        disk.requests,
        disk.content.len(),
    );
}

#[test]
fn a_full_disk_is_reported() {
    let mut disk = Disk::with_space(10);
    let result = write_scores(&mut disk, &scores(3));
    assert!(
        result.is_err(),
        "the disk was full and the file is incomplete, but `write_scores` returned Ok",
    );
}

#[test]
fn adds_up_the_points() {
    let total = |text: &str| total_points(text.as_bytes()).unwrap();
    assert_eq!(total(""), 0);
    assert_eq!(total("ana;12\nben;30\n"), 42);
    assert_eq!(total("ana;12\r\nben;30"), 42, "the last line may have no line break");
    assert_eq!(total("name;points\n\nana;5\nben\n"), 5, "lines without a number are skipped");
}

#[test]
fn reads_in_big_blocks() {
    let text: String = (0..5000).map(|i| format!("player{i};1\n")).collect();
    let mut file = CountingReader { content: text.as_bytes(), requests: 0 };
    assert_eq!(total_points(&mut file).unwrap(), 5000);
    assert!(file.requests <= 20, "{} requests for {} bytes", file.requests, text.len());
}
