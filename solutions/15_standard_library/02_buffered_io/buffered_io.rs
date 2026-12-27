// buffered_io: One trip instead of a thousand (one possible solution)

use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};

/// Writes one line `name;points` for each player.
pub fn write_scores(out: impl Write, scores: &[(String, u32)]) -> io::Result<()> {
    let mut out = BufWriter::new(out);
    for (name, points) in scores {
        writeln!(out, "{name};{points}")?;
    }
    // Without this line the last block is written by `drop`, which has to
    // ignore errors.
    out.flush()
}

/// Adds up the points in lines such as `ana;12`. Lines without a number after
/// the `;` are skipped.
pub fn total_points(input: impl Read) -> io::Result<u64> {
    let mut total = 0;
    for line in BufReader::new(input).lines() {
        total += points(&line?);
    }
    Ok(total)
}

fn points(line: &str) -> u64 {
    line.split_once(';').and_then(|(_, n)| n.trim().parse().ok()).unwrap_or(0)
}
