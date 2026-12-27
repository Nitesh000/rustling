// spans: Which request was that? (one possible solution)

use tracing::{Instrument, info, instrument};

/// Handles one request. All events in here, in `load_page` and in
/// `write_audit` must be in a span "request" with the field `request_id`.
// For an async function the attribute does the right thing: it enters the span
// each time the future runs, and leaves it at every `.await`. For a block or a
// call you get the same with `future.instrument(span)`.
#[instrument(name = "request")]
pub async fn handle(request_id: u64) {
    info!("started");
    load_page().await;
    // The audit runs as a task of its own. The runtime calls it, and not we, so
    // it has to take the current span along.
    let audit = tokio::spawn(write_audit().in_current_span());
    audit.await.expect("the audit doesn't panic");
    info!("finished");
}

async fn load_page() {
    tokio::task::yield_now().await; // stands for a query to the database
    info!("page loaded");
}

async fn write_audit() {
    tokio::task::yield_now().await; // stands for a write to a file
    info!("audit written");
}

/// Checks a password. The span "login" must have the field `user`.
// "Skip all, then name the fields" is safer than `skip(password)`: a new
// argument stays out of the log until somebody decides otherwise.
#[instrument(skip_all, fields(user = user))]
pub fn login(user: &str, password: &str) -> bool {
    let ok = password.len() >= 12;
    info!(ok, "password checked");
    ok
}
