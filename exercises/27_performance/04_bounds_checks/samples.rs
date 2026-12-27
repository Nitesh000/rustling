// A list of sound samples that counts bounds checks. You don't need to edit this.

use std::cell::Cell;
use std::ops::Index;
use std::slice::{ChunksExact, Iter};

pub struct Samples<'a> {
    data: &'a [i32],
    checks: Cell<usize>,
}

impl<'a> Samples<'a> {
    pub fn new(data: &'a [i32]) -> Self {
        Samples { data, checks: Cell::new(0) }
    }

    /// How many bounds checks were needed so far?
    pub fn checks(&self) -> usize {
        self.checks.get()
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Like `iter` of a slice.
    pub fn iter(&self) -> Iter<'a, i32> {
        self.data.iter()
    }

    /// Like `chunks_exact` of a slice: pieces of exactly `size` samples. A
    /// shorter rest at the end is left out.
    pub fn chunks_exact(&self, size: usize) -> ChunksExact<'a, i32> {
        self.data.chunks_exact(size)
    }
}

/// `samples[i]` is one comparison with the length, and perhaps a panic.
impl Index<usize> for Samples<'_> {
    type Output = i32;

    fn index(&self, index: usize) -> &i32 {
        self.checks.set(self.checks.get() + 1);
        &self.data[index]
    }
}
