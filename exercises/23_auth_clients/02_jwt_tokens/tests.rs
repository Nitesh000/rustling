use jsonwebtoken::{Algorithm, EncodingKey, Header, encode, get_current_timestamp};
use jwt_tokens::{Claims, is_admin, issue, user_of};
use serde_json::json;

const SECRET: &[u8] = b"a long random secret from the vault";

fn good() -> Claims {
    Claims {
        sub: "user-7".into(),
        aud: "shop".into(),
        exp: get_current_timestamp() + 900,
        kind: "access".into(),
        admin: false,
    }
}

#[track_caller]
fn refused(token: &str, why: &str) {
    assert!(user_of(token, SECRET).is_err(), "user_of accepts {why}");
    assert!(is_admin(token, SECRET).is_err(), "is_admin accepts {why}");
}

#[test]
fn good_tokens_pass() {
    let token = issue(&good(), SECRET).unwrap();
    assert_eq!(user_of(&token, SECRET).unwrap(), "user-7");
    assert!(!is_admin(&token, SECRET).unwrap());
    let token = issue(&Claims { admin: true, ..good() }, SECRET).unwrap();
    assert!(is_admin(&token, SECRET).unwrap());
}

#[test]
fn a_wrong_signature_is_refused() {
    let forged = issue(&Claims { admin: true, ..good() }, b"guessed").unwrap();
    refused(&forged, "a token signed with another key: anybody can print one");
}

#[test]
fn a_changed_payload_is_refused() {
    let real = issue(&good(), SECRET).unwrap();
    let forged = issue(&Claims { admin: true, ..good() }, b"guessed").unwrap();
    let real: Vec<_> = real.split('.').collect();
    let forged: Vec<_> = forged.split('.').collect();
    refused(
        &format!("{}.{}.{}", real[0], forged[1], real[2]),
        "a payload that was changed after signing",
    );
}

#[test]
fn an_expired_token_is_refused() {
    let old = Claims { exp: get_current_timestamp() - 3600, ..good() };
    refused(&issue(&old, SECRET).unwrap(), "a token that expired an hour ago");
}

#[test]
fn a_token_for_another_service_is_refused() {
    let other = Claims { aud: "newsletter".into(), ..good() };
    refused(&issue(&other, SECRET).unwrap(), "a token for the newsletter service");
}

#[test]
fn a_refresh_token_is_not_an_access_token() {
    let refresh = Claims { kind: "refresh".into(), ..good() };
    refused(&issue(&refresh, SECRET).unwrap(), "a refresh token, which lives 30 days");
}

#[test]
fn missing_claims_are_refused() {
    for missing in ["exp", "aud", "sub", "kind"] {
        let mut claims = serde_json::to_value(good()).unwrap();
        claims.as_object_mut().unwrap().remove(missing);
        let key = EncodingKey::from_secret(SECRET).unwrap();
        let token = encode(&Header::new(Algorithm::HS256), &claims, &key).unwrap();
        refused(&token, &format!("a token without {missing:?}"));
    }
}

#[test]
fn unsigned_tokens_and_nonsense_are_refused() {
    // {"alg":"none"}: a trick that worked on many libraries years ago
    let payload = issue(&good(), SECRET).unwrap().split('.').nth(1).unwrap().to_string();
    refused(&format!("eyJhbGciOiJub25lIn0.{payload}."), "a token with the algorithm \"none\"");
    refused("", "an empty text");
    refused(&json!({"sub": "user-7"}).to_string(), "plain JSON");
}
