use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::config::Config;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub token_type: String,
    pub iat: i64,
    pub exp: i64,
}

pub fn issue_tokens(user_id: Uuid, config: &Config) -> (String, String) {
    let access_token = encode_token(user_id, "access", config.jwt_access_exp_secs, &config.jwt_secret);
    let refresh_token = encode_token(user_id, "refresh", config.jwt_refresh_exp_secs, &config.jwt_secret);
    (access_token, refresh_token)
}

fn encode_token(user_id: Uuid, token_type: &str, exp_secs: i64, secret: &str) -> String {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        token_type: token_type.to_string(),
        iat: now,
        exp: now + exp_secs,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .expect("failed to encode jwt")
}
