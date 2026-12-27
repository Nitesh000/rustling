// jwt_tokens: Tickets that anybody can print (one possible solution)

use jsonwebtoken::errors::{ErrorKind, Result};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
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

/// The only way to get claims in this module. Every question about a token goes
/// through here, so no caller can forget a check.
fn verify(token: &str, secret: &[u8]) -> Result<Claims> {
    // The algorithm is our decision. Never take it from the token's header.
    let mut rules = Validation::new(Algorithm::HS256);
    // Without this, a token for the newsletter service would open the shop.
    rules.set_audience(&[AUDIENCE]);
    rules.set_required_spec_claims(&["exp", "aud", "sub"]);
    let claims = decode::<Claims>(token, &DecodingKey::from_secret(secret)?, &rules)?.claims;
    // The library can't know our own claims. A refresh token here would make a
    // stolen one useful for 30 days instead of 15 minutes.
    if claims.kind != "access" {
        return Err(ErrorKind::InvalidToken.into());
    }
    Ok(claims)
}

/// The user's id, if the token is good.
pub fn user_of(token: &str, secret: &[u8]) -> Result<String> {
    Ok(verify(token, secret)?.sub)
}

/// Is this a good token, and does it belong to an admin?
pub fn is_admin(token: &str, secret: &[u8]) -> Result<bool> {
    Ok(verify(token, secret)?.admin)
}
