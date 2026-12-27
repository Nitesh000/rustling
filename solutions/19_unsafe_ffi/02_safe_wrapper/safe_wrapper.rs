// safe_wrapper: Safe on the outside (one possible solution)

use std::slice;

/// A table of cells, stored row by row.
pub struct Grid<T> {
    // These fields are private on purpose. The `unsafe` below relies on
    // `cells.len() == width * height`, so only this module may touch them.
    cells: Vec<T>,
    width: usize,
    height: usize,
}

impl<T: Clone> Grid<T> {
    pub fn new(width: usize, height: usize, value: T) -> Self {
        // An overflow must not give a small Vec with a big height.
        let len = width.checked_mul(height).expect("the grid is too big");
        Grid { cells: vec![value; len], width, height }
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
        // Checking x and y before the multiplication also rules out overflow.
        if x >= self.width || y >= self.height {
            return None;
        }
        // `get_mut` costs one comparison. Without a measurement that says
        // otherwise, that is cheaper than an `unsafe` block to review.
        self.cells.get_mut(y * self.width + x)
    }

    /// Two different rows at the same time, for example to copy one into the
    /// other. `None` if that isn't possible.
    pub fn two_rows_mut(&mut self, a: usize, b: usize) -> Option<(&mut [T], &mut [T])> {
        if a == b || a >= self.height || b >= self.height {
            return None;
        }
        let start = self.cells.as_mut_ptr();
        let width = self.width;
        // SAFETY: `cells` holds width * height values. Both rows are smaller
        // than height, so they lie inside of it. They are different rows, so
        // they don't overlap. `&mut self` keeps everybody else out for as long
        // as the results live.
        unsafe {
            let first = slice::from_raw_parts_mut(start.add(a * width), width);
            let second = slice::from_raw_parts_mut(start.add(b * width), width);
            Some((first, second))
        }
    }
}
