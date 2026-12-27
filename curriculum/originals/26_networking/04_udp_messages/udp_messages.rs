// udp_messages: Messages that may get lost
//
// UDP sends single packets, without a connection. It is fast, and DNS, games
// and video calls use it. But a packet can get lost, arrive twice, or arrive
// late. Whoever uses UDP has to deal with that:
//
// - No answer after a while? Send the question again.
// - Every question has a number, and the answer repeats it. An answer with
//   another number is a late one for an old question. Ignore it.
// - One `recv` gives one packet. What doesn't fit into the buffer is lost.
//
// In our protocol, a packet is a number (u32, big endian) and then the text.
//
// YOUR TASK: users report that `ask` sometimes returns the answer to an
// earlier question, that long answers are cut off, and that a single lost
// packet is an error. Repair it.
//
// Check it:  cargo run -- check udp_messages
// Stuck?     cargo run -- hint udp_messages

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

/// No packet of our protocol is longer.
pub const MAX_PACKET: usize = 1400;

pub struct Client {
    socket: UdpSocket,
    /// How often a question is sent before giving up.
    tries: u32,
    /// How long to wait for the answer after each sending.
    wait: Duration,
}

impl Client {
    pub fn new(server: SocketAddr, tries: u32, wait: Duration) -> io::Result<Client> {
        let socket = UdpSocket::bind("127.0.0.1:0")?;
        // Now `send` goes to the server, and packets from others are ignored.
        socket.connect(server)?;
        Ok(Client { socket, tries, wait })
    }

    /// Sends a question and returns the answer. It gives up with an error of
    /// the kind `TimedOut` after `tries` times `wait`, whatever arrives.
    pub fn ask(&mut self, question: &[u8]) -> io::Result<Vec<u8>> {
        let mut packet = 1_u32.to_be_bytes().to_vec();
        packet.extend_from_slice(question);
        self.socket.send(&packet)?;

        self.socket.set_read_timeout(Some(self.wait * self.tries))?;
        let mut buf = [0; 128];
        let n = self.socket.recv(&mut buf)?;
        Ok(buf[4..n].to_vec())
    }
}
