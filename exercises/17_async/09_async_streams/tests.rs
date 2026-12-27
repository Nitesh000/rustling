use std::pin::pin;

use async_streams::api::{Api, ApiError, User};
use async_streams::{all_users, first_active};
use futures::{StreamExt, TryStreamExt};

/// "ada ben!" is a page with the active user ada and the inactive user ben.
fn page(users: &str) -> Result<Vec<User>, ApiError> {
    let user = |word: &str| User {
        name: word.trim_end_matches('!').to_string(),
        active: !word.ends_with('!'),
    };
    Ok(users.split_whitespace().map(user).collect())
}

fn broken() -> Result<Vec<User>, ApiError> {
    Err(ApiError("server on fire".to_string()))
}

#[tokio::test(start_paused = true)]
async fn all_pages_in_order() {
    let api = Api::new(vec![page("ada ben!"), page("cyd"), page("dan eve")]);
    let names: Vec<_> = all_users(&api).map_ok(|u| u.name).try_collect().await.unwrap();
    assert_eq!(names, ["ada", "ben", "cyd", "dan", "eve"]);
    assert_eq!(api.requests(), 3);
}

#[tokio::test(start_paused = true)]
async fn an_empty_page_is_not_the_end() {
    let api = Api::new(vec![page(""), page("ada"), page(""), page("ben")]);
    let users: Vec<_> = all_users(&api).try_collect().await.unwrap();
    assert_eq!(users.len(), 2, "only `next: None` means that there are no more pages");
}

#[tokio::test(start_paused = true)]
async fn nothing_happens_before_somebody_asks() {
    let api = Api::new(vec![page("ada ben"), page("cyd")]);
    let mut users = pin!(all_users(&api));
    assert_eq!(api.requests(), 0, "making the stream must not request anything");
    users.next().await.unwrap().unwrap();
    users.next().await.unwrap().unwrap();
    assert_eq!(api.requests(), 1, "both users were on the first page");
    users.next().await.unwrap().unwrap();
    assert_eq!(api.requests(), 2);
    assert!(users.next().await.is_none());
}

#[tokio::test(start_paused = true)]
async fn an_error_comes_after_the_good_users_and_ends_the_stream() {
    let api = Api::new(vec![page("ada"), broken(), page("cyd")]);
    let mut users = pin!(all_users(&api));
    assert_eq!(users.next().await.unwrap().unwrap().name, "ada");
    assert_eq!(users.next().await, Some(Err(ApiError("server on fire".to_string()))));
    assert_eq!(users.next().await, None, "after an error the stream is over");
    assert_eq!(api.requests(), 2);
}

#[tokio::test(start_paused = true)]
async fn finds_the_first_active_users() {
    let api = Api::new(vec![page("ada! ben"), page("cyd! dan!"), page("eve fay"), page("gus")]);
    assert_eq!(first_active(&api, 2).await.unwrap(), ["ben", "eve"]);
    assert_eq!(api.requests(), 3, "the fourth page was not needed");
}

#[tokio::test(start_paused = true)]
async fn requests_no_page_too_many() {
    let api = Api::new(vec![page("ada ben"), broken()]);
    let names = first_active(&api, 2).await;
    assert_eq!(names.unwrap(), ["ada", "ben"], "two were found, so why ask for another page?");
    assert_eq!(api.requests(), 1);
}

#[tokio::test(start_paused = true)]
async fn fewer_active_users_than_wanted() {
    let api = Api::new(vec![page("ada ben!"), page("cyd")]);
    assert_eq!(first_active(&api, 10).await.unwrap(), ["ada", "cyd"]);
    let api = Api::new(vec![page("ada"), broken()]);
    assert_eq!(first_active(&api, 10).await, Err(ApiError("server on fire".to_string())));
}
