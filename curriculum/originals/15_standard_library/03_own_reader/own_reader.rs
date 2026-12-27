// own_reader: Your own Read and Write
//
// Files, network connections and byte slices all implement `Read` or `Write`.
// If your type does too, it works with everything that accepts them. Often such
// a type wraps another one and changes the bytes on their way.
//
//     fn read(&mut self, buf: &mut [u8]) -> io::Result<usize>
//     fn write(&mut self, buf: &[u8]) -> io::Result<usize>
//
// Both return how many bytes were really moved. That may be FEWER than `buf`
// has room for. A network delivers what has arrived so far, and a disk takes
// what fits. Code that ignores the returned number works on your machine and
// fails in production.
//
// YOUR TASK: implement the two wrappers.
//
// Check it:  cargo run -- check own_reader
// Stuck?     cargo run -- hint own_reader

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
        // TODO
        let n = self.inner.read(buf)?;
        todo!("unmask with {:?} from position {}, n = {n}", self.key, self.position)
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
        // TODO
        let _ = &mut self.inner;
        todo!("pass on {} bytes", buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        // TODO
        todo!("flush")
    }
}
