use std::error::Error;

use boxed_errors::{DownloadError, TimeoutError, download, download_with_retry, is_timeout};

fn timeout() -> Box<dyn Error> {
    Box::new(TimeoutError { seconds: 30 })
}

#[test]
fn finds_a_timeout_at_any_depth() {
    assert!(is_timeout(timeout().as_ref()));
    let once = DownloadError { file: "a.txt".into(), cause: timeout() };
    assert!(is_timeout(&once), "the timeout is the cause of the DownloadError");
    let twice = DownloadError { file: "list.txt".into(), cause: Box::new(once) };
    assert!(is_timeout(&twice), "the timeout is the cause of the cause");
}

#[test]
fn other_errors_are_not_timeouts() {
    let text: Box<dyn Error> = "no answer after 30 seconds".into();
    assert!(!is_timeout(text.as_ref()), "only the type counts, not the words of the message");
    assert!(!is_timeout(&DownloadError { file: "a.txt".into(), cause: "disk full".into() }));
}

#[test]
fn download_keeps_the_original_error() {
    let error = download("a.txt", &mut |_| Err(timeout())).unwrap_err();
    assert_eq!(error.to_string(), "can't download a.txt");
    let cause = error.source().expect("source() must return the cause");
    assert_eq!(cause.to_string(), "no answer after 30 seconds");
    let inner = cause.downcast_ref::<TimeoutError>().expect("the cause must still be a TimeoutError");
    assert_eq!(inner.seconds, 30);
}

#[test]
fn tries_again_after_a_timeout() {
    let mut calls = 0;
    let result = download_with_retry("a.txt", 5, &mut |file| {
        calls += 1;
        if calls < 3 { Err(timeout()) } else { Ok(format!("text of {file}")) }
    });
    assert_eq!(result.expect("the third try works"), "text of a.txt");
    assert_eq!(calls, 3);
}

#[test]
fn stops_after_the_last_try() {
    let mut calls = 0;
    let result = download_with_retry("a.txt", 4, &mut |_| {
        calls += 1;
        Err(timeout())
    });
    assert_eq!(result.unwrap_err().to_string(), "can't download a.txt");
    assert_eq!(calls, 4, "4 tries are 4 calls");
}

#[test]
fn gives_up_at_once_for_other_errors() {
    let mut calls = 0;
    let result = download_with_retry("a.txt", 4, &mut |_| {
        calls += 1;
        Err("no such file".into())
    });
    assert!(result.is_err());
    assert_eq!(calls, 1, "a missing file is still missing one second later");
}
