use std::io::{self, Read, Write};

use own_reader::{Checksum, Unmask};

const KEY: [u8; 4] = [1, 20, 77, 200];

fn mask(text: &str) -> Vec<u8> {
    text.bytes().enumerate().map(|(i, b)| b ^ KEY[i % 4]).collect()
}

/// Like a slow network: delivers at most three bytes at a time.
struct Slow<'a>(&'a [u8]);

impl Read for Slow<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min(3);
        self.0.read(&mut buf[..n])
    }
}

/// Takes at most five bytes at a time and remembers whether it was flushed.
#[derive(Default)]
struct SmallSteps {
    received: Vec<u8>,
    flushed: bool,
}

impl Write for SmallSteps {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = buf.len().min(5);
        self.received.extend_from_slice(&buf[..n]);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flushed = true;
        Ok(())
    }
}

#[test]
fn unmasks_a_text() {
    let data = mask("Hello, Ferris!");
    let mut text = String::new();
    Unmask::new(&data[..], KEY).read_to_string(&mut text).unwrap();
    assert_eq!(text, "Hello, Ferris!");
}

#[test]
fn unmasks_text_that_arrives_in_pieces() {
    let data = mask("Hello, Ferris! How are you?");
    let mut text = Vec::new();
    Unmask::new(Slow(&data), KEY).read_to_end(&mut text).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&text),
        "Hello, Ferris! How are you?",
        "the key has to continue where the previous piece ended",
    );
}

#[test]
fn read_only_touches_the_bytes_that_arrived() {
    let data = mask("abc");
    let mut buf = [9; 8];
    let n = Unmask::new(Slow(&data), KEY).read(&mut buf).unwrap();
    assert_eq!(n, 3, "`read` returns how many bytes arrived");
    assert_eq!(buf, [b'a', b'b', b'c', 9, 9, 9, 9, 9], "the rest of the buffer is not yours");
}

#[test]
fn the_end_is_reported_as_zero() {
    let mut reader = Unmask::new(&[][..], KEY);
    assert_eq!(reader.read(&mut [0; 4]).unwrap(), 0);
}

#[test]
fn checksum_passes_everything_on() {
    let mut target = SmallSteps::default();
    let mut writer = Checksum::new(&mut target);
    // `write_all` calls `write` again until everything has been accepted.
    writer.write_all(&[1; 12]).unwrap();
    assert_eq!(writer.sum(), 12, "count a byte only when `inner` has accepted it");
    writer.flush().unwrap();
    assert_eq!(target.received, [1; 12]);
    assert!(target.flushed, "`flush` has to reach the inner writer, or data gets stuck there");
}

#[test]
fn checksum_returns_what_was_accepted() {
    let mut writer = Checksum::new(SmallSteps::default());
    assert_eq!(writer.write(&[2; 8]).unwrap(), 5, "the inner writer took only 5 of 8 bytes");
    assert_eq!(writer.sum(), 10);
}
