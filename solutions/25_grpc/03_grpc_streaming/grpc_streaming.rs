// grpc_streaming: Answers that never end (one possible solution)

use std::pin::Pin;

use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;
use tokio_stream::{Stream, StreamExt};
use tonic::{Request, Response, Status, Streaming};

pub mod pb {
    tonic::include_proto!("prices");
}

use pb::prices_server::Prices;
use pb::{Price, Summary, WatchRequest};

pub struct Exchange {
    /// Everything that happens. `subscribe()` gives a receiver for it.
    pub feed: broadcast::Sender<Price>,
}

#[tonic::async_trait]
impl Prices for Exchange {
    /// The real type of a stream is long, so it goes into a box.
    type WatchStream = Pin<Box<dyn Stream<Item = Result<Price, Status>> + Send>>;

    async fn watch(
        &self,
        request: Request<WatchRequest>,
    ) -> Result<Response<Self::WatchStream>, Status> {
        let wanted = request.into_inner().symbol;
        if wanted.is_empty() {
            return Err(Status::invalid_argument("`symbol` is missing"));
        }
        // No spawned task: the stream owns the receiver, so when tonic drops
        // the stream, the subscription is gone too.
        // tonic also takes the next message only when the client has room.
        let prices =
            BroadcastStream::new(self.feed.subscribe()).filter_map(move |item| match item {
                Ok(price) if price.symbol == wanted => Some(Ok(price)),
                Ok(_) => None,
                Err(BroadcastStreamRecvError::Lagged(n)) => {
                    Some(Err(Status::data_loss(format!("missed {n} messages, please start again"))))
                }
            });
        Ok(Response::new(Box::pin(prices)))
    }

    async fn upload(
        &self,
        request: Request<Streaming<Price>>,
    ) -> Result<Response<Summary>, Status> {
        let mut prices = request.into_inner();
        let mut summary = Summary { count: 0, lowest: u64::MAX, highest: 0 };
        // The `?` stops when the connection breaks in the middle.
        while let Some(price) = prices.message().await? {
            if price.symbol.is_empty() {
                return Err(Status::invalid_argument("`symbol` is missing"));
            }
            summary.count += 1;
            summary.lowest = summary.lowest.min(price.cents);
            summary.highest = summary.highest.max(price.cents);
            // An error only means that nobody is watching.
            let _ = self.feed.send(price);
        }
        if summary.count == 0 {
            return Err(Status::invalid_argument("no prices"));
        }
        Ok(Response::new(summary))
    }
}
