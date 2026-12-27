// own_iterator: Your type in a for loop
//
// An iterator is a type with one method, `next`. It returns `Some(element)`, and
// `None` when it is finished:
//
//     impl Iterator for Countdown {
//         type Item = u32;
//         fn next(&mut self) -> Option<u32> { ... }
//     }
//
// About 70 other methods, like `map` and `sum`, come for free.
//
// A collection is not an iterator itself. It implements `IntoIterator`, which
// makes one. `for x in thing` calls `thing.into_iter()`. That is why vectors
// have it twice: `for x in vec` takes the elements, `for x in &vec` borrows them.
//
// YOUR TASK: write `next` for `Backoff`, and both versions of `IntoIterator` for
// `Playlist`.
//
// Check it:  cargo run -- check own_iterator
// Stuck?     cargo run -- hint own_iterator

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
        todo!("{} ms, at most {} ms, {} left", self.delay, self.max, self.retries)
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

// TODO: impl IntoIterator for Playlist: it gives away every String.
// The type of `vec.into_iter()` is `std::vec::IntoIter<String>`.

// TODO: impl IntoIterator for &Playlist: it lends every song as a &String.
// The type of `vec.iter()` is `std::slice::Iter<'a, String>`.
