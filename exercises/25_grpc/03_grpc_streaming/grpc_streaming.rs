// grpc_streaming: Answers that never end
//
// With the word `stream` in a .proto file, one call carries many messages. See
// prices.proto. In Rust, an outgoing stream is a `Stream` of results, and an
// incoming one is a `Streaming<T>`:
//
//     while let Some(price) = incoming.message().await? { ... }
//
// Two things go wrong at work again and again:
//
// - The client goes away, and the server doesn't notice. tonic drops your
//   stream then. If a spawned task feeds it, that task has to stop as well,
//   also when there is nothing to send at the moment. If the stream reads
//   from its source directly, dropping it is enough.
// - A slow client lets a queue on the server grow until the memory is full. So
//   the source here is a `broadcast` channel, which drops old messages. For
//   prices that is not good enough: whoever missed one must know it.
//
// YOUR TASK:
// - `watch` sends all prices of the wanted symbol that arrive in `feed` from
//   now on. If the client missed messages (`BroadcastStreamRecvError::Lagged`),
//   the client gets the error `Status::data_loss(...)`.
//   Empty symbol: invalid_argument.
// - `upload` publishes every price in `feed` and answers with a summary. A price
//   with an empty symbol, and an upload without any price, are invalid_argument.
//   Work on each message when it arrives. Uploads can be bigger than your memory.
//
// Check it:  cargo run -- check grpc_streaming
// Stuck?     cargo run -- hint grpc_streaming

use std::pin::Pin;

use tokio::sync::broadcast;
use tokio_stream::Stream;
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
        todo!("{:?}", request.into_inner())
    }

    async fn upload(
        &self,
        request: Request<Streaming<Price>>,
    ) -> Result<Response<Summary>, Status> {
        todo!("{:?}", request.into_inner())
    }
}
