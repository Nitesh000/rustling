// framing: Messages in a stream of bytes (one possible solution)

use std::io;

use bytes::{Buf, BufMut, Bytes, BytesMut};
use tokio_util::codec::{Decoder, Encoder};

pub const MAX_FRAME: usize = 64 * 1024;

const HEADER: usize = 4;

#[derive(Debug, Default)]
pub struct FrameCodec;

impl Decoder for FrameCodec {
    type Item = Bytes;
    type Error = io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> io::Result<Option<Bytes>> {
        // Only look at the length. `get_u32` would remove it, and the next
        // call would take the first bytes of the message for a length.
        let Some(header) = src.first_chunk::<HEADER>() else { return Ok(None) };
        let len = u32::from_be_bytes(*header) as usize;
        if len > MAX_FRAME {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("message of {len} bytes")));
        }
        if src.len() < HEADER + len {
            // Room for the whole message, so that it doesn't grow in steps.
            src.reserve(HEADER + len - src.len());
            return Ok(None);
        }
        src.advance(HEADER);
        Ok(Some(src.split_to(len).freeze())) // shares the memory, copies nothing
    }
}

impl Encoder<Bytes> for FrameCodec {
    type Error = io::Error;

    fn encode(&mut self, message: Bytes, dst: &mut BytesMut) -> io::Result<()> {
        // Check before writing: half a message would ruin the stream.
        if message.len() > MAX_FRAME {
            let text = format!("message of {} bytes", message.len());
            return Err(io::Error::new(io::ErrorKind::InvalidInput, text));
        }
        dst.reserve(HEADER + message.len());
        dst.put_u32(message.len() as u32); // big endian
        dst.put(message);
        Ok(())
    }
}
