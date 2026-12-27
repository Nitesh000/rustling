// own_reader: Your own Read and Write (one possible solution)

use std::io::{self, Read, Write};

/// Reads data that was masked like a WebSocket message: byte number `i` of the
/// whole stream was combined with `key[i % 4]` by the operator `^`. Doing the
/// same again gives the original byte.
pub struct Unmask<R> {
    inner: R,
    key: [u8; 4],
    /// How many bytes have been read so far.
    position: usize,
}

impl<R: Read> Unmask<R> {
    pub fn new(inner: R, key: [u8; 4]) -> Unmask<R> {
        Unmask { inner, key, position: 0 }
    }
}

impl<R: Read> Read for Unmask<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        // Only the first n bytes are new. The others belong to the caller.
        for byte in &mut buf[..n] {
            *byte ^= self.key[self.position % 4];
            self.position += 1; // continues in the next call
        }
        Ok(n)
    }
}

/// Passes everything on and adds up the bytes that `inner` accepted.
pub struct Checksum<W> {
    inner: W,
    sum: u64,
}

impl<W: Write> Checksum<W> {
    pub fn new(inner: W) -> Checksum<W> {
        Checksum { inner, sum: 0 }
    }

    pub fn sum(&self) -> u64 {
        self.sum
    }
}

impl<W: Write> Write for Checksum<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // First write, then count. The caller sends the rest again, so counting
        // all of `buf` here would count some bytes twice.
        let n = self.inner.write(buf)?;
        self.sum += buf[..n].iter().map(|&b| u64::from(b)).sum::<u64>();
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}
