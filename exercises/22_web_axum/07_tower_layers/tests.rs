use std::convert::Infallible;
use std::future::{Ready, ready};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, Response};
use axum::routing::get;
use http_body_util::BodyExt;
use tower::{Layer, Service, ServiceExt};
use tower_layers::TimingLayer;

fn request(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

fn timings<B>(response: &Response<B>) -> Vec<&str> {
    response.headers().get_all("server-timing").iter().map(|v| v.to_str().unwrap()).collect()
}

#[tokio::test(start_paused = true)]
async fn it_measures_the_whole_answer() {
    let app = Router::new()
        .route("/", get(|| async { "quick" }))
        .route(
            "/slow",
            get(|| async {
                tokio::time::sleep(Duration::from_millis(250)).await;
                "slow"
            }),
        )
        .layer(TimingLayer);

    let response = app.clone().oneshot(request("/")).await.unwrap();
    assert_eq!(timings(&response), ["app;dur=0"]);

    let response = app.oneshot(request("/slow")).await.unwrap();
    assert_eq!(
        timings(&response),
        ["app;dur=250"],
        "stop the clock after the answer arrived, not before"
    );
    assert_eq!(response.status(), 200);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"slow", "the body passes through unchanged");
}

#[tokio::test]
async fn errors_pass_through() {
    let inner =
        tower::service_fn(|_: Request<()>| async { Err::<Response<()>, _>("the cable is cut") });
    let answer = TimingLayer.layer(inner).oneshot(Request::new(())).await;
    assert_eq!(answer.unwrap_err(), "the cable is cut");
}

/// A service with one place. It panics when the place was not reserved, as
/// tower's own `ConcurrencyLimit` and `Buffer` do.
#[derive(Default)]
struct Strict {
    reserved: bool,
    full: bool,
}

impl Clone for Strict {
    /// A reservation belongs to the original and is not copied.
    fn clone(&self) -> Self {
        Strict { reserved: false, full: self.full }
    }
}

impl Service<Request<()>> for Strict {
    type Response = Response<()>;
    type Error = Infallible;
    type Future = Ready<Result<Response<()>, Infallible>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        if self.full {
            return Poll::Pending;
        }
        self.reserved = true;
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: Request<()>) -> Self::Future {
        assert!(
            self.reserved,
            "the service inside was called, but its own poll_ready was not asked before"
        );
        self.reserved = false;
        ready(Ok(Response::new(())))
    }
}

#[tokio::test]
async fn it_asks_the_service_inside_before_each_call() {
    let mut service = TimingLayer.layer(Strict::default());
    for _ in 0..3 {
        service.ready().await.unwrap().call(Request::new(())).await.unwrap();
    }
}

#[tokio::test]
async fn it_is_busy_when_the_service_inside_is_busy() {
    let mut service = TimingLayer.layer(Strict { reserved: false, full: true });
    let answer = poll_once(&mut service);
    assert!(answer.is_pending(), "the inside is full, so the outside may not say that it is ready");
}

fn poll_once<S: Service<Request<()>>>(service: &mut S) -> Poll<Result<(), S::Error>> {
    service.poll_ready(&mut Context::from_waker(std::task::Waker::noop()))
}
