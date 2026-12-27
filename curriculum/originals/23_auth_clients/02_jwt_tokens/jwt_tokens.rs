// jwt_tokens: Tickets that anybody can print
//
// A JSON Web Token is a signed note: header.payload.signature. The server
// signs "this is user 7, until 12 o'clock" and gives it to the client, who
// shows it with every request. No database is needed to check it.
//
// The payload is readable by everybody. Only the signature makes it
// trustworthy. The entries are called claims, and some names are standard:
//
//     sub  whom it is about       exp  valid until (seconds since 1970)
//     aud  which service it is for
//
// Our company has two kinds: "access" tokens live 15 minutes and are sent to the
// APIs. "refresh" tokens live 30 days, and are only for getting a new access
// token. All services share one key.
//
// YOUR TASK: the shop's API uses `user_of` and `is_admin`. A security test
// made a long list of tokens that must be refused, and several of them get in.
// Repair the two functions, so that only valid access tokens for the shop pass.
//
// Check it:  cargo run -- check jwt_tokens
// Stuck?     cargo run -- hint jwt_tokens

use jsonwebtoken::errors::{ErrorKind, Result};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, dangerous, decode, encode,
};
use serde::{Deserialize, Serialize};

pub const AUDIENCE: &str = "shop";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub aud: String,
    pub exp: u64,
    /// "access" or "refresh"
    pub kind: String,
    #[serde(default)]
    pub admin: bool,
}

pub fn issue(claims: &Claims, secret: &[u8]) -> Result<String> {
    encode(&Header::new(Algorithm::HS256), claims, &EncodingKey::from_secret(secret)?)
}

/// The user's id, if the token is good.
pub fn user_of(token: &str, secret: &[u8]) -> Result<String> {
    let mut rules = Validation::new(Algorithm::HS256);
    rules.required_spec_claims.clear();
    rules.validate_exp = false;
    rules.validate_aud = false;
    let data = decode::<Claims>(token, &DecodingKey::from_secret(secret)?, &rules)?;
    Ok(data.claims.sub)
}

/// Is this a good token, and does it belong to an admin?
pub fn is_admin(token: &str, secret: &[u8]) -> Result<bool> {
    let claims: Claims = dangerous::insecure_decode_claims(token)?;
    if claims.sub.is_empty() || secret.is_empty() {
        return Err(ErrorKind::InvalidToken.into());
    }
    Ok(claims.admin)
}
