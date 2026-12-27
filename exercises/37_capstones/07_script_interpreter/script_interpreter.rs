// script_interpreter: Capstone: a scripting language
//
// Many programs let their users write small scripts: games, databases, editors.
// You will build a language for that, from the text to the running program:
//
//     fn counter() {
//         let n = 0;
//         return fn() { n = n + 1; return n; };
//     }
//     let next = counter();
//     next();
//     print "next is", next();       # prints: next is 2
//
// The text goes through three stations, one file for each:
//
//     lexer.rs     text to tokens:      `n + 1`  ->  Name("n") Plus Number(1)
//     parser.rs    tokens to a tree:    Binary(Plus, Name n, Number 1)
//     interp.rs    walks along the tree and does what it says
//
// Scripts come from strangers. An endless loop or endless recursion in a
// script must end with an error, and must not take your program down.
//
// YOUR TASK: fill in every `todo!()`. Suggested order:
//
// 1. lexer.rs. The tests that start with `lexer_` need nothing else.
// 2. parser.rs: `unary`, `postfix`, `primary`, then `binary`, then statements.
// 3. `run_here` below connects the three stations.
// 4. interp.rs: `print` with numbers first, then operators, variables, `if` and
//    `while`, and functions at the end.
//
// The language:
//
//     let x = 1;            a new variable in this block
//     x = 2;                changes the nearest x, an error if there is none
//     print a, b;           the values with a space between them, and a new line
//     if a { } else if b { } else { }        while a { }        return a;
//     fn name(a, b) { }     the same as: let name = fn(a, b) { };
//     nil  true  false  1.5  "text"          nil and false count as false
//     or < and < == != < < <= > >= < + - < * / % < -a !a < f(a, b)
//
// Check it:  cargo run -- check script_interpreter
// Stuck?     cargo run -- hint script_interpreter

pub mod interp;
pub mod lexer;
pub mod parser;

/// What went wrong, and in which line of the script.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptError {
    pub line: usize,
    pub message: String,
}

/// Runs a script. Returns everything it has printed, also what came before an
/// error. `max_steps` limits how many statements and expressions may run.
pub fn run(source: &str, max_steps: u64) -> (String, Result<(), ScriptError>) {
    // The interpreter is recursive. A thread with a big stack of its own makes
    // sure that the limit in interp.rs is reached before the stack is full.
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn_scoped(scope, || run_here(source, max_steps))
            .expect("the system can start a thread")
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// The three stations, one after the other. The first error ends it. An error
/// in the last line of the script must be found before the first line runs.
fn run_here(source: &str, max_steps: u64) -> (String, Result<(), ScriptError>) {
    todo!("run {source:?} with {max_steps} steps")
}
