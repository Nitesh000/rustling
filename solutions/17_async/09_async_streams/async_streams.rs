// async_streams: Page after page (one possible solution)

pub mod api;

use std::future::ready;

use api::{Api, ApiError, User};
use futures::{Stream, StreamExt, TryStreamExt, stream};

/// All users of all pages, in order. Requests a page only when its users are
/// needed. An error ends the stream.
pub fn all_users(api: &Api) -> impl Stream<Item = Result<User, ApiError>> {
    // The state is the number of the next page. `None` means: that was the last.
    stream::try_unfold(Some(0), move |next| async move {
        let Some(number) = next else { return Ok(None) };
        let page = api.page(number).await?;
        let users = stream::iter(page.users.into_iter().map(Ok));
        Ok(Some((users, page.next)))
    })
    // A stream of streams becomes one stream of users. Empty pages just vanish.
    .try_flatten()
}

/// The names of the first `count` active users. Requests no more pages than
/// necessary.
pub async fn first_active(api: &Api, count: usize) -> Result<Vec<String>, ApiError> {
    all_users(api)
        .try_filter(|user| ready(user.active))
        .map_ok(|user| user.name)
        // `take` ends the stream right after the last user, without looking for
        // one more. That saves requests.
        .take(count)
        .try_collect()
        .await
}
