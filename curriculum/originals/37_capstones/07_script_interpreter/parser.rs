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
        todo!("parse a statement that starts with {:?}", self.peek())
    }

    /// `{ statements }`
    fn block(&mut self) -> Result<Vec<Stmt>, ScriptError> {
        todo!("parse a block that starts with {:?}", self.peek())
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
        todo!("parse operators from level {min} on at {:?}", self.peek())
    }

    /// `-a`, `!a`, `--a`, or else `postfix`.
    fn unary(&mut self) -> Result<Expr, ScriptError> {
        todo!("parse a sign or a value at {:?}", self.peek())
    }

    /// A `primary` with any number of calls behind it: `f(1)(2, 3)`.
    fn postfix(&mut self) -> Result<Expr, ScriptError> {
        todo!("parse a value and its calls at {:?}", self.peek())
    }

    /// A literal, a name, a function without a name, or an expression in
    /// brackets. Everything else is "expected a value, found ...".
    fn primary(&mut self) -> Result<Expr, ScriptError> {
        todo!("parse a value at {:?}", self.peek())
    }

    /// Expressions with commas between them, until `end` comes, which stays
    /// where it is. May be empty.
    fn list(&mut self, end: &'static str) -> Result<Vec<Expr>, ScriptError> {
        todo!("parse a list until {end} at {:?}", self.peek())
    }

    /// The part of a function behind `fn` and the name: `(a, b) { ... }`.
    fn function(&mut self) -> Result<ExprKind, ScriptError> {
        todo!("parse a function at {:?}", self.peek())
    }
}
