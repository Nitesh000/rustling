use std::io::ErrorKind;
use std::net::{SocketAddr, UdpSocket};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use udp_messages::{Client, MAX_PACKET};

const LONG: Duration = Duration::from_secs(5);
const SHORT: Duration = Duration::from_millis(60);

/// Starts a server. `answer` gets the count of packets so far (from 1), the
/// number and the text, and returns the packets to send back. The receiver
/// yields every packet that arrived.
fn server(
    mut answer: impl FnMut(usize, &[u8], &[u8]) -> Vec<Vec<u8>> + Send + 'static,
) -> (SocketAddr, Receiver<Vec<u8>>) {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = socket.local_addr().unwrap();
    let (tx, rx) = channel();
    thread::spawn(move || {
        let mut buf = [0; 2000];
        for count in 1.. {
            let Ok((n, from)) = socket.recv_from(&mut buf) else { return };
            let _ = tx.send(buf[..n].to_vec());
            for packet in answer(count, &buf[..4], &buf[4..n]) {
                let _ = socket.send_to(&packet, from);
            }
        }
    });
    (addr, rx)
}

fn packet(number: &[u8], text: &[u8]) -> Vec<u8> {
    [number, text].concat()
}

#[test]
fn a_question_gets_its_answer() {
    let (addr, _) = server(|_, id, q| vec![packet(id, &q.to_ascii_uppercase())]);
    let mut client = Client::new(addr, 3, LONG).unwrap();
    assert_eq!(client.ask(b"one").unwrap(), b"ONE");
    assert_eq!(client.ask(b"two").unwrap(), b"TWO");
}

#[test]
fn long_answers_are_complete() {
    let (addr, _) = server(|_, id, _| vec![packet(id, &[7; MAX_PACKET - 4])]);
    let answer = Client::new(addr, 3, LONG).unwrap().ask(b"?").unwrap();
    assert_eq!(answer.len(), MAX_PACKET - 4, "the end of the packet didn't fit into the buffer");
}

#[test]
fn a_lost_packet_is_sent_again() {
    let (addr, got) = server(|count, id, q| if count < 3 { vec![] } else { vec![packet(id, q)] });
    let mut client = Client::new(addr, 20, SHORT).unwrap();
    assert_eq!(client.ask(b"hi").expect("the first two packets get lost, so send it again"), b"hi");
    let sent: Vec<_> = got.try_iter().take(3).collect();
    assert_eq!(sent[0], sent[1], "it is the same question, so it keeps its number");
    assert_eq!(sent[1], sent[2]);
}

#[test]
fn a_late_answer_belongs_to_its_own_question() {
    // Every answer arrives twice. The second copy waits for the next question.
    let (addr, _) = server(|_, id, q| vec![packet(id, q), packet(id, q)]);
    let mut client = Client::new(addr, 3, LONG).unwrap();
    for q in [b"a", b"b", b"c"] {
        let answer = client.ask(q).unwrap();
        assert_eq!(answer, q, "this is the answer to an earlier question");
    }
}

#[test]
fn broken_packets_are_ignored() {
    let (addr, _) = server(|_, id, q| vec![vec![], vec![1, 2], packet(&[9; 4], b"no"), packet(id, q)]);
    assert_eq!(Client::new(addr, 3, LONG).unwrap().ask(b"hi").unwrap(), b"hi");
}

#[test]
fn an_empty_answer_is_an_answer() {
    let (addr, _) = server(|_, id, _| vec![packet(id, b"")]);
    assert_eq!(Client::new(addr, 3, LONG).unwrap().ask(b"hi").unwrap(), b"");
}

#[test]
fn gives_up_in_the_end() {
    let (addr, got) = server(|_, _, _| vec![]);
    let e = Client::new(addr, 3, SHORT).unwrap().ask(b"hi").unwrap_err();
    assert_eq!(e.kind(), ErrorKind::TimedOut);
    // The server may still be reading the last one.
    let sent = (0..3).filter(|_| got.recv_timeout(LONG).is_ok()).count();
    assert_eq!(sent, 3, "tries = 3 means that the question is sent three times");
    assert!(got.recv_timeout(SHORT).is_err(), "a fourth packet was sent");
}

#[test]
fn wrong_packets_do_not_buy_more_time() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let addr = socket.local_addr().unwrap();
    let (stop, stopped) = channel::<()>();
    let noise = thread::spawn(move || {
        let mut buf = [0; 100];
        let (_, from) = socket.recv_from(&mut buf).unwrap();
        let start = Instant::now();
        while stopped.try_recv().is_err() && start.elapsed() < LONG {
            let _ = socket.send_to(&[255; 8], from);
            thread::sleep(Duration::from_millis(5));
        }
    });
    let start = Instant::now();
    let r = Client::new(addr, 2, SHORT).unwrap().ask(b"hi");
    let took = start.elapsed();
    let _ = stop.send(());
    noise.join().unwrap();
    assert!(r.is_err(), "none of the packets had the right number, but we got {r:?}");
    assert!(took < Duration::from_secs(3), "it should give up after 0.12 s, but it took {took:?}");
}
