// grpc_interceptors: The label anybody can write (one possible solution)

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

/// Who is calling, as found out by `check`. The type is private, and
/// extensions never travel over the network, so nobody else can make one.
#[derive(Clone)]
struct Caller(&'static str);

/// Runs on the server before every call.
fn check(mut request: Request<()>) -> Result<Request<()>, Status> {
    // Every way that doesn't end with a known user has to end in an error. With
    // `if let Some(token)`, a call without a token simply went on.
    let token = request.metadata().get("authorization").and_then(|v| v.to_str().ok());
    let user = token
        .and_then(user_for)
        .ok_or_else(|| Status::unauthenticated("a valid token is needed"))?;
    // Not in the metadata: the client can write there whatever it wants.
    request.extensions_mut().insert(Caller(user));
    Ok(request)
}

fn user_of<T>(request: &Request<T>) -> Result<&'static str, Status> {
    // Missing means that somebody forgot the interceptor. Then refuse, too.
    let caller = request.extensions().get::<Caller>();
    caller.map(|c| c.0).ok_or_else(|| Status::unauthenticated("nobody has checked this call"))
}

pub struct MyVault;

#[tonic::async_trait]
impl Vault for MyVault {
    async fn who_am_i(&self, request: Request<Empty>) -> Result<Response<User>, Status> {
        Ok(Response::new(User { name: user_of(&request)?.into() }))
    }

    async fn delete_all(&self, request: Request<Empty>) -> Result<Response<Empty>, Status> {
        match user_of(&request)? {
            "admin" => Ok(Response::new(Empty {})),
            _ => Err(Status::permission_denied("only for admins")),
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
