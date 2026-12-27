// spans: Which request was that?
//
// A server works on many requests at once, and their log lines are mixed. A
// span is a period of time with a name and fields. Every event inside of it
// carries these fields, so you can filter by one request:
//
//     let span = info_span!("request", request_id = 7);
//     let _guard = span.enter();
//     info!("hello");                    // hello, in request{request_id=7}
//
// For a whole function there is an attribute. It records ALL arguments, unless
// you skip some:
//
//     #[instrument(skip(password))]
//     fn login(user: &str, password: &str) { ... }
//
// Async code is different. At an `.await` the thread may go on with another
// request, but a guard from `enter()` stays where it is.
//
// YOUR TASK: the lines of our log carry the numbers of other requests, some
// carry none, and there are passwords in it. Repair the three functions. The
// events themselves are fine.
//
// Check it:  cargo run -- check spans
// Stuck?     cargo run -- hint spans

use tracing::{info, info_span, instrument};

/// Handles one request. All events in here, in `load_page` and in
/// `write_audit` must be in a span "request" with the field `request_id`.
pub async fn handle(request_id: u64) {
    let span = info_span!("request", request_id);
    let _guard = span.enter();
    info!("started");
    load_page().await;
    // The audit runs as a task of its own.
    let audit = tokio::spawn(write_audit());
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
#[instrument]
pub fn login(user: &str, password: &str) -> bool {
    let ok = password.len() >= 12;
    info!(ok, "password checked");
    ok
}
