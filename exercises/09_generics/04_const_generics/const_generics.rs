// const_generics: Numbers in types
//
// The length of an array is a part of its type: `[i64; 3]` and `[i64; 4]` are
// different types. A const generic is a placeholder for such a number:
//
//     fn sum<const N: usize>(numbers: [i64; N]) -> i64 { ... }
//
//     sum([1, 2]);  sum([1, 2, 3]);     // N is 2, then 3
//
// A matrix is a table of numbers with rows and columns. This one can only be
// 2 x 2. With const generics, every size works. And a multiplication of sizes
// that don't fit together no longer compiles, so it can't fail at night.
//
// YOUR TASK: change it to `Matrix<const ROWS: usize, const COLS: usize>`.
//
//   - `transpose` swaps rows and columns: a 2 x 3 matrix becomes 3 x 2.
//   - `a * b` needs as many columns in `a` as there are rows in `b`. The
//     result has the rows of `a` and the columns of `b`.
//   - `identity` only makes sense if there are as many rows as columns.
//
// Check it:  cargo run -- check const_generics
// Stuck?     cargo run -- hint const_generics

use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Matrix {
    pub cells: [[i64; 2]; 2],
}

impl Matrix {
    pub fn new(cells: [[i64; 2]; 2]) -> Matrix {
        Matrix { cells }
    }

    pub fn transpose(&self) -> Matrix {
        let mut cells = [[0; 2]; 2];
        for row in 0..2 {
            for col in 0..2 {
                cells[col][row] = self.cells[row][col];
            }
        }
        Matrix { cells }
    }

    /// 1 from the top left to the bottom right, and 0 everywhere else.
    pub fn identity() -> Matrix {
        let mut cells = [[0; 2]; 2];
        for i in 0..2 {
            cells[i][i] = 1;
        }
        Matrix { cells }
    }
}

impl Mul for Matrix {
    type Output = Matrix;

    fn mul(self, other: Matrix) -> Matrix {
        let mut cells = [[0; 2]; 2];
        for row in 0..2 {
            for col in 0..2 {
                for i in 0..2 {
                    cells[row][col] += self.cells[row][i] * other.cells[i][col];
                }
            }
        }
        Matrix { cells }
    }
}
