// async_streams: Page after page
//
// A stream is the async brother of an iterator: a series of values, and you may
// have to wait for each of them. The crate `futures` has the well-known methods
// (`map`, `take`, `filter` ...) in `StreamExt`, and versions for streams of
// `Result` in `TryStreamExt` (`map_ok`, `try_filter`, `try_collect` ...).
//
// `stream::try_unfold` makes a stream from a state and an async function. The
// function returns the next value and the next state, or `None` at the end:
//
//     // 3, 2, 1
//     stream::try_unfold(3, |n| async move {
//         if n == 0 { return Ok::<_, Error>(None); }
//         Ok(Some((n, n - 1)))
//     })
//
// Many web services return long lists in pages, and each page names the next one.
// Hide that behind a stream, and nobody else has to think about pages. A stream
// is lazy: a page that nobody needs is never requested.
//
// YOUR TASK: write the two functions. `api.rs` shows what a page looks like.
//
// Check it:  cargo run -- check async_streams
// Stuck?     cargo run -- hint async_streams

pub mod api;

use api::{Api, ApiError, User};
use futures::{Stream, stream};

/// All users of all pages, in order. Requests a page only when its users are
/// needed. An error ends the stream.
pub fn all_users(api: &Api) -> impl Stream<Item = Result<User, ApiError>> {
    // TODO: this stream is empty.
    let _ = api;
    stream::empty()
}

/// The names of the first `count` active users. Requests no more pages than
/// necessary.
pub async fn first_active(api: &Api, count: usize) -> Result<Vec<String>, ApiError> {
    // TODO
    let _ = all_users(api);
    todo!("find {count} active users")
}
