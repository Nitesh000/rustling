mod counter;

use arena_allocation::{Expr, eval_all, parse};
use bumpalo::Bump;
use counter::count;

#[test]
fn builds_the_tree() {
    let arena = Bump::new();
    let sum = Expr::Add(&Expr::Number(3), &Expr::Number(4));
    assert_eq!(parse(&arena, "3 4 + x *"), Some(&Expr::Multiply(&sum, &Expr::Variable("x"))));
    assert_eq!(parse(&arena, "-5"), Some(&Expr::Number(-5)));
    assert_eq!(parse(&arena, "a b +"), Some(&Expr::Add(&Expr::Variable("a"), &Expr::Variable("b"))), "left and right must not be swapped");
}

#[test]
fn refuses_broken_sources() {
    let arena = Bump::new();
    for source in ["", "+", "1 +", "1 2", "1 2 + 3"] {
        assert_eq!(parse(&arena, source), None, "{source:?} is not one complete expression");
    }
}

#[test]
fn the_tree_outlives_the_source() {
    let arena = Bump::new();
    let tree = {
        let source = String::from("price 2 *");
        parse(&arena, &source)
    };
    assert_eq!(tree.map(|t| t.eval(21)), Some(42));
}

#[test]
fn evaluates_many() {
    assert_eq!(eval_all(&["1 x +", "*", "x x *"], 5), [Some(6), None, Some(25)]);
}

#[test]
fn a_big_tree_needs_few_allocations() {
    let source = format!("0{}", " number 1 * +".repeat(1000));
    let arena = Bump::new();
    let (tree, work) = count(|| parse(&arena, &source));
    assert_eq!(tree.map(|t| t.eval(2)), Some(2000));
    assert!(work.allocations <= 25, "{} allocations for 4000 nodes. Everything should go into the arena", work.allocations);
}

#[test]
fn the_arena_is_reused() {
    let sources = vec!["1 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9 + 10 + 11 + 12 + 13 + 14 + 15 +"; 1000];
    let (values, work) = count(|| eval_all(&sources, 0));
    assert!(values.iter().all(|&v| v == Some(120)));
    assert!(work.allocations <= 50, "{} allocations for 1000 small sources: create the arena once, and reset it", work.allocations);
    assert!(work.bytes <= 200_000, "asked for {} bytes. Without `reset` the arena grows until the end", work.bytes);
}
