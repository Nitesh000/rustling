// cancel_safety: Half a message (one possible solution)

use std::io::{self, ErrorKind};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::time::{Instant, interval_at};

/// Longer frames are an attack or a mistake.
pub const MAX_FRAME: usize = 1024;

/// How many bytes hold the length.
const HEADER: usize = 4;

pub struct FrameReader<R> {
    reader: R,
    /// Bytes that arrived, but were not returned yet. They live here and not in a
    /// local variable of `next`, so they survive when `next` is cancelled.
    buffer: Vec<u8>,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(reader: R) -> Self {
        Self { reader, buffer: Vec::new() }
    }

    /// Returns the next message, or `None` at the end of the connection.
    ///
    /// Cancel safe: the only `.await` is `read_buf`, which is cancel safe itself,
    /// and between two of them everything is in `self`.
    pub async fn next(&mut self) -> io::Result<Option<String>> {
        loop {
            if let Some(message) = self.take_frame()? {
                return Ok(Some(message));
            }
            if self.reader.read_buf(&mut self.buffer).await? == 0 {
                return if self.buffer.is_empty() {
                    Ok(None)
                } else {
                    Err(ErrorKind::UnexpectedEof.into())
                };
            }
        }
    }

    /// Takes one frame out of the buffer, if it is complete. Not async, so nobody
    /// can interrupt it.
    fn take_frame(&mut self) -> io::Result<Option<String>> {
        let Some((header, rest)) = self.buffer.split_first_chunk::<HEADER>() else {
            return Ok(None);
        };
        let length = u32::from_be_bytes(*header) as usize;
        // Check this before waiting for the rest, which may never come.
        if length > MAX_FRAME {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("{length} bytes in a frame"),
            ));
        }
        let Some(text) = rest.get(..length) else { return Ok(None) };
        let text = String::from_utf8(text.to_vec())
            .map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;
        self.buffer.drain(..HEADER + length);
        Ok(Some(text))
    }
}

/// Reads all messages. Also counts the heartbeats, one after every `heartbeat`.
pub async fn receive(
    reader: impl AsyncRead + Unpin,
    heartbeat: Duration,
) -> io::Result<(Vec<String>, usize)> {
    let mut frames = FrameReader::new(reader);
    let mut beat = interval_at(Instant::now() + heartbeat, heartbeat);
    let (mut messages, mut beats) = (Vec::new(), 0);
    loop {
        tokio::select! {
            message = frames.next() => match message? {
                Some(message) => messages.push(message),
                None => return Ok((messages, beats)),
            },
            _ = beat.tick() => beats += 1,
        }
    }
}
