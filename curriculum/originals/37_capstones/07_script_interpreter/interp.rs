//! Walks along the tree and does what it says.

use crate::ScriptError;
use crate::parser::{Expr, Function, Stmt};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

/// So many blocks and expressions may be inside of each other at run time.
pub const MAX_DEPTH: usize = 5000;

#[derive(Debug, Clone)]
pub enum Value {
    Nil,
    Bool(bool),
    Number(f64),
    Text(Rc<str>),
    /// The code, and the environment where the function was created.
    Function(Rc<Function>, Rc<Env>),
}

/// The variables of one block. The parent belongs to the block around it.
///
/// A function that is stored in the environment it was created in is a circle of
/// `Rc`s, which is never freed. For short scripts that is all right. Real
/// languages have a garbage collector for this.
#[derive(Default)]
pub struct Env {
    vars: RefCell<HashMap<String, Value>>,
    parent: Option<Rc<Env>>,
}

/// Short, because the circles would print for ever.
impl fmt::Debug for Env {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Env with {} variables, parent: {}",
            self.vars.borrow().len(),
            self.parent.is_some()
        )
    }
}

impl fmt::Display for Value {
    /// The way `print` shows it: 3 and 2.5, texts without quotes, `<function>`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Nil => f.write_str("nil"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Number(n) => write!(f, "{n}"),
            Value::Text(text) => f.write_str(text),
            Value::Function(..) => f.write_str("<function>"),
        }
    }
}

impl Value {
    #[allow(dead_code)] // remove this line when you use it
    fn type_name(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "a bool",
            Value::Number(_) => "a number",
            Value::Text(_) => "a text",
            Value::Function(..) => "a function",
        }
    }
}

impl Env {
    /// A new block inside of `parent`.
    pub fn inside(parent: &Rc<Env>) -> Rc<Env> {
        Rc::new(Env {
            vars: RefCell::default(),
            parent: Some(parent.clone()),
        })
    }

    /// Creates a variable here. One with the same name is replaced.
    pub fn define(&self, name: &str, value: Value) {
        self.vars.borrow_mut().insert(name.to_string(), value);
    }

    /// Looks here first, then in the parents.
    pub fn get(&self, name: &str) -> Option<Value> {
        todo!("find {name} in {self:?}")
    }

    /// Changes the nearest variable with this name. False if there is none.
    pub fn assign(&self, name: &str, value: Value) -> bool {
        todo!("change {name} to {value} in {self:?}")
    }
}

/// What happens after a statement.
#[derive(Debug)]
pub enum Flow {
    Next,
    Return(Value),
}

pub struct Interpreter {
    pub output: String,
    steps_left: u64,
    depth: usize,
}

impl Interpreter {
    pub fn new(max_steps: u64) -> Self {
        Interpreter {
            output: String::new(),
            steps_left: max_steps,
            depth: 0,
        }
    }

    /// A `return` outside of a function ends the script.
    pub fn run(&mut self, program: &[Stmt]) -> Result<(), ScriptError> {
        self.block(program, &Rc::new(Env::default())).map(|_| ())
    }

    /// Given: call this for every statement and every expression. It counts the
    /// steps and watches the depth.
    fn enter<T>(
        &mut self,
        line: usize,
        work: impl FnOnce(&mut Self) -> Result<T, ScriptError>,
    ) -> Result<T, ScriptError> {
        if self.steps_left == 0 {
            return Err(ScriptError {
                line,
                message: "too many steps".to_string(),
            });
        }
        if self.depth >= MAX_DEPTH {
            return Err(ScriptError {
                line,
                message: "too much recursion".to_string(),
            });
        }
        self.steps_left -= 1;
        self.depth += 1;
        let result = work(self);
        self.depth -= 1;
        result
    }

    /// Runs statements in the environment `env`. Stops at a `return`.
    fn block(&mut self, body: &[Stmt], env: &Rc<Env>) -> Result<Flow, ScriptError> {
        let flow = body
            .iter()
            .try_for_each(|stmt| self.enter(stmt.line, |_| Ok(())));
        todo!("run {body:?} in {env:?}, {flow:?}")
    }

    /// The value of an expression.
    ///
    /// - `and` and `or` return one of their two values: `nil or 5` is 5. The
    ///   right side is evaluated only if it is needed.
    /// - `==` works for all types, and values of different types are different.
    ///   Functions are never equal.
    /// - `+` adds two numbers or joins two texts. All other operators need
    ///   numbers.
    ///
    /// Errors, always with the line of the expression:
    /// "unknown variable 'x'", "can't use '-' with a text and a number",
    /// "can't use '-' with a text" (one value), "division by zero" (also for %),
    /// "can't call nil", "expected 2 arguments, got 3".
    fn eval(&mut self, expr: &Expr, env: &Rc<Env>) -> Result<Value, ScriptError> {
        todo!("evaluate {expr:?} in {env:?}")
    }
}
