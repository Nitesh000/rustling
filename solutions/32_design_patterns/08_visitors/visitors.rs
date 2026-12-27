// visitors: One tree, many questions (one possible solution)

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
    match expr {
        Expr::Column(_) | Expr::Number(_) | Expr::Text(_) => {}
        Expr::Compare { left, right, .. } => {
            visitor.visit(left);
            visitor.visit(right);
        }
        Expr::And(children) | Expr::Or(children) | Expr::Call { args: children, .. } => {
            for child in children {
                visitor.visit(child);
            }
        }
        Expr::Not(child) => visitor.visit(child),
    }
}

/// The names of all columns, each once, in alphabetical order.
pub fn columns(expr: &Expr) -> BTreeSet<String> {
    struct Columns(BTreeSet<String>);

    impl Visitor for Columns {
        fn visit_column(&mut self, name: &str) {
            self.0.insert(name.to_string());
        }
    }

    let mut visitor = Columns(BTreeSet::new());
    visitor.visit(expr);
    visitor.0
}

/// A rough guess of the work per row: 1 for each comparison, and 10 for each
/// call of a function. `cost` of `lower(city) = 'rome'` is 11.
pub fn cost(expr: &Expr) -> u32 {
    struct Cost(u32);

    impl Visitor for Cost {
        fn visit_compare(&mut self, expr: &Expr, _op: &str, _left: &Expr, _right: &Expr) {
            self.0 += 1;
            // This method replaces the default, so visiting the children is our job.
            walk(self, expr);
        }

        fn visit_call(&mut self, expr: &Expr, _name: &str) {
            self.0 += 10;
            walk(self, expr);
        }
    }

    let mut visitor = Cost(0);
    visitor.visit(expr);
    visitor.0
}

/// Problems in the filter, from left to right:
/// - `column = text` where the text is empty: "compare CITY with NULL instead of ''"
///   (with the name of the column, and only in this order)
/// - an unknown function, that is neither lower nor length: "unknown function NAME"
///
/// A function inside of an unknown one is checked too, after the outer one.
pub fn lint(expr: &Expr) -> Vec<String> {
    struct Lint(Vec<String>);

    impl Visitor for Lint {
        fn visit_compare(&mut self, expr: &Expr, op: &str, left: &Expr, right: &Expr) {
            if let ("=", Expr::Column(name), Expr::Text(text)) = (op, left, right)
                && text.is_empty()
            {
                self.0.push(format!("compare {name} with NULL instead of ''"));
            }
            walk(self, expr);
        }

        fn visit_call(&mut self, expr: &Expr, name: &str) {
            if !matches!(name, "lower" | "length") {
                self.0.push(format!("unknown function {name}"));
            }
            walk(self, expr);
        }
    }

    let mut visitor = Lint(Vec::new());
    visitor.visit(expr);
    visitor.0
}
