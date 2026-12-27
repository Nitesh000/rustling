// udp_messages: Messages that may get lost (one possible solution)

use std::io::{self, ErrorKind};
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

/// No packet of our protocol is longer.
pub const MAX_PACKET: usize = 1400;

pub struct Client {
    socket: UdpSocket,
    /// How often a question is sent before giving up.
    tries: u32,
    /// How long to wait for the answer after each sending.
    wait: Duration,
    /// The number of the next question. A protocol for the open internet uses
    /// random numbers, so that attackers can't guess them.
    next: u32,
}

impl Client {
    pub fn new(server: SocketAddr, tries: u32, wait: Duration) -> io::Result<Client> {
        let socket = UdpSocket::bind("127.0.0.1:0")?;
        // Now `send` goes to the server, and packets from others are ignored.
        socket.connect(server)?;
        Ok(Client { socket, tries, wait, next: 0 })
    }

    /// Sends a question and returns the answer. It gives up with an error of
    /// the kind `TimedOut` after `tries` times `wait`, whatever arrives.
    pub fn ask(&mut self, question: &[u8]) -> io::Result<Vec<u8>> {
        self.next = self.next.wrapping_add(1);
        let number = self.next.to_be_bytes();
        let packet = [&number, question].concat();

        for _ in 0..self.tries {
            // The same number each time: an answer to any of the copies is fine.
            self.socket.send(&packet)?;
            if let Some(answer) = self.receive(number)? {
                return Ok(answer);
            }
        }
        Err(ErrorKind::TimedOut.into())
    }

    /// Waits for the answer with this number, but not longer than `wait`.
    fn receive(&self, number: [u8; 4]) -> io::Result<Option<Vec<u8>>> {
        // A deadline, because a timeout per `recv` would start again with
        // every wrong packet.
        let deadline = Instant::now() + self.wait;
        let mut buf = [0; MAX_PACKET];
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None); // and a timeout of zero isn't allowed
            }
            self.socket.set_read_timeout(Some(left))?;
            match self.socket.recv(&mut buf) {
                // Packets that are too short are also not for us.
                Ok(n) => match buf[..n].split_first_chunk() {
                    Some((got, answer)) if *got == number => return Ok(Some(answer.to_vec())),
                    _ => {}
                },
                // The kind of a timeout depends on the operating system.
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }
}
