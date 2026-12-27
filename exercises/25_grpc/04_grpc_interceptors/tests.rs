use grpc_interceptors::pb::Empty;
use grpc_interceptors::pb::vault_client::VaultClient;
use grpc_interceptors::{service, with_token};
use tonic::{Code, Request, Status};

/// A call with exactly this metadata, from a client that somebody else wrote.
fn call(metadata: &[(&'static str, &'static str)]) -> Request<Empty> {
    let mut request = Request::new(Empty {});
    for &(name, value) in metadata {
        request.metadata_mut().insert(name, value.parse().unwrap());
    }
    request
}

/// A call as the authors' client makes it: their interceptor sees it first.
fn ours(token: &str) -> Request<Empty> {
    let (metadata, extensions, ()) = with_token(token)(Request::new(())).unwrap().into_parts();
    Request::from_parts(metadata, extensions, Empty {})
}

async fn who(request: Request<Empty>) -> Result<String, Status> {
    VaultClient::new(service()).who_am_i(request).await.map(|r| r.into_inner().name)
}

async fn delete(request: Request<Empty>) -> Result<(), Status> {
    VaultClient::new(service()).delete_all(request).await.map(|_| ())
}

#[tokio::test]
async fn our_own_client_works() {
    assert_eq!(who(ours("token-of-ada")).await.unwrap(), "ada");
    assert_eq!(who(ours("token-of-admin")).await.unwrap(), "admin");
    delete(ours("token-of-admin")).await.expect("the admin may do it");
}

#[tokio::test]
async fn a_call_without_a_token_is_refused() {
    let status = who(call(&[])).await.expect_err("nobody knows who this is");
    assert_eq!(status.code(), Code::Unauthenticated);
}

#[tokio::test]
async fn a_wrong_token_is_refused() {
    for token in ["Bearer guessed", "token-of-ada", ""] {
        let status = who(call(&[("authorization", token)])).await.expect_err("a wrong token");
        assert_eq!(status.code(), Code::Unauthenticated, "{token:?}");
    }
}

#[tokio::test]
async fn nobody_can_name_themselves() {
    let status = delete(call(&[("x-user", "admin")]))
        .await
        .expect_err("everything was deleted by a stranger");
    assert_eq!(status.code(), Code::Unauthenticated);
    let ada = call(&[("authorization", "Bearer token-of-ada"), ("x-user", "admin")]);
    assert_eq!(
        who(ada).await.unwrap(),
        "ada",
        "the token counts, and not what the client says about itself"
    );
}

#[tokio::test]
async fn known_but_not_allowed_has_its_own_code() {
    let status = delete(call(&[("authorization", "Bearer token-of-ada")]))
        .await
        .expect_err("Ada is no admin");
    assert_eq!(status.code(), Code::PermissionDenied, "we know Ada. A new login wouldn't help her");
}
