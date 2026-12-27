// http_proxy: Project: a reverse proxy (one possible solution)

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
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
        // One client for all requests: it keeps connections open for reuse.
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()
            .expect("the settings are constants, so this works or never does");
        Proxy { client, upstream: upstream.to_string(), timeout }
    }

    pub fn router(self) -> Router {
        Router::new().fallback(forward).with_state(Arc::new(self))
    }
}

/// Removes everything that is only meant for one connection.
fn remove_hop_by_hop(headers: &mut HeaderMap) {
    // Read the names in `connection` first, before it is removed itself.
    let named: Vec<HeaderName> = headers
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .filter_map(|name| name.trim().parse().ok())
        .collect();
    for name in named {
        headers.remove(name);
    }
    for name in HOP_BY_HOP {
        headers.remove(name);
    }
}

fn add_forwarded(headers: &mut HeaderMap, client: SocketAddr) {
    if let Some(host) = headers.remove(header::HOST) {
        headers.insert("x-forwarded-host", host);
    }
    // There can be several such headers. Together they are one list.
    let mut chain: Vec<String> = headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(str::to_string)
        .collect();
    chain.push(client.ip().to_string());
    if let Ok(value) = HeaderValue::from_str(&chain.join(", ")) {
        headers.insert("x-forwarded-for", value); // `insert` replaces all old ones
    }
}

async fn forward(
    State(proxy): State<Arc<Proxy>>,
    ConnectInfo(client): ConnectInfo<SocketAddr>,
    request: Request,
) -> Result<Response, StatusCode> {
    let (parts, body) = request.into_parts();
    let mut headers = parts.headers;
    let has_body = headers.contains_key(header::CONTENT_LENGTH) || headers.contains_key(header::TRANSFER_ENCODING);
    remove_hop_by_hop(&mut headers);
    add_forwarded(&mut headers, client);

    let path = parts.uri.path_and_query().map_or("/", |p| p.as_str());
    let mut outgoing = proxy.client.request(parts.method, format!("{}{path}", proxy.upstream)).headers(headers);
    if has_body {
        // Only then: a stream of unknown length would give every GET a body.
        outgoing = outgoing.body(reqwest::Body::wrap_stream(body.into_data_stream()));
    }

    // `send` returns when the headers are there. The time limit doesn't cover
    // the body: a large download may take longer.
    let answer = match tokio::time::timeout(proxy.timeout, outgoing.send()).await {
        Err(_) => return Err(StatusCode::GATEWAY_TIMEOUT),
        Ok(Err(e)) => {
            eprintln!("upstream failed: {e}"); // for us, not for the client
            return Err(StatusCode::BAD_GATEWAY);
        }
        Ok(Ok(answer)) => answer,
    };

    let mut response = Response::new(Body::empty());
    *response.status_mut() = answer.status();
    *response.headers_mut() = answer.headers().clone(); // keeps repeated headers
    remove_hop_by_hop(response.headers_mut());
    *response.body_mut() = Body::from_stream(answer.bytes_stream());
    Ok(response)
}
