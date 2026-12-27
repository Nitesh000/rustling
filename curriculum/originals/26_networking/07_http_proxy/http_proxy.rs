// http_proxy: Project: a reverse proxy
//
// nginx, Envoy and every load balancer do this: they accept a request, send
// it on to a server behind them (the upstream), and pass the response back.
// Our proxy receives with axum and sends with reqwest. The rules:
//
// - Method, path, query, body and status stay the same. A redirect is passed
//   to the client, and not followed.
// - Bodies are streamed. The proxy never holds a whole body in memory:
//   `body.into_data_stream()`, `reqwest::Body::wrap_stream(..)`,
//   `response.bytes_stream()`, `Body::from_stream(..)`.
// - Headers are passed on, also repeated ones like two `set-cookie`. But some
//   belong to a single connection ("hop by hop"): the list `HOP_BY_HOP`, and
//   all headers named in a `connection` header. Remove them both ways.
// - The upstream gets its own `host`. The client's goes to `x-forwarded-host`.
// - The client's IP address is added to the end of `x-forwarded-for`: "ip", or
//   "old value, ip".
// - If the upstream can't be reached: 502 Bad Gateway. If its answer doesn't
//   begin within `timeout`: 504 Gateway Timeout.
//
// YOUR TASK: write `forward`, and set up the client in `Proxy::new`. Without
// `no_proxy()`, reqwest would send the requests to a proxy that is set in the
// environment.
//
// Check it:  cargo run -- check http_proxy
// Stuck?     cargo run -- hint http_proxy

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::response::Response;

pub const HOP_BY_HOP: [&str; 8] = [
    "connection", "keep-alive", "proxy-authenticate", "proxy-authorization", "te", "trailer", "transfer-encoding",
    "upgrade",
];

pub struct Proxy {
    client: reqwest::Client,
    /// Like `http://127.0.0.1:3000`, without a slash at the end.
    upstream: String,
    timeout: Duration,
}

impl Proxy {
    pub fn new(upstream: &str, timeout: Duration) -> Proxy {
        // TODO
        let client = reqwest::Client::new();
        Proxy { client, upstream: upstream.to_string(), timeout }
    }

    pub fn router(self) -> Router {
        Router::new().fallback(forward).with_state(Arc::new(self))
    }
}

async fn forward(
    State(proxy): State<Arc<Proxy>>,
    ConnectInfo(client): ConnectInfo<SocketAddr>,
    request: Request,
) -> Result<Response, StatusCode> {
    let _ = (&proxy.client, proxy.timeout);
    todo!("send {request:?} from {client} to {}", proxy.upstream)
}
