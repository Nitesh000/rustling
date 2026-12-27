// visitors: One tree, many questions
//
// Compilers, linters and databases ask many questions about the same tree:
// which columns does this filter use? How expensive is it? If every question
// walks through the tree by itself, the walking is written ten times. Here:
//
//   - `walk` knows how to reach the children of a node.
//   - `Visitor` has one method per kind of node. The default method just
//     walks on. A visitor writes only the methods that interest it.
//
// The classic mistake: a method of your own replaces the default, and the
// default was the one that visited the children. If you still want them, call
// `walk` yourself. The crate `syn` works exactly like this.
//
// A filter such as `NOT (age > 30 AND city = 'Rome')` is a tree of `Expr`.
//
// YOUR TASK: write `walk` and the three visitors.
//
// Check it:  cargo run -- check visitors
// Stuck?     cargo run -- hint visitors

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Column(String),
    Number(i64),
    Text(String),
    /// Compares two values with an operator such as `=` or `>`.
    Compare { op: String, left: Box<Expr>, right: Box<Expr> },
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Not(Box<Expr>),
    /// `name(arguments)`
    Call { name: String, args: Vec<Expr> },
}

/// The methods get the whole node, or its parts where that is more practical.
pub trait Visitor {
    /// Decides which method is right for a node.
    fn visit(&mut self, expr: &Expr) {
        match expr {
            Expr::Column(name) => self.visit_column(name),
            Expr::Compare { op, left, right } => self.visit_compare(expr, op, left, right),
            Expr::Call { name, .. } => self.visit_call(expr, name),
            _ => walk(self, expr),
        }
    }

    fn visit_column(&mut self, _name: &str) {}

    fn visit_compare(&mut self, expr: &Expr, _op: &str, _left: &Expr, _right: &Expr) {
        walk(self, expr);
    }

    fn visit_call(&mut self, expr: &Expr, _name: &str) {
        walk(self, expr);
    }
}

/// Visits all children of a node, from left to right.
pub fn walk<V: Visitor + ?Sized>(visitor: &mut V, expr: &Expr) {
    // TODO: write every kind of node, without `_ =>`. Then the compiler reminds
    // you here when a new kind is added.
    let _ = visitor;
    todo!("visit the children of {expr:?}")
}

/// The names of all columns, each once, in alphabetical order.
pub fn columns(expr: &Expr) -> BTreeSet<String> {
    // TODO
    todo!("collect the columns of {expr:?}")
}

/// A rough guess of the work per row: 1 for each comparison, and 10 for each
/// call of a function. `cost` of `lower(city) = 'rome'` is 11.
pub fn cost(expr: &Expr) -> u32 {
    // TODO
    todo!("add up the cost of {expr:?}")
}

/// Problems in the filter, from left to right:
/// - `column = text` where the text is empty: "compare CITY with NULL instead of ''"
///   (with the name of the column, and only in this order)
/// - an unknown function, that is neither lower nor length: "unknown function NAME"
///
/// A function inside of an unknown one is checked too, after the outer one.
pub fn lint(expr: &Expr) -> Vec<String> {
    // TODO
    todo!("check {expr:?}")
}
