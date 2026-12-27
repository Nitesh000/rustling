// framing: Messages in a stream of bytes
//
// TCP doesn't know where a message ends, so the protocol has to say it. The
// usual way is a length in front: 4 bytes with the size of the message (big
// endian), and then the message.
//
//     00 00 00 05  h  e  l  l  o
//
// tokio_util has a trait for this. `Decoder::decode` gets a buffer with all
// bytes that have arrived so far. It returns `Ok(Some(message))` and removes
// its bytes from the buffer, or `Ok(None)` if it needs more. `Framed` calls
// it, reads from the network, and gives you a stream of messages.
//
// The length comes from a stranger. If it says 4 GB, don't wait for them.
//
// YOUR TASK: write `decode` and `encode`. Messages longer than `MAX_FRAME` are
// an error of the kind `InvalidData` when reading, and `InvalidInput` when
// writing.
//
// Check it:  cargo run -- check framing
// Stuck?     cargo run -- hint framing

use std::io;

use bytes::{Bytes, BytesMut};
use tokio_util::codec::{Decoder, Encoder};

pub const MAX_FRAME: usize = 64 * 1024;

#[derive(Debug, Default)]
pub struct FrameCodec;

impl Decoder for FrameCodec {
    type Item = Bytes;
    type Error = io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> io::Result<Option<Bytes>> {
        todo!("find a message in {src:?}")
    }
}

impl Encoder<Bytes> for FrameCodec {
    type Error = io::Error;

    fn encode(&mut self, message: Bytes, dst: &mut BytesMut) -> io::Result<()> {
        let _ = dst;
        todo!("append {message:?} with its length")
    }
}
