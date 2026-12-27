use std::future::ready;
use std::mem::size_of_val;
use std::time::Duration;

use pinning::Counted;
use tokio::task::yield_now;
use tokio::time::sleep;

#[tokio::test]
async fn a_ready_future_needs_one_poll() {
    assert_eq!(Counted::new(ready("done")).await, ("done", 1));
}

#[tokio::test]
async fn counts_every_poll() {
    let work = async {
        yield_now().await;
        yield_now().await;
        42
    };
    assert_eq!(Counted::new(work).await, (42, 3), "two pauses need three polls");
}

#[tokio::test(start_paused = true)]
async fn works_with_references_across_an_await() {
    // This block has a reference to its own variable, so it is not `Unpin`.
    let work = async {
        let text = String::from("still here");
        let word = &text[6..];
        sleep(Duration::from_secs(1)).await;
        word.len()
    };
    assert_eq!(Counted::new(work).await.0, 4);
}

#[tokio::test]
async fn wrappers_can_be_nested() {
    let ((value, inner), outer) = Counted::new(Counted::new(async {
        yield_now().await;
        'x'
    }))
    .await;
    assert_eq!((value, inner, outer), ('x', 2, 2));
}

#[test]
fn the_future_is_stored_directly() {
    let big = async {
        let data = [7u8; 1000];
        yield_now().await;
        data.len()
    };
    let size = size_of_val(&big);
    let counted = Counted::new(big);
    assert!(size_of_val(&counted) >= size, "the future was put into a box, and that isn't needed");
}
