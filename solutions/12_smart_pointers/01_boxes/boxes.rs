// boxes: A type that contains itself (one possible solution)

#[derive(Debug, PartialEq)]
pub enum Expr {
    Number(i64),
    // Now every variant has a known size: one or two pointers.
    Negate(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Divide(Box<Expr>, Box<Expr>),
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

// These functions hide the boxes, so building a tree stays easy to read.
pub fn negate(inner: Expr) -> Expr {
    Expr::Negate(Box::new(inner))
}

pub fn add(left: Expr, right: Expr) -> Expr {
    Expr::Add(Box::new(left), Box::new(right))
}

pub fn divide(left: Expr, right: Expr) -> Expr {
    Expr::Divide(Box::new(left), Box::new(right))
}

impl Expr {
    /// Calculates the result. It never panics.
    pub fn eval(&self) -> Result<i64, MathError> {
        // The function calls itself for the parts, and `?` passes errors up. A
        // method call goes through a Box without any extra work.
        match self {
            Expr::Number(value) => Ok(*value),
            Expr::Negate(inner) => inner.eval()?.checked_neg().ok_or(MathError::Overflow),
            Expr::Add(left, right) => left.eval()?.checked_add(right.eval()?).ok_or(MathError::Overflow),
            Expr::Divide(left, right) => {
                let (left, right) = (left.eval()?, right.eval()?);
                // `checked_div` returns None in both cases, so we ask for zero first.
                if right == 0 {
                    return Err(MathError::DivideByZero);
                }
                left.checked_div(right).ok_or(MathError::Overflow)
            }
        }
    }
}
