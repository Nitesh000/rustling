// grpc_interceptors: The label anybody can write
//
// gRPC calls carry metadata: pairs of names and texts, like HTTP headers. An
// interceptor is a function that sees each call before the handler does. It
// can add metadata, refuse the call, or leave something for the handler:
//
//     fn check(mut request: Request<()>) -> Result<Request<()>, Status> {
//         let token = request.metadata().get("authorization");  // from the client
//         request.extensions_mut().insert(user);                // only in our process
//         Ok(request)
//     }
//
// On the other side the client has one that adds the token to every call, so
// that no caller can forget it.
//
// Two status codes are easy to mix up. `unauthenticated` means "I don't know
// who you are": log in and try again. `permission_denied` means "I know who you
// are, and you may not": trying again is pointless.
//
// YOUR TASK: this vault passed all tests of its authors, who always used
// `with_token` below. Then somebody wrote a client of their own and deleted
// everything. Repair the server side. `with_token` is fine.
//
// Check it:  cargo run -- check grpc_interceptors
// Stuck?     cargo run -- hint grpc_interceptors

use tonic::metadata::MetadataValue;
use tonic::service::interceptor::InterceptedService;
use tonic::{Request, Response, Status};

pub mod pb {
    tonic::include_proto!("vault");
}

use pb::vault_server::{Vault, VaultServer};
use pb::{Empty, User};

/// Stands for a real check of the token.
fn user_for(token: &str) -> Option<&'static str> {
    match token {
        "Bearer token-of-ada" => Some("ada"),
        "Bearer token-of-admin" => Some("admin"),
        _ => None,
    }
}

/// Runs on the server before every call.
fn check(mut request: Request<()>) -> Result<Request<()>, Status> {
    if let Some(token) = request.metadata().get("authorization") {
        let token = token.to_str().map_err(|_| Status::unauthenticated("a strange token"))?;
        let user = user_for(token).ok_or_else(|| Status::unauthenticated("a wrong token"))?;
        request.metadata_mut().insert("x-user", user.parse().expect("a simple name"));
    }
    Ok(request)
}

fn user_of<T>(request: &Request<T>) -> Result<String, Status> {
    let user = request.metadata().get("x-user").and_then(|v| v.to_str().ok());
    Ok(user.unwrap_or_default().to_string())
}

pub struct MyVault;

#[tonic::async_trait]
impl Vault for MyVault {
    async fn who_am_i(&self, request: Request<Empty>) -> Result<Response<User>, Status> {
        Ok(Response::new(User { name: user_of(&request)? }))
    }

    async fn delete_all(&self, request: Request<Empty>) -> Result<Response<Empty>, Status> {
        match user_of(&request)?.as_str() {
            "admin" => Ok(Response::new(Empty {})),
            _ => Err(Status::unauthenticated("only for admins")),
        }
    }
}

type Interceptor = fn(Request<()>) -> Result<Request<()>, Status>;

/// The vault with its guard. It works without a network too: the tests put it
/// directly into a client.
pub fn service() -> InterceptedService<VaultServer<MyVault>, Interceptor> {
    VaultServer::with_interceptor(MyVault, check)
}

/// The authors' client uses this interceptor: it adds the token to every call.
pub fn with_token(token: &str) -> impl Fn(Request<()>) -> Result<Request<()>, Status> + Clone {
    let value: MetadataValue<_> =
        format!("Bearer {token}").parse().expect("a token of plain letters");
    move |mut request| {
        request.metadata_mut().insert("authorization", value.clone());
        Ok(request)
    }
}
