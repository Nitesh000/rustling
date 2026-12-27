// script_interpreter: Capstone: a scripting language (one possible solution)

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
    let mut interpreter = interp::Interpreter::new(max_steps);
    let result = lexer::tokens(source)
        .and_then(parser::parse)
        .and_then(|program| interpreter.run(&program));
    (interpreter.output, result)
}
