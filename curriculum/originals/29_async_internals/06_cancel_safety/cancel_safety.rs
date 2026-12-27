// cancel_safety: Half a message
//
// When one arm of `tokio::select!` wins, the futures of the other arms are
// dropped, wherever they are at that moment. What they had in local variables is
// gone. A function that survives this without losing data is called "cancel
// safe". The documentation of tokio has a section about it for each method:
//
//   - `read` and `read_buf` are cancel safe: no result, no bytes taken.
//   - `read_exact` and `read_u32` are not. They may have taken half of the bytes.
//
// Our protocol sends messages as frames: 4 bytes with the length of the text (big
// endian), then the text in UTF-8. `receive` reads frames, and counts heartbeats
// at the same time. In the office it works. Over a slow connection we get garbage,
// or errors about frames of 1.7 billion bytes.
//
// YOUR TASK: make `FrameReader::next` cancel safe. You may add fields. Two rules:
//   - If the connection ends between two frames, return `Ok(None)`.
//   - If it ends inside a frame, return an error with `ErrorKind::UnexpectedEof`.
//
// Check it:  cargo run -- check cancel_safety
// Stuck?     cargo run -- hint cancel_safety

use std::io::{self, ErrorKind};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::time::{Instant, interval_at};

/// Longer frames are an attack or a mistake.
pub const MAX_FRAME: usize = 1024;

pub struct FrameReader<R> {
    reader: R,
}

impl<R: AsyncRead + Unpin> FrameReader<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }

    /// Returns the next message, or `None` at the end of the connection.
    pub async fn next(&mut self) -> io::Result<Option<String>> {
        let length = match self.reader.read_u32().await {
            Ok(length) => length as usize,
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e),
        };
        if length > MAX_FRAME {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("{length} bytes in a frame"),
            ));
        }
        let mut text = vec![0; length];
        self.reader.read_exact(&mut text).await?;
        String::from_utf8(text).map(Some).map_err(|e| io::Error::new(ErrorKind::InvalidData, e))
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
