// buffered_io: One trip instead of a thousand
//
// Each `read` or `write` on a file or a network connection is a request to the
// operating system. That is slow, no matter how few bytes it moves. A buffer
// collects many small pieces and makes one big request:
//
//     let mut out = BufWriter::new(file);    // writes in blocks of 8 KiB
//     let input = BufReader::new(file);      // reads in blocks of 8 KiB
//     for line in input.lines() { ... }      // BufRead gives you `lines`
//
// A `BufWriter` writes the rest when it is dropped. But a drop can't return an
// error, so problems with the last block disappear without a trace.
//
// YOUR TASK: both functions give the right answer, but they make a request for
// every little piece. Make them fast. The tests count the requests, and they
// check that a full disk doesn't stay a secret.
//
// Check it:  cargo run -- check buffered_io
// Stuck?     cargo run -- hint buffered_io

use std::io::{self, Read, Write};

/// Writes one line `name;points` for each player.
pub fn write_scores(mut out: impl Write, scores: &[(String, u32)]) -> io::Result<()> {
    for (name, points) in scores {
        writeln!(out, "{name};{points}")?;
    }
    Ok(())
}

/// Adds up the points in lines such as `ana;12`. Lines without a number after
/// the `;` are skipped.
pub fn total_points(input: impl Read) -> io::Result<u64> {
    let mut total = 0;
    let mut line = Vec::new();
    for byte in input.bytes() {
        let byte = byte?;
        if byte == b'\n' {
            total += points(&line);
            line.clear();
        } else {
            line.push(byte);
        }
    }
    Ok(total + points(&line))
}

fn points(line: &[u8]) -> u64 {
    let text = String::from_utf8_lossy(line);
    text.split_once(';').and_then(|(_, n)| n.trim().parse().ok()).unwrap_or(0)
}
