use safe_wrapper::Grid;

/// 3 wide, 4 high. The cell (x, y) contains y * 10 + x.
fn numbered() -> Grid<usize> {
    let mut g = Grid::new(3, 4, 0);
    for y in 0..4 {
        for x in 0..3 {
            *g.cell_mut(x, y).expect("inside of the grid") = y * 10 + x;
        }
    }
    g
}

#[test]
fn copies_one_row_into_another() {
    let mut g = numbered();
    let (from, to) = g.two_rows_mut(1, 3).expect("rows 1 and 3 exist");
    to.copy_from_slice(from);
    assert_eq!(g.row(3), Some(&[10, 11, 12][..]));
    assert_eq!(g.row(2), Some(&[20, 21, 22][..]), "row 2 has nothing to do with it");
}

#[test]
fn the_order_of_the_rows_is_kept() {
    let mut g = numbered();
    let (a, b) = g.two_rows_mut(3, 0).expect("rows 3 and 0 exist");
    assert_eq!((a[0], b[0]), (30, 0), "the first result is row 3, the second is row 0");
}

#[test]
fn the_same_row_twice_is_refused() {
    let mut g = numbered();
    assert!(
        g.two_rows_mut(2, 2).is_none(),
        "two_rows_mut(2, 2) gives out two `&mut` to the same row, and that is undefined behaviour"
    );
}

#[test]
fn rows_outside_of_the_grid_are_refused() {
    let mut g = numbered();
    assert!(g.two_rows_mut(0, 4).is_none(), "the rows are 0 to 3, row 4 is somebody else's memory");
    assert!(g.two_rows_mut(4, 0).is_none(), "the rows are 0 to 3, row 4 is somebody else's memory");
    assert!(g.two_rows_mut(usize::MAX, 0).is_none(), "a huge number is `None`, not a crash");
}

#[test]
fn a_cell_right_of_the_grid_is_not_in_the_next_row() {
    let mut g = numbered();
    assert_eq!(g.cell_mut(2, 1), Some(&mut 12));
    assert_eq!(g.cell_mut(3, 1), None, "the grid is 3 wide, so x = 3 is outside");
}

#[test]
fn cells_far_outside_are_none_too() {
    let mut g = numbered();
    assert_eq!(g.cell_mut(0, 4), None);
    assert_eq!(g.cell_mut(0, usize::MAX), None, "a huge number is `None`, not a crash");
    assert_eq!(g.cell_mut(usize::MAX, 1), None, "a huge number is `None`, not a crash");
}

#[test]
fn an_empty_grid_is_fine() {
    let mut g = Grid::new(0, 2, 'x');
    assert_eq!(g.cell_mut(0, 0), None);
    let (a, b) = g.two_rows_mut(0, 1).expect("two rows without any cells");
    assert!(a.is_empty() && b.is_empty());
}
