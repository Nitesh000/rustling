use boxes::{Expr, MathError, add, divide, negate, number};

#[test]
fn numbers_and_simple_steps() {
    assert_eq!(number(7).eval(), Ok(7));
    assert_eq!(negate(number(7)).eval(), Ok(-7));
    assert_eq!(add(number(2), number(3)).eval(), Ok(5));
    assert_eq!(divide(number(20), number(6)).eval(), Ok(3));
}

#[test]
fn trees_can_be_deep() {
    let sum = divide(add(number(2), add(number(3), number(5))), negate(number(5)));
    assert_eq!(sum.eval(), Ok(-2), "(2 + (3 + 5)) / -5");

    let mut long = number(0);
    for i in 1..=100 {
        long = add(long, number(i));
    }
    assert_eq!(long.eval(), Ok(5050));
}

#[test]
fn errors_come_up_from_below() {
    let bad = divide(number(1), add(number(2), negate(number(2))));
    assert_eq!(bad.eval(), Err(MathError::DivideByZero));
    assert_eq!(add(number(1), negate(bad)).eval(), Err(MathError::DivideByZero), "one bad part makes the whole result an error");
}

#[test]
fn overflow_is_an_error_and_not_a_panic() {
    assert_eq!(add(number(i64::MAX), number(1)).eval(), Err(MathError::Overflow));
    assert_eq!(negate(number(i64::MIN)).eval(), Err(MathError::Overflow));
    assert_eq!(divide(number(i64::MIN), number(-1)).eval(), Err(MathError::Overflow), "the result would be one more than i64::MAX");
}

#[test]
fn an_expression_is_small() {
    assert!(size_of::<Expr>() <= 24, "an Expr holds two pointers at most, but it has {} bytes", size_of::<Expr>());
}
