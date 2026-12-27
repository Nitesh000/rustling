// semaphores: Not all at once
//
// Loading 5000 files at the same time gets you banned from most servers, or you
// run out of connections. A `Semaphore` hands out a limited number of permits.
// Who gets none has to wait:
//
//     let places = Semaphore::new(3);
//     // the 4th task that comes here waits until somebody leaves
//     places.acquire().await
//
// A permit is a guard, like the one of a mutex. When it is dropped, the place is
// free again.
//
// `download_all` uses a semaphore, but the server complains about hundreds of
// connections from us.
//
// YOUR TASK: find out why the limit has no effect, and repair it.
//
// Check it:  cargo run -- check semaphores
// Stuck?     cargo run -- hint semaphores

use std::future::Future;

use futures::future::join_all;
use tokio::sync::Semaphore;

/// Downloads all files, at most `limit` at the same time. The results have the
/// order of `urls`.
pub async fn download_all<F, T>(
    urls: &[&str],
    limit: usize,
    download: impl Fn(String) -> F,
) -> Vec<T>
where
    F: Future<Output = T>,
{
    let places = Semaphore::new(limit);
    let downloads = urls.iter().map(|url| async {
        let _ = places.acquire().await.expect("the semaphore is never closed");
        download(url.to_string()).await
    });
    join_all(downloads).await
}
