// The start jumps back to 0 one place too early

#![no_std]

/// Keeps the newest `N` bytes.
pub struct Ring<const N: usize> {
    bytes: [u8; N],
    /// The place of the oldest byte.
    start: usize,
    len: usize,
}

impl<const N: usize> Ring<N> {
    pub const fn new() -> Self {
        Ring { bytes: [0; N], start: 0, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == N
    }

    /// Adds a byte. A full ring forgets its oldest byte and returns it.
    pub fn push(&mut self, byte: u8) -> Option<u8> {
        if N == 0 {
            return Some(byte);
        }
        let lost = if self.is_full() { self.pop() } else { None };
        self.bytes[(self.start + self.len) % N] = byte;
        self.len += 1;
        lost
    }

    /// Removes the oldest byte.
    pub fn pop(&mut self) -> Option<u8> {
        if self.is_empty() {
            return None;
        }
        let byte = self.bytes[self.start];
        self.start = if self.start + 2 >= N { 0 } else { self.start + 1 };
        self.len -= 1;
        Some(byte)
    }

    /// All bytes from the oldest to the newest. Removes nothing.
    pub fn iter(&self) -> impl Iterator<Item = u8> {
        (0..self.len).map(|i| self.bytes[(self.start + i) % N])
    }

    /// Forgets everything.
    pub fn clear(&mut self) {
        self.start = 0;
        self.len = 0;
    }
}

impl<const N: usize> Default for Ring<N> {
    fn default() -> Self {
        Self::new()
    }
}
