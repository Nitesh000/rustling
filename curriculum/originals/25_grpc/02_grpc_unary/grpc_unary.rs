// grpc_unary: Call a function on another computer
//
// gRPC is the usual way for services inside a company to talk to each other.
// A .proto file lists the functions, and both sides get code made from it.
// Look at bank.proto first, then at build.rs. The generated code is included
// below in `mod pb`. It has:
//
//     trait Bank            one async function for each `rpc`, for the server
//     struct BankServer     puts your implementation on the network
//     struct BankClient     has the same functions, for the caller
//
// Every call ends with a reply or with a `Status`: a code and a text. The codes
// are fixed, like in HTTP, and callers decide by them what to do next:
//
//     Status::invalid_argument("...")     the request makes no sense, ever
//     Status::not_found("...")            there is no such thing
//     Status::failed_precondition("...")  fine, but not in the current state
//     unavailable, deadline_exceeded      made by the library: try again later
//
// protobuf has no required fields. A forgotten field arrives as "" or 0, so the
// server has to check.
//
// YOUR TASK: write the two functions of the server, and `balance_of` for the
// client. Their comments say how.
//
// Check it:  cargo run -- check grpc_unary
// Stuck?     cargo run -- hint grpc_unary

use std::collections::HashMap;
use std::time::Duration;

use tokio::sync::Mutex;
use tonic::transport::Channel;
use tonic::{Request, Response, Status};

pub mod pb {
    tonic::include_proto!("bank");
}

use pb::bank_client::BankClient;
use pb::bank_server::Bank;
use pb::{BalanceReply, BalanceRequest, TransferReply, TransferRequest};

pub struct MemoryBank {
    /// Account name -> cents
    pub accounts: Mutex<HashMap<String, u64>>,
}

#[tonic::async_trait]
impl Bank for MemoryBank {
    /// Codes: invalid_argument for an empty account name, not_found.
    async fn get_balance(
        &self,
        request: Request<BalanceRequest>,
    ) -> Result<Response<BalanceReply>, Status> {
        todo!("{:?}", request.into_inner())
    }

    /// Codes: invalid_argument if a name is empty, both names are the same or
    /// the amount is 0. not_found if one of the accounts doesn't exist.
    /// failed_precondition if there is too little money. After an error no
    /// account has changed.
    async fn transfer(
        &self,
        request: Request<TransferRequest>,
    ) -> Result<Response<TransferReply>, Status> {
        todo!("{:?}", request.into_inner())
    }
}

/// Asks the bank. No such account is `Ok(None)`, every other problem stays an
/// error. Without a time limit a call can wait forever, so set one:
/// `request.set_timeout(limit)`. The server sees it too, and can give up.
pub async fn balance_of(
    client: &mut BankClient<Channel>,
    account: &str,
    limit: Duration,
) -> Result<Option<u64>, Status> {
    let _ = client;
    todo!("ask for {account} within {limit:?}")
}
