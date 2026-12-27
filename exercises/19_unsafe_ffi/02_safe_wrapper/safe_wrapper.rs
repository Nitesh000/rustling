// safe_wrapper: Safe on the outside
//
// The borrow checker sees `&mut v[0..3]` and `&mut v[3..6]` as two borrows of
// the same `v` and says no, although the parts never overlap. The standard
// library solves this with a little `unsafe` inside a safe function
// (`split_at_mut`). You can do that too, but there is one iron rule:
//
//     A safe function must be fine for EVERY input. If any safe call can cause
//     undefined behaviour, the function is "unsound": the bug is in the
//     function and not in the code that calls it.
//
// Two `&mut` to the same value are undefined behaviour, even if nobody uses
// them.
//
// YOUR TASK: this grid passes a quick look and works in the demo. The tests
// call it with less friendly numbers. Make it sound. Write a `// SAFETY:`
// comment that is really true above the `unsafe` you keep.
//
// Check it:  cargo run -- check safe_wrapper
// Stuck?     cargo run -- hint safe_wrapper

use std::slice;

/// A table of cells, stored row by row.
pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize,
}

impl<T: Clone> Grid<T> {
    pub fn new(width: usize, height: usize, value: T) -> Self {
        let cells = vec![value; width * height];
        Grid { cells, width, height }
    }
}

impl<T> Grid<T> {
    /// One row, or `None` if there is no such row.
    pub fn row(&self, y: usize) -> Option<&[T]> {
        if y >= self.height {
            return None;
        }
        Some(&self.cells[y * self.width..][..self.width])
    }

    /// One cell, or `None` if it is outside of the grid.
    pub fn cell_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        let index = y * self.width + x;
        if index < self.cells.len() {
            // SAFETY: the index is smaller than the length.
            Some(unsafe { self.cells.get_unchecked_mut(index) })
        } else {
            None
        }
    }

    /// Two different rows at the same time, for example to copy one into the
    /// other. `None` if that isn't possible.
    pub fn two_rows_mut(&mut self, a: usize, b: usize) -> Option<(&mut [T], &mut [T])> {
        let start = self.cells.as_mut_ptr();
        let width = self.width;
        // SAFETY: the rows are part of `cells`.
        unsafe {
            let first = slice::from_raw_parts_mut(start.add(a * width), width);
            let second = slice::from_raw_parts_mut(start.add(b * width), width);
            Some((first, second))
        }
    }
}
