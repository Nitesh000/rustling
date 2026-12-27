// grpc_unary: Call a function on another computer (one possible solution)

use std::collections::HashMap;
use std::time::Duration;

use tokio::sync::Mutex;
use tonic::transport::Channel;
use tonic::{Code, Request, Response, Status};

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

fn no_account(name: &str) -> Status {
    Status::not_found(format!("no account {name:?}"))
}

#[tonic::async_trait]
impl Bank for MemoryBank {
    /// Codes: invalid_argument for an empty account name, not_found.
    async fn get_balance(
        &self,
        request: Request<BalanceRequest>,
    ) -> Result<Response<BalanceReply>, Status> {
        let name = request.into_inner().account;
        if name.is_empty() {
            return Err(Status::invalid_argument("`account` is missing"));
        }
        let cents = *self.accounts.lock().await.get(&name).ok_or_else(|| no_account(&name))?;
        Ok(Response::new(BalanceReply { cents }))
    }

    /// Codes: invalid_argument if a name is empty, both names are the same or
    /// the amount is 0. not_found if one of the accounts doesn't exist.
    /// failed_precondition if there is too little money. After an error no
    /// account has changed.
    async fn transfer(
        &self,
        request: Request<TransferRequest>,
    ) -> Result<Response<TransferReply>, Status> {
        let TransferRequest { from, to, cents } = request.into_inner();
        if from.is_empty() || to.is_empty() || from == to || cents == 0 {
            return Err(Status::invalid_argument("needs two different accounts and an amount"));
        }
        // One lock for all steps, and every check before the first change.
        let mut accounts = self.accounts.lock().await;
        let old_from = *accounts.get(&from).ok_or_else(|| no_account(&from))?;
        let old_to = *accounts.get(&to).ok_or_else(|| no_account(&to))?;
        let new_from = old_from
            .checked_sub(cents)
            .ok_or_else(|| Status::failed_precondition("not enough money"))?;
        let new_to = old_to
            .checked_add(cents)
            .ok_or_else(|| Status::failed_precondition("the account is full"))?;
        accounts.insert(from, new_from);
        accounts.insert(to, new_to);
        Ok(Response::new(TransferReply { cents_left: new_from }))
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
    let mut request = Request::new(BalanceRequest { account: account.into() });
    request.set_timeout(limit);
    match client.get_balance(request).await {
        Ok(reply) => Ok(Some(reply.into_inner().cents)),
        // Decide by the code, never by the text: the text may change any day.
        Err(status) if status.code() == Code::NotFound => Ok(None),
        Err(status) => Err(status),
    }
}
