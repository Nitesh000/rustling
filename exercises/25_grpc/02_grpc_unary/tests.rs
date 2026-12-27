use std::sync::Arc;
use std::time::Duration;

use grpc_unary::pb::bank_client::BankClient;
use grpc_unary::pb::bank_server::BankServer;
use grpc_unary::pb::{BalanceRequest, TransferRequest};
use grpc_unary::{MemoryBank, balance_of};
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use tonic::Code;
use tonic::transport::server::TcpIncoming;
use tonic::transport::{Channel, Server};

const LIMIT: Duration = Duration::from_secs(10);

/// A real server on a free port: Ada has 100 cents, Bob 5, Max as much as fits.
async fn start() -> (Arc<MemoryBank>, BankClient<Channel>) {
    let accounts = [("ada", 100), ("bob", 5), ("max", u64::MAX)]
        .map(|(name, cents)| (name.to_string(), cents));
    let bank = Arc::new(MemoryBank { accounts: Mutex::new(accounts.into()) });
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let server = Server::builder().add_service(BankServer::from_arc(bank.clone()));
    tokio::spawn(server.serve_with_incoming(TcpIncoming::from(listener)));
    (bank, BankClient::connect(address).await.unwrap())
}

fn transfer(from: &str, to: &str, cents: u64) -> TransferRequest {
    TransferRequest { from: from.into(), to: to.into(), cents }
}

#[tokio::test]
async fn balances() {
    let (_bank, mut client) = start().await;
    let ask = |account: &str| BalanceRequest { account: account.into() };
    assert_eq!(client.get_balance(ask("ada")).await.unwrap().into_inner().cents, 100);
    assert_eq!(client.get_balance(ask("eve")).await.unwrap_err().code(), Code::NotFound);
    let code = client.get_balance(BalanceRequest::default()).await.unwrap_err().code();
    assert_eq!(code, Code::InvalidArgument, "a forgotten field arrives as an empty text");
}

#[tokio::test]
async fn transfers_move_money() {
    let (bank, mut client) = start().await;
    let reply = client.transfer(transfer("ada", "bob", 30)).await.unwrap().into_inner();
    assert_eq!(reply.cents_left, 70);
    let reply = client.transfer(transfer("ada", "bob", 70)).await.unwrap().into_inner();
    assert_eq!(reply.cents_left, 0, "the last cent may go");
    assert_eq!(bank.accounts.lock().await["bob"], 105);
}

#[tokio::test]
async fn refused_transfers_change_nothing() {
    let (bank, mut client) = start().await;
    let before = bank.accounts.lock().await.clone();
    for (request, code, why) in [
        (transfer("", "bob", 1), Code::InvalidArgument, "no sender"),
        (transfer("ada", "", 1), Code::InvalidArgument, "no receiver"),
        (transfer("ada", "ada", 1), Code::InvalidArgument, "to oneself"),
        (transfer("ada", "bob", 0), Code::InvalidArgument, "nothing to send"),
        (transfer("eve", "bob", 1), Code::NotFound, "unknown sender"),
        (transfer("ada", "eve", 1), Code::NotFound, "unknown receiver"),
        (transfer("bob", "ada", 6), Code::FailedPrecondition, "only 5 cents left"),
        (
            transfer("ada", "max", 1),
            Code::FailedPrecondition,
            "the receiver's number would overflow",
        ),
    ] {
        let status = client.transfer(request).await.expect_err(why);
        assert_eq!(status.code(), code, "{why}, the text was {:?}", status.message());
        assert_eq!(*bank.accounts.lock().await, before, "{why}: no account may change");
    }
}

#[tokio::test]
async fn the_client_knows_missing_from_broken() {
    let (_bank, mut client) = start().await;
    assert_eq!(balance_of(&mut client, "ada", LIMIT).await.unwrap(), Some(100));
    assert_eq!(balance_of(&mut client, "eve", LIMIT).await.unwrap(), None);
    let status = balance_of(&mut client, "", LIMIT)
        .await
        .expect_err("an empty name is a mistake of the caller");
    assert_eq!(status.code(), Code::InvalidArgument);
}

#[tokio::test]
async fn the_client_does_not_wait_forever() {
    let (bank, mut client) = start().await;
    let _stuck = bank.accounts.lock().await; // now the server can't answer
    let call = balance_of(&mut client, "ada", Duration::from_millis(100));
    let answer = tokio::time::timeout(LIMIT, call).await.expect("the call has no time limit");
    let code = answer.expect_err("the server is stuck").code();
    assert!(matches!(code, Code::Cancelled | Code::DeadlineExceeded), "got {code:?}");
}
