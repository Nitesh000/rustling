// tower_layers: Your own middleware crate
//
// axum, tonic and reqwest all speak the language of the crate `tower`. It has
// two traits. A `Service` is an async function from request to response:
//
//     fn poll_ready(&mut self, cx) -> Poll<Result<(), Error>>  // room for one more?
//     fn call(&mut self, request) -> Self::Future              // answer it
//
// A `Layer` puts one service around another: `layer(inner) -> outer`.
// Middleware written this way works for every router and every kind of server,
// and it can have settings. `from_fn` is for one app, `Layer` is for sharing.
//
// `poll_ready` is easy to get wrong. A service may only be called after it
// said that it is ready. Some services reserve something in `poll_ready`, for
// example a place under a limit, and panic if you skip it. So a wrapper has to
// ask the service inside, and must not simply answer `Ready`.
//
// YOUR TASK: write a layer that measures how long the service inside takes. It
// adds the header `server-timing: app;dur=<milliseconds>`, which browsers show
// in their developer tools. The answer itself, errors included, stays as it is.
// Use `tokio::time::Instant`: the tests control that clock.
//
// Check it:  cargo run -- check tower_layers
// Stuck?     cargo run -- hint tower_layers

use std::pin::Pin;
use std::task::{Context, Poll};

use axum::http::{Request, Response};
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
        let _ = cx;
        todo!("is the service inside ready?")
    }

    fn call(&mut self, request: Request<ReqBody>) -> Self::Future {
        let _ = (request, &self.inner);
        todo!("measure the service inside")
    }
}
