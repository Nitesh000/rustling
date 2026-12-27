// closure_kinds: Fn, FnMut and FnOnce
//
// A function that takes a closure must say how it will call it:
//
//     FnOnce    calls it at most once. The closure may use up what it owns.
//     FnMut     calls it several times. The closure may change its variables.
//     Fn        calls it several times. The closure may only look.
//
// Every `Fn` is also an `FnMut`, and every `FnMut` is also an `FnOnce`. So the
// one that is easiest for the caller is `FnOnce`, then `FnMut`, then `Fn`. A good
// function asks for no more than it needs.
//
// YOUR TASK: the bodies are fine, but all three functions ask for the wrong
// kind. Choose the right one for each.
//
// Check it:  cargo run -- check closure_kinds
// Stuck?     cargo run -- hint closure_kinds

/// Runs `work` and writes to the log before and after it.
pub fn logged<T>(log: &mut Vec<String>, name: &str, work: impl Fn() -> T) -> T {
    log.push(format!("start {name}"));
    let result = work();
    log.push(format!("end {name}"));
    result
}

/// Calls `action` until it works, up to `attempts` times. Returns the first
/// success or the last error. The action always gets at least one chance.
pub fn retry<T, E>(attempts: u32, action: impl Fn() -> Result<T, E>) -> Result<T, E> {
    let mut result = action();
    for _ in 1..attempts {
        if result.is_ok() {
            break;
        }
        result = action();
    }
    result
}

/// Calls `visit` for every line that is not empty.
pub fn for_each_line(text: &str, visit: impl FnOnce(&str)) {
    for line in text.lines() {
        if !line.trim().is_empty() {
            visit(line);
        }
    }
}
