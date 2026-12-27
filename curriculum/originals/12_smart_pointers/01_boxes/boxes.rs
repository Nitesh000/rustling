// boxes: A type that contains itself
//
// Rust must know the size of every type. But how big is a type that contains
// itself? It would never end. A `Box` solves this. It puts the value on the heap,
// and what remains is a pointer, which always has the same size:
//
//     let boxed = Box::new(5);    // the 5 is on the heap
//     *boxed + 1                  // `*` goes to the value: 6
//
// A Box owns its value. When the box goes away, so does the value.
//
// `Expr` is a calculation like (2 + 3) * 4, stored as a tree. Compilers and
// databases store programs and queries like this.
//
// YOUR TASK: make the type compile, repair the functions that build it, and
// write `eval`.
//
// Check it:  cargo run -- check boxes
// Stuck?     cargo run -- hint boxes

#[derive(Debug, PartialEq)]
pub enum Expr {
    Number(i64),
    Negate(Expr),
    Add(Expr, Expr),
    Divide(Expr, Expr),
}

#[derive(Debug, PartialEq)]
pub enum MathError {
    DivideByZero,
    /// The result doesn't fit into an i64.
    Overflow,
}

pub fn number(value: i64) -> Expr {
    Expr::Number(value)
}

pub fn negate(inner: Expr) -> Expr {
    Expr::Negate(inner)
}

pub fn add(left: Expr, right: Expr) -> Expr {
    Expr::Add(left, right)
}

pub fn divide(left: Expr, right: Expr) -> Expr {
    Expr::Divide(left, right)
}

impl Expr {
    /// Calculates the result. It never panics.
    pub fn eval(&self) -> Result<i64, MathError> {
        // Useful: checked_neg, checked_add, checked_div
        todo!("calculate {self:?}")
    }
}
