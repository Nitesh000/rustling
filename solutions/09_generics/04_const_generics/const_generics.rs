// const_generics: Numbers in types (one possible solution)

use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Matrix<const ROWS: usize, const COLS: usize> {
    // An array of rows, so the inner length is the number of columns.
    pub cells: [[i64; COLS]; ROWS],
}

impl<const ROWS: usize, const COLS: usize> Matrix<ROWS, COLS> {
    pub fn new(cells: [[i64; COLS]; ROWS]) -> Self {
        Matrix { cells }
    }

    pub fn transpose(&self) -> Matrix<COLS, ROWS> {
        let mut cells = [[0; ROWS]; COLS];
        for row in 0..ROWS {
            for col in 0..COLS {
                cells[col][row] = self.cells[row][col];
            }
        }
        Matrix { cells }
    }
}

// One number for both sizes: `identity` only exists for square matrices.
impl<const N: usize> Matrix<N, N> {
    /// 1 from the top left to the bottom right, and 0 everywhere else.
    pub fn identity() -> Self {
        let mut cells = [[0; N]; N];
        for (i, row) in cells.iter_mut().enumerate() {
            row[i] = 1;
        }
        Matrix { cells }
    }
}

// `INNER` appears twice, and that is the rule for the multiplication. If the
// sizes don't fit, there is no such `impl` and the program doesn't compile.
impl<const ROWS: usize, const INNER: usize, const COLS: usize> Mul<Matrix<INNER, COLS>> for Matrix<ROWS, INNER> {
    type Output = Matrix<ROWS, COLS>;

    fn mul(self, other: Matrix<INNER, COLS>) -> Matrix<ROWS, COLS> {
        let mut cells = [[0; COLS]; ROWS];
        for row in 0..ROWS {
            for col in 0..COLS {
                for i in 0..INNER {
                    cells[row][col] += self.cells[row][i] * other.cells[i][col];
                }
            }
        }
        Matrix { cells }
    }
}
