// arena_allocation: Many small values, freed all at once
//
// A tree made of `Box` asks for memory for every node, and later gives back
// every node one by one. An arena takes one big block and hands out pieces of
// it. Giving out a piece only moves a number. In the end the whole block goes:
//
//     let mut arena = bumpalo::Bump::new();
//     let n: &mut i32 = arena.alloc(5);
//     let s: &mut str = arena.alloc_str("hello");
//     arena.reset();       // everything is gone, the block is ready for reuse
//
// Compilers and databases do this per file or per query. References into the
// arena can't outlive it: the lifetime `'a` below makes sure of that. Note
// that an arena never runs `Drop` for its values. A `String` in there would
// leak its text, so put a `&str` in.
//
// YOUR TASK: write `parse` and `eval_all`. The notation puts the operator
// last: "3 4 + x *" means (3 + 4) * x.
//
// Check it:  cargo run -- check arena_allocation
// Stuck?     cargo run -- hint arena_allocation

use bumpalo::Bump;

#[derive(Debug, PartialEq)]
pub enum Expr<'a> {
    Number(i64),
    Variable(&'a str),
    Add(&'a Expr<'a>, &'a Expr<'a>),
    Multiply(&'a Expr<'a>, &'a Expr<'a>),
}

impl Expr<'_> {
    /// The value of the expression when every variable is `x`.
    pub fn eval(&self, x: i64) -> i64 {
        match self {
            Expr::Number(n) => *n,
            Expr::Variable(_) => x,
            Expr::Add(l, r) => l.eval(x) + r.eval(x),
            Expr::Multiply(l, r) => l.eval(x) * r.eval(x),
        }
    }
}

/// Builds the tree inside `arena`. The words are separated by spaces: `+`, `*`,
/// whole numbers, or names of variables. `None` if an operator lacks an
/// operand, or if anything but exactly one expression is left.
///
/// `source` may be gone while the tree is still in use, as the signature says.
pub fn parse<'a>(arena: &'a Bump, source: &str) -> Option<&'a Expr<'a>> {
    // TODO: keep a list of the expressions that wait for their operator.
    let _ = arena;
    todo!("parse {source}")
}

/// Parses and evaluates every source with the given `x`. All of them share one
/// arena, and each starts with an empty one.
pub fn eval_all(sources: &[&str], x: i64) -> Vec<Option<i64>> {
    // TODO
    todo!("evaluate {} sources with {x}", sources.len())
}
