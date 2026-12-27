// semaphores: Not all at once (one possible solution)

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
        // `let _ = ...` binds nothing, so the permit would be dropped on the spot.
        // A name that starts with an underscore keeps it until the end of the
        // block, without a warning about an unused variable.
        let _permit = places.acquire().await.expect("the semaphore is never closed");
        download(url.to_string()).await
    });
    join_all(downloads).await
}
