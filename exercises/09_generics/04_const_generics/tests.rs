use const_generics::Matrix;

#[test]
fn square_matrices_still_work() {
    let a = Matrix::new([[1, 2], [3, 4]]);
    let b = Matrix::new([[0, 1], [1, 0]]);
    assert_eq!(a * b, Matrix::new([[2, 1], [4, 3]]));
}

#[test]
fn transpose_swaps_the_two_sizes() {
    let wide: Matrix<2, 3> = Matrix::new([[1, 2, 3], [4, 5, 6]]);
    let tall: Matrix<3, 2> = wide.transpose();
    assert_eq!(tall, Matrix::new([[1, 4], [2, 5], [3, 6]]));
    assert_eq!(tall.transpose(), wide);
}

#[test]
fn the_result_of_mul_gets_its_size_from_both() {
    let a: Matrix<2, 3> = Matrix::new([[1, 2, 3], [4, 5, 6]]);
    let b: Matrix<3, 1> = Matrix::new([[1], [0], [2]]);
    let c: Matrix<2, 1> = a * b;
    assert_eq!(c, Matrix::new([[7], [16]]));

    let row: Matrix<1, 3> = Matrix::new([[1, 2, 3]]);
    let col: Matrix<3, 1> = Matrix::new([[4], [5], [6]]);
    assert_eq!(row * col, Matrix::new([[32]]));
    assert_eq!(col * row, Matrix::new([[4, 8, 12], [5, 10, 15], [6, 12, 18]]));
}

#[test]
fn identity_changes_nothing() {
    let a = Matrix::new([[1, 2, 3], [4, 5, 6]]);
    assert_eq!(a * Matrix::identity(), a);
    assert_eq!(Matrix::identity() * a, a, "here the identity is 2 x 2, and Rust finds that out alone");
    assert_eq!(Matrix::<4, 4>::identity().cells[3], [0, 0, 0, 1]);
}
