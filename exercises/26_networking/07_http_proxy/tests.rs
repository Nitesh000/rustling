use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{AppendHeaders, IntoResponse, Redirect, Response};
use axum::routing::{any, get};
use futures::StreamExt;
use http_proxy::Proxy;
use reqwest::Client;
use tokio::net::TcpListener;
use tokio::sync::Notify;

const LONG: Duration = Duration::from_secs(20);

/// Answers with the request that arrived, one line for each part.
async fn mirror(request: Request) -> String {
    let (parts, body) = request.into_parts();
    let mut out = format!("{} {}\n", parts.method, parts.uri);
    for (name, value) in &parts.headers {
        out += &format!("{name}: {}\n", value.to_str().unwrap());
    }
    let body = axum::body::to_bytes(body, usize::MAX).await.unwrap();
    out + &format!("body: {}", String::from_utf8(body.to_vec()).unwrap())
}

async fn listen(app: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap()
    });
    url
}

/// Starts the upstream and a proxy. Returns the proxy's address and a client.
async fn start(app: Router, timeout: Duration) -> (String, Client) {
    let upstream = listen(app).await;
    let proxy = listen(Proxy::new(&upstream, timeout).router()).await;
    (proxy, client())
}

fn client() -> Client {
    Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).build().unwrap()
}

fn mirrors() -> Router {
    Router::new().fallback(any(mirror))
}

#[tokio::test]
async fn method_path_query_and_body_arrive() {
    let (url, client) = start(mirrors(), LONG).await;
    let got = client.put(format!("{url}/a%20b/c?x=1&y=%2F")).body("hello").send().await.unwrap();
    assert_eq!(got.status(), 200);
    let got = got.text().await.unwrap();
    assert!(got.starts_with("PUT /a%20b/c?x=1&y=%2F\n"), "{got}");
    assert!(got.ends_with("body: hello"), "{got}");
}

#[tokio::test]
async fn a_get_has_no_body() {
    let (url, client) = start(mirrors(), LONG).await;
    let got = client.get(&url).send().await.unwrap().text().await.unwrap();
    assert!(!got.contains("transfer-encoding"), "the client sent no body, so the proxy must not send one:\n{got}");
}

#[tokio::test]
async fn forwarded_headers() {
    let (url, client) = start(mirrors(), LONG).await;
    let got = client
        .get(&url)
        .header("host", "shop.example.com")
        .header("x-forwarded-for", "203.0.113.7")
        .header("accept-language", "de")
        .send();
    let got = got.await.unwrap().text().await.unwrap();
    assert!(got.contains("accept-language: de\n"), "normal headers are passed on:\n{got}");
    assert!(got.contains("x-forwarded-host: shop.example.com\n"), "{got}");
    assert!(got.contains("\nhost: 127.0.0.1:"), "the upstream needs its own host:\n{got}");
    assert!(got.contains("x-forwarded-for: 203.0.113.7, 127.0.0.1\n"), "add to the list, don't replace it:\n{got}");
    assert_eq!(got.matches("x-forwarded-for").count(), 1, "{got}");
}

#[tokio::test]
async fn hop_by_hop_headers_stay_here() {
    let app = Router::new().route(
        "/bye",
        get(|| async { ([("connection", "x-internal"), ("x-internal", "1"), ("x-public", "2")], "bye") }),
    );
    let (url, client) = start(app.fallback(any(mirror)), LONG).await;
    let request = client.get(&url).header("connection", "keep-alive, X-Secret").header("x-secret", "42");
    let got = request.header("te", "trailers").header("proxy-authorization", "abc").send().await.unwrap();
    let got = got.text().await.unwrap();
    for name in ["x-secret", "te:", "proxy-authorization", "keep-alive"] {
        assert!(!got.contains(name), "{name} is only for the connection to the proxy:\n{got}");
    }

    let answer = client.get(format!("{url}/bye")).send().await.unwrap();
    assert_eq!(answer.headers()["x-public"], "2");
    assert!(answer.headers().get("x-internal").is_none(), "the rule is valid for responses too");
}

#[tokio::test]
async fn responses_stay_the_same() {
    let app = Router::new()
        .route("/old", get(|| async { Redirect::permanent("/new") }))
        .route(
            "/teapot",
            get(|| async {
                (StatusCode::IM_A_TEAPOT, AppendHeaders([("set-cookie", "a=1"), ("set-cookie", "b=2")]), "short")
            }),
        );
    let (url, client) = start(app, LONG).await;
    let r = client.get(format!("{url}/old")).send().await.unwrap();
    assert_eq!(r.status(), 308, "the client decides whether it follows a redirect, not the proxy");
    assert_eq!(r.headers()["location"], "/new");
    let r = client.get(format!("{url}/teapot")).send().await.unwrap();
    assert_eq!(r.status(), 418);
    assert_eq!(r.headers().get_all("set-cookie").iter().count(), 2, "both cookies must arrive");
    assert_eq!(r.text().await.unwrap(), "short");
}

#[tokio::test]
async fn bodies_are_streamed() {
    let go_on = Arc::new(Notify::new());
    let signal = go_on.clone();
    let app = Router::new().route(
        "/",
        get(move || async move {
            let first = futures::stream::once(async { Ok::<_, std::io::Error>("first") });
            let second = futures::stream::once(async move {
                signal.notified().await;
                Ok("second")
            });
            Response::new(Body::from_stream(first.chain(second)))
        }),
    );
    let (url, client) = start(app, LONG).await;
    // The upstream sends the second part only after we have seen the first.
    let first = async {
        let mut r = client.get(&url).send().await.unwrap();
        let first = r.chunk().await.unwrap().unwrap();
        (r, first)
    };
    let Ok((mut r, first)) = tokio::time::timeout(Duration::from_secs(5), first).await else {
        panic!("the proxy waits for the whole body before it sends anything")
    };
    assert_eq!(first, "first");
    go_on.notify_one();
    assert_eq!(r.chunk().await.unwrap().unwrap(), "second");
}

#[tokio::test]
async fn an_unreachable_upstream_is_502() {
    // Bind a port and close it again, so nobody listens there.
    let addr = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap();
    let url = listen(Proxy::new(&format!("http://{addr}"), LONG).router()).await;
    assert_eq!(client().get(&url).send().await.unwrap().status(), 502);
}

#[tokio::test]
async fn a_silent_upstream_is_504() {
    let app = Router::new().route("/", get(|| async { std::future::pending::<Response>().await.into_response() }));
    let (url, client) = start(app, Duration::from_millis(100)).await;
    let r = tokio::time::timeout(LONG, client.get(&url).send()).await.expect("the proxy waits forever").unwrap();
    assert_eq!(r.status(), 504);
}
