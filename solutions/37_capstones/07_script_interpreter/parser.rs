//! From tokens to a tree.

use crate::ScriptError;
use crate::lexer::Token;
use std::rc::Rc;

#[derive(Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub line: usize,
    /// How many levels the tree has below here, itself included.
    depth: usize,
}

#[derive(Debug)]
pub enum ExprKind {
    Nil,
    Bool(bool),
    Number(f64),
    Text(Rc<str>),
    Name(String),
    Function(Rc<Function>),
    /// The operator is "-" or "!".
    Unary(&'static str, Box<Expr>),
    /// The operator is one of the symbols, or "and" or "or".
    Binary(&'static str, Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
}

#[derive(Debug)]
pub struct Function {
    pub params: Vec<String>,
    pub body: Vec<Stmt>,
}

#[derive(Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub line: usize,
}

#[derive(Debug)]
pub enum StmtKind {
    Let(String, Expr),
    Assign(String, Expr),
    Print(Vec<Expr>),
    /// `else if` is an `if` alone in the second block.
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    /// `return;` returns nil.
    Return(Expr),
    Expr(Expr),
}

/// Neither the parser nor the tree gets deeper than this. Without the limit a
/// text of 100 000 opening brackets would overflow the stack.
pub const MAX_DEPTH: usize = 100;

pub fn parse(tokens: Vec<(Token, usize)>) -> Result<Vec<Stmt>, ScriptError> {
    let mut parser = Parser {
        tokens,
        pos: 0,
        depth: 0,
    };
    let mut program = Vec::new();
    while *parser.peek() != Token::End {
        program.push(parser.statement()?);
    }
    Ok(program)
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    pos: usize,
    depth: usize,
}

/// Given: helpers.
impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos].0
    }

    fn line(&self) -> usize {
        self.tokens[self.pos].1
    }

    /// Returns the token and moves on. `End` is returned again and again.
    fn next(&mut self) -> Token {
        let token = self.peek().clone();
        self.pos = (self.pos + 1).min(self.tokens.len() - 1);
        token
    }

    /// Moves on if the next token is this symbol or keyword.
    fn eat(&mut self, text: &str) -> bool {
        let found = matches!(self.peek(), Token::Symbol(s) | Token::Keyword(s) if *s == text);
        if found {
            self.next();
        }
        found
    }

    /// Like `eat`, but it is an error if something else comes.
    fn expect(&mut self, text: &str) -> Result<(), ScriptError> {
        if self.eat(text) {
            Ok(())
        } else {
            Err(self.unexpected(&format!("'{text}'")))
        }
    }

    fn name(&mut self) -> Result<String, ScriptError> {
        match self.peek() {
            Token::Name(_) => match self.next() {
                Token::Name(name) => Ok(name),
                _ => unreachable!("peek has seen a name"),
            },
            _ => Err(self.unexpected("a name")),
        }
    }

    /// "expected ';', found 'x'" at the next token.
    fn unexpected(&self, expected: &str) -> ScriptError {
        let found = match self.peek() {
            Token::Number(n) => format!("'{n}'"),
            Token::Text(_) => "a text".to_string(),
            Token::Name(name) => format!("'{name}'"),
            Token::Keyword(s) | Token::Symbol(s) => format!("'{s}'"),
            Token::End => "the end".to_string(),
        };
        ScriptError {
            line: self.line(),
            message: format!("expected {expected}, found {found}"),
        }
    }

    fn too_deep(&self) -> ScriptError {
        ScriptError {
            line: self.line(),
            message: "too deeply nested".to_string(),
        }
    }

    /// Runs `parse` one level deeper. `statement` and `unary` use it, because
    /// every recursion of the parser goes through one of them.
    fn deeper<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> Result<T, ScriptError>,
    ) -> Result<T, ScriptError> {
        if self.depth >= MAX_DEPTH {
            return Err(self.too_deep());
        }
        self.depth += 1;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    /// Makes a node of the tree and checks its depth.
    fn node(&self, line: usize, kind: ExprKind) -> Result<Expr, ScriptError> {
        let below = match &kind {
            ExprKind::Unary(_, a) => a.depth,
            ExprKind::Binary(_, a, b) => a.depth.max(b.depth),
            ExprKind::Call(f, args) => args.iter().map(|a| a.depth).fold(f.depth, usize::max),
            _ => 0,
        };
        if below >= MAX_DEPTH {
            return Err(self.too_deep());
        }
        Ok(Expr {
            kind,
            line,
            depth: below + 1,
        })
    }
}

/// Statements.
impl Parser {
    /// One statement, with its `;` if it has no block at the end.
    ///
    /// `fn name(...) {...}` becomes a `Let`. But `fn (...) {...}` without a name
    /// is an expression. An expression followed by `=` is an assignment, and
    /// must be a name, or the error is "can't assign to this" in the line of the
    /// statement.
    fn statement(&mut self) -> Result<Stmt, ScriptError> {
        self.deeper(|p| {
            let line = p.line();
            let kind = p.statement_kind(line)?;
            Ok(Stmt { kind, line })
        })
    }

    fn statement_kind(&mut self, line: usize) -> Result<StmtKind, ScriptError> {
        if self.eat("if") {
            let condition = self.expression()?;
            let yes = self.block()?;
            let no = match self.eat("else") {
                true if *self.peek() == Token::Keyword("if") => vec![self.statement()?],
                true => self.block()?,
                false => vec![],
            };
            return Ok(StmtKind::If(condition, yes, no));
        }
        if self.eat("while") {
            return Ok(StmtKind::While(self.expression()?, self.block()?));
        }
        let named_function = matches!(self.tokens.get(self.pos + 1), Some((Token::Name(_), _)));
        if named_function && self.eat("fn") {
            let name = self.name()?;
            let function = self.function()?;
            return Ok(StmtKind::Let(name, self.node(line, function)?));
        }

        let kind = if self.eat("let") {
            let name = self.name()?;
            self.expect("=")?;
            StmtKind::Let(name, self.expression()?)
        } else if self.eat("print") {
            StmtKind::Print(self.list(";")?)
        } else if self.eat("return") {
            let nothing = *self.peek() == Token::Symbol(";");
            StmtKind::Return(if nothing {
                self.node(line, ExprKind::Nil)?
            } else {
                self.expression()?
            })
        } else {
            let expr = self.expression()?;
            // We know only now what it was. That is easier than looking ahead.
            match (self.eat("="), expr) {
                (false, expr) => StmtKind::Expr(expr),
                (
                    true,
                    Expr {
                        kind: ExprKind::Name(name),
                        ..
                    },
                ) => StmtKind::Assign(name, self.expression()?),
                (true, _) => {
                    return Err(ScriptError {
                        line,
                        message: "can't assign to this".into(),
                    });
                }
            }
        };
        self.expect(";")?;
        Ok(kind)
    }

    /// `{ statements }`
    fn block(&mut self) -> Result<Vec<Stmt>, ScriptError> {
        self.expect("{")?;
        let mut body = Vec::new();
        while !self.eat("}") {
            // At the end of the text `statement` returns an error, so this
            // loop always ends.
            body.push(self.statement()?);
        }
        Ok(body)
    }
}

/// Expressions.
impl Parser {
    fn expression(&mut self) -> Result<Expr, ScriptError> {
        self.binary(1)
    }

    /// Operators whose level is at least `min`. Operators with the same level
    /// are grouped from the left: `10 - 3 - 2` is `(10 - 3) - 2`. The line of
    /// the node is the one of the operator.
    ///
    ///     1 or    2 and    3 == !=    4 < <= > >=    5 + -    6 * / %
    fn binary(&mut self, min: u8) -> Result<Expr, ScriptError> {
        let mut left = self.unary()?;
        while let Token::Symbol(op) | Token::Keyword(op) = *self.peek()
            && let Some(level) = level(op).filter(|level| *level >= min)
        {
            let line = self.line();
            self.next();
            let right = self.binary(level + 1)?;
            left = self.node(line, ExprKind::Binary(op, left.into(), right.into()))?;
        }
        Ok(left)
    }

    /// `-a`, `!a`, `--a`, or else `postfix`.
    fn unary(&mut self) -> Result<Expr, ScriptError> {
        self.deeper(|p| {
            let line = p.line();
            for op in ["-", "!"] {
                if p.eat(op) {
                    let operand = p.unary()?;
                    return p.node(line, ExprKind::Unary(op, operand.into()));
                }
            }
            p.postfix()
        })
    }

    /// A `primary` with any number of calls behind it: `f(1)(2, 3)`.
    fn postfix(&mut self) -> Result<Expr, ScriptError> {
        let mut expr = self.primary()?;
        loop {
            let line = self.line();
            if !self.eat("(") {
                return Ok(expr);
            }
            let args = self.list(")")?;
            self.expect(")")?;
            expr = self.node(line, ExprKind::Call(expr.into(), args))?;
        }
    }

    /// A literal, a name, a function without a name, or an expression in
    /// brackets. Everything else is "expected a value, found ...".
    fn primary(&mut self) -> Result<Expr, ScriptError> {
        let line = self.line();
        let kind = match self.peek().clone() {
            Token::Number(n) => ExprKind::Number(n),
            Token::Text(text) => ExprKind::Text(text.into()),
            Token::Name(name) => ExprKind::Name(name),
            Token::Keyword("nil") => ExprKind::Nil,
            Token::Keyword("true") => ExprKind::Bool(true),
            Token::Keyword("false") => ExprKind::Bool(false),
            Token::Keyword("fn") => {
                self.next();
                let function = self.function()?;
                return self.node(line, function);
            }
            Token::Symbol("(") => {
                self.next();
                let inner = self.expression()?;
                self.expect(")")?;
                return Ok(inner);
            }
            _ => return Err(self.unexpected("a value")),
        };
        self.next();
        self.node(line, kind)
    }

    /// Expressions with commas between them, until `end` comes, which stays
    /// where it is. May be empty.
    fn list(&mut self, end: &'static str) -> Result<Vec<Expr>, ScriptError> {
        let mut items = Vec::new();
        if *self.peek() == Token::Symbol(end) {
            return Ok(items);
        }
        loop {
            items.push(self.expression()?);
            if !self.eat(",") {
                return Ok(items);
            }
        }
    }

    /// The part of a function behind `fn` and the name: `(a, b) { ... }`.
    fn function(&mut self) -> Result<ExprKind, ScriptError> {
        self.expect("(")?;
        let mut params = Vec::new();
        if !self.eat(")") {
            loop {
                params.push(self.name()?);
                if !self.eat(",") {
                    break;
                }
            }
            self.expect(")")?;
        }
        Ok(ExprKind::Function(Rc::new(Function {
            params,
            body: self.block()?,
        })))
    }
}

fn level(op: &str) -> Option<u8> {
    Some(match op {
        "or" => 1,
        "and" => 2,
        "==" | "!=" => 3,
        "<" | "<=" | ">" | ">=" => 4,
        "+" | "-" => 5,
        "*" | "/" | "%" => 6,
        _ => return None,
    })
}
