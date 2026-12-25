use serde::{Deserialize, Serialize};

use crate::utils::now_secs;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Token {
    pub token: String,
    pub expires_at: u64,
}

impl Token {
    pub fn is_expired(&self) -> bool {
        now_secs() > self.expires_at
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TokensPairs {
    pub access_token: Token,
    pub refresh_token: Token,
}
