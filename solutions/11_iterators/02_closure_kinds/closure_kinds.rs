// closure_kinds: Fn, FnMut and FnOnce (one possible solution)

/// Runs `work` and writes to the log before and after it.
// Called exactly once, so `FnOnce`: every closure in the world fits.
pub fn logged<T>(log: &mut Vec<String>, name: &str, work: impl FnOnce() -> T) -> T {
    log.push(format!("start {name}"));
    let result = work();
    log.push(format!("end {name}"));
    result
}

/// Calls `action` until it works, up to `attempts` times. Returns the first
/// success or the last error. The action always gets at least one chance.
// Called several times, so `FnOnce` is not enough. `FnMut` allows the action to
// count or to use a `&mut` connection. Calling it may change it: hence `mut`.
pub fn retry<T, E>(attempts: u32, mut action: impl FnMut() -> Result<T, E>) -> Result<T, E> {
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
// `Iterator::for_each` and `map` ask for `FnMut` too, for the same reason.
pub fn for_each_line(text: &str, mut visit: impl FnMut(&str)) {
    for line in text.lines() {
        if !line.trim().is_empty() {
            visit(line);
        }
    }
}
