use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct RawTokenResult {
    pub access_token: String,
    pub expires_in: u64,
    pub refresh_token: String,
    pub refresh_token_expires_in: u64,
}
