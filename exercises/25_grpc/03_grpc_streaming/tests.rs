use std::time::Duration;

use grpc_streaming::Exchange;
use grpc_streaming::pb::prices_client::PricesClient;
use grpc_streaming::pb::prices_server::PricesServer;
use grpc_streaming::pb::{Price, Summary, WatchRequest};
use tokio::net::TcpListener;
use tokio::sync::{broadcast, mpsc};
use tokio::time::timeout;
use tokio_stream::wrappers::ReceiverStream;
use tonic::transport::server::TcpIncoming;
use tonic::transport::{Channel, Server};
use tonic::{Code, Streaming};

const LIMIT: Duration = Duration::from_secs(10);

/// `memory` is how many messages the feed keeps for slow readers.
async fn start(memory: usize) -> (broadcast::Sender<Price>, PricesClient<Channel>) {
    let feed = broadcast::channel(memory).0;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let server = Server::builder().add_service(PricesServer::new(Exchange { feed: feed.clone() }));
    tokio::spawn(server.serve_with_incoming(TcpIncoming::from(listener)));
    (feed, PricesClient::connect(address).await.unwrap())
}

fn price(symbol: &str, cents: u64) -> Price {
    Price { symbol: symbol.into(), cents }
}

async fn watch(client: &mut PricesClient<Channel>, symbol: &str) -> Streaming<Price> {
    let call = client.watch(WatchRequest { symbol: symbol.into() });
    timeout(LIMIT, call)
        .await
        .expect("`watch` must answer at once, before the first price")
        .unwrap()
        .into_inner()
}

async fn next(stream: &mut Streaming<Price>) -> Result<Option<Price>, tonic::Status> {
    timeout(LIMIT, stream.message()).await.expect("no message came")
}

#[tokio::test]
async fn watching_shows_only_the_wanted_symbol() {
    let (feed, mut client) = start(16).await;
    feed.send(price("TEA", 1)).ok(); // before we watch
    let mut tea = watch(&mut client, "TEA").await;
    let mut ink = watch(&mut client, "INK").await;
    for p in [price("TEA", 100), price("INK", 7), price("TEA", 101)] {
        feed.send(p).expect("nobody has subscribed to the feed");
    }
    assert_eq!(next(&mut tea).await.unwrap(), Some(price("TEA", 100)));
    assert_eq!(next(&mut tea).await.unwrap(), Some(price("TEA", 101)));
    assert_eq!(next(&mut ink).await.unwrap(), Some(price("INK", 7)));
}

#[tokio::test]
async fn watching_nothing_is_a_mistake() {
    let (_feed, mut client) = start(16).await;
    let status = client.watch(WatchRequest::default()).await.expect_err("an empty symbol");
    assert_eq!(status.code(), Code::InvalidArgument);
}

#[tokio::test]
async fn a_client_that_leaves_is_noticed() {
    let (feed, mut client) = start(16).await;
    let stream = watch(&mut client, "TEA").await;
    assert_eq!(feed.receiver_count(), 1);
    drop(stream);
    let gone = async {
        while feed.receiver_count() > 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    timeout(LIMIT, gone)
        .await
        .expect("the client is gone, but the server is still subscribed for it");
}

#[tokio::test] // one thread: the server can't read between our sends
async fn a_client_that_missed_prices_is_told() {
    let (feed, mut client) = start(4).await;
    let mut tea = watch(&mut client, "TEA").await;
    for cents in 0..100 {
        feed.send(price("TEA", cents)).unwrap();
    }
    let status = next(&mut tea).await.expect_err("96 prices are lost, and nobody says so");
    assert_eq!(status.code(), Code::DataLoss);
}

#[tokio::test]
async fn an_upload_gets_a_summary() {
    let (feed, mut client) = start(16).await;
    let mut seen = feed.subscribe();
    let prices = vec![price("TEA", 30), price("INK", 10), price("TEA", 20)];
    let summary = client.upload(tokio_stream::iter(prices.clone())).await.unwrap().into_inner();
    assert_eq!(summary, Summary { count: 3, lowest: 10, highest: 30 });
    for p in prices {
        assert_eq!(seen.try_recv().unwrap(), p, "every price goes to the feed too");
    }
}

#[tokio::test]
async fn prices_are_published_as_they_come() {
    let (feed, mut client) = start(16).await;
    let mut seen = feed.subscribe();
    let (send, receive) = mpsc::channel(1);
    let upload = tokio::spawn(async move { client.upload(ReceiverStream::new(receive)).await });
    send.send(price("TEA", 5)).await.unwrap();
    let first = timeout(LIMIT, seen.recv())
        .await
        .expect("don't collect the upload first, it may never end");
    assert_eq!(first.unwrap(), price("TEA", 5));
    drop(send); // the end of the upload
    assert_eq!(upload.await.unwrap().unwrap().into_inner().count, 1);
}

#[tokio::test]
async fn bad_uploads_are_refused() {
    let (_feed, mut client) = start(16).await;
    let status = client.upload(tokio_stream::iter(vec![])).await.expect_err("no prices");
    assert_eq!(status.code(), Code::InvalidArgument, "the lowest of nothing doesn't exist");
    let status = client
        .upload(tokio_stream::iter(vec![price("TEA", 1), price("", 2)]))
        .await
        .expect_err("no symbol");
    assert_eq!(status.code(), Code::InvalidArgument);
}
