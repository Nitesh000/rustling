// tower_layers: Your own middleware crate (one possible solution)

use std::pin::Pin;
use std::task::{Context, Poll};

use axum::http::{HeaderName, HeaderValue, Request, Response};
use tokio::time::Instant;
use tower::{Layer, Service};

#[derive(Clone, Copy, Default)]
pub struct TimingLayer;

impl<S> Layer<S> for TimingLayer {
    type Service = Timing<S>;

    fn layer(&self, inner: S) -> Timing<S> {
        Timing { inner }
    }
}

#[derive(Clone)]
pub struct Timing<S> {
    inner: S,
}

/// A future in a box. Without the box we would have to write our own future.
type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

impl<S, ReqBody, ResBody> Service<Request<ReqBody>> for Timing<S>
where
    S: Service<Request<ReqBody>, Response = Response<ResBody>>,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = BoxFuture<Result<S::Response, S::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), S::Error>> {
        // We have no limit of our own, so we are ready when the inside is.
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request<ReqBody>) -> Self::Future {
        // The inner service is called here and not inside the async block: it
        // is `self.inner` that said "ready". A clone of it has not been asked.
        let start = Instant::now();
        let answer = self.inner.call(request);
        Box::pin(async move {
            let mut response = answer.await?;
            let text = format!("app;dur={}", start.elapsed().as_millis());
            if let Ok(value) = HeaderValue::from_str(&text) {
                // `append`, because a handler may have sent timings of its own.
                response.headers_mut().append(HeaderName::from_static("server-timing"), value);
            }
            Ok(response)
        })
    }
}
