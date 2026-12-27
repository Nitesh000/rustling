// own_iterator: Your type in a for loop (one possible solution)

/// The waiting times between attempts to reach a server, in milliseconds. They
/// double every time, so that a server in trouble is left in peace. But they
/// never get longer than `max`, and after `retries` times it is over.
pub struct Backoff {
    delay: u64,
    max: u64,
    retries: u32,
}

impl Backoff {
    pub fn new(first: u64, max: u64, retries: u32) -> Backoff {
        Backoff { delay: first, max, retries }
    }
}

impl Iterator for Backoff {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        // `checked_sub` is None at zero, and `?` makes that the end.
        self.retries = self.retries.checked_sub(1)?;
        let delay = self.delay.min(self.max);
        // Without `saturating_mul`, long retries would overflow one day.
        self.delay = delay.saturating_mul(2);
        Some(delay)
    }
}

pub struct Playlist {
    songs: Vec<String>,
}

impl Playlist {
    pub fn new(songs: Vec<String>) -> Playlist {
        Playlist { songs }
    }

    pub fn len(&self) -> usize {
        self.songs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.songs.is_empty()
    }
}

// The vector inside can do the work already. We only pass on its iterators.
impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.songs.into_iter()
    }
}

// `&Playlist` is a type of its own, so it can have its own `impl`. `self` is
// the reference here, and the songs live as long as the playlist: `'a`.
impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.songs.iter()
    }
}
