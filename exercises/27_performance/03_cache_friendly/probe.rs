// A small model of the processor's cache. You don't need to edit this.

/// Memory comes to the processor in blocks of this many bytes.
const LINE: usize = 64;
/// How many blocks our tiny cache can hold.
const LINES: usize = 8;

/// Counts how often a value had to be fetched from slow main memory.
#[derive(Default)]
pub struct Probe {
    cached: Vec<usize>, // the most recently used block is last
    pub reads: usize,
    pub misses: usize,
}

impl Probe {
    /// Reads a value and notes whether its block was in the cache.
    pub fn read<T: Copy>(&mut self, value: &T) -> T {
        self.reads += 1;
        let block = std::ptr::from_ref(value).addr() / LINE;
        if let Some(at) = self.cached.iter().position(|&b| b == block) {
            self.cached.remove(at);
        } else {
            self.misses += 1;
            if self.cached.len() == LINES {
                self.cached.remove(0);
            }
        }
        self.cached.push(block);
        *value
    }
}
