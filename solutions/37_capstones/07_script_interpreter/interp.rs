//! Walks along the tree and does what it says.

use crate::ScriptError;
use crate::parser::{Expr, ExprKind, Function, Stmt, StmtKind};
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
    fn type_name(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "a bool",
            Value::Number(_) => "a number",
            Value::Text(_) => "a text",
            Value::Function(..) => "a function",
        }
    }

    fn is_true(&self) -> bool {
        !matches!(self, Value::Nil | Value::Bool(false))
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
        let own = self.vars.borrow().get(name).cloned();
        own.or_else(|| self.parent.as_ref()?.get(name))
    }

    /// Changes the nearest variable with this name. False if there is none.
    pub fn assign(&self, name: &str, value: Value) -> bool {
        if let Some(slot) = self.vars.borrow_mut().get_mut(name) {
            *slot = value;
            return true;
        }
        self.parent
            .as_ref()
            .is_some_and(|parent| parent.assign(name, value))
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
        for stmt in body {
            if let Flow::Return(value) = self.enter(stmt.line, |i| i.statement(stmt, env))? {
                return Ok(Flow::Return(value));
            }
        }
        Ok(Flow::Next)
    }

    fn statement(&mut self, stmt: &Stmt, env: &Rc<Env>) -> Result<Flow, ScriptError> {
        match &stmt.kind {
            StmtKind::Let(name, expr) => {
                let value = self.eval(expr, env)?;
                env.define(name, value);
            }
            StmtKind::Assign(name, expr) => {
                let value = self.eval(expr, env)?;
                if !env.assign(name, value) {
                    return Err(unknown(name, stmt.line));
                }
            }
            StmtKind::Print(items) => {
                let texts = items
                    .iter()
                    .map(|item| Ok(self.eval(item, env)?.to_string()));
                let texts = texts.collect::<Result<Vec<_>, ScriptError>>()?;
                self.output.push_str(&texts.join(" "));
                self.output.push('\n');
            }
            StmtKind::If(condition, yes, no) => {
                let body = if self.eval(condition, env)?.is_true() {
                    yes
                } else {
                    no
                };
                return self.block(body, &Env::inside(env));
            }
            StmtKind::While(condition, body) => {
                while self.eval(condition, env)?.is_true() {
                    // A new environment each time round, so that a closure
                    // keeps the variables of its own round.
                    if let Flow::Return(value) = self.block(body, &Env::inside(env))? {
                        return Ok(Flow::Return(value));
                    }
                }
            }
            StmtKind::Return(expr) => return Ok(Flow::Return(self.eval(expr, env)?)),
            StmtKind::Expr(expr) => {
                self.eval(expr, env)?;
            }
        }
        Ok(Flow::Next)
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
        self.enter(expr.line, |i| i.eval_kind(expr, env))
    }

    fn eval_kind(&mut self, expr: &Expr, env: &Rc<Env>) -> Result<Value, ScriptError> {
        let error = |message: String| {
            Err(ScriptError {
                line: expr.line,
                message,
            })
        };
        Ok(match &expr.kind {
            ExprKind::Nil => Value::Nil,
            ExprKind::Bool(b) => Value::Bool(*b),
            ExprKind::Number(n) => Value::Number(*n),
            ExprKind::Text(text) => Value::Text(text.clone()),
            ExprKind::Name(name) => env.get(name).ok_or_else(|| unknown(name, expr.line))?,
            ExprKind::Function(function) => Value::Function(function.clone(), env.clone()),
            ExprKind::Unary(op, operand) => match (*op, self.eval(operand, env)?) {
                ("-", Value::Number(n)) => Value::Number(-n),
                ("!", value) => Value::Bool(!value.is_true()),
                (op, value) => {
                    return error(format!("can't use '{op}' with {}", value.type_name()));
                }
            },
            ExprKind::Binary(op @ ("and" | "or"), a, b) => {
                let a = self.eval(a, env)?;
                if a.is_true() == (*op == "or") {
                    a
                } else {
                    self.eval(b, env)?
                }
            }
            ExprKind::Binary(op, a, b) => {
                let (a, b) = (self.eval(a, env)?, self.eval(b, env)?);
                return operate(op, &a, &b).or_else(error);
            }
            ExprKind::Call(callee, args) => {
                let callee = self.eval(callee, env)?;
                let args = args.iter().map(|arg| self.eval(arg, env));
                let args = args.collect::<Result<Vec<_>, _>>()?;
                let Value::Function(function, home) = callee else {
                    return error(format!("can't call {}", callee.type_name()));
                };
                let params = &function.params;
                if params.len() != args.len() {
                    return error(format!(
                        "expected {} arguments, got {}",
                        params.len(),
                        args.len()
                    ));
                }
                // Inside of its home, not of `env`: a function sees the
                // variables around its code, not those of whoever calls it.
                let local = Env::inside(&home);
                for (param, arg) in params.iter().zip(args) {
                    local.define(param, arg);
                }
                match self.block(&function.body, &local)? {
                    Flow::Return(value) => value,
                    Flow::Next => Value::Nil,
                }
            }
        })
    }
}

fn unknown(name: &str, line: usize) -> ScriptError {
    ScriptError {
        line,
        message: format!("unknown variable '{name}'"),
    }
}

fn operate(op: &str, a: &Value, b: &Value) -> Result<Value, String> {
    use Value::*;
    let equal = match (a, b) {
        (Nil, Nil) => true,
        (Bool(a), Bool(b)) => a == b,
        (Number(a), Number(b)) => a == b,
        (Text(a), Text(b)) => a == b,
        _ => false,
    };
    Ok(match (op, a, b) {
        ("==", ..) => Bool(equal),
        ("!=", ..) => Bool(!equal),
        ("+", Text(a), Text(b)) => Text(format!("{a}{b}").into()),
        ("/" | "%", Number(_), Number(b)) if *b == 0.0 => return Err("division by zero".into()),
        ("+", Number(a), Number(b)) => Number(a + b),
        ("-", Number(a), Number(b)) => Number(a - b),
        ("*", Number(a), Number(b)) => Number(a * b),
        ("/", Number(a), Number(b)) => Number(a / b),
        ("%", Number(a), Number(b)) => Number(a % b),
        ("<", Number(a), Number(b)) => Bool(a < b),
        ("<=", Number(a), Number(b)) => Bool(a <= b),
        (">", Number(a), Number(b)) => Bool(a > b),
        (">=", Number(a), Number(b)) => Bool(a >= b),
        _ => {
            return Err(format!(
                "can't use '{op}' with {} and {}",
                a.type_name(),
                b.type_name()
            ));
        }
    })
}
