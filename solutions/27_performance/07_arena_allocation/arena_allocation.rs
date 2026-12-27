// arena_allocation: Many small values, freed all at once (one possible solution)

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
    // The list itself lives in the arena too, so it costs no allocation.
    let mut waiting = bumpalo::collections::Vec::new_in(arena);
    for word in source.split_whitespace() {
        let expr = match word {
            "+" | "*" => {
                // The right side was written last, so it comes off first.
                let right = waiting.pop()?;
                let left = waiting.pop()?;
                if word == "+" { Expr::Add(left, right) } else { Expr::Multiply(left, right) }
            }
            _ => match word.parse() {
                Ok(n) => Expr::Number(n),
                // Copied into the arena, because `source` may go away earlier.
                Err(_) => Expr::Variable(arena.alloc_str(word)),
            },
        };
        waiting.push(&*arena.alloc(expr));
    }
    match waiting.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// Parses and evaluates every source with the given `x`. All of them share one
/// arena, and each starts with an empty one.
pub fn eval_all(sources: &[&str], x: i64) -> Vec<Option<i64>> {
    let mut arena = Bump::new();
    sources
        .iter()
        .map(|source| {
            // `reset` needs `&mut`, so the compiler proves that no tree of the
            // previous round is still in use.
            arena.reset();
            parse(&arena, source).map(|expr| expr.eval(x))
        })
        .collect()
}
