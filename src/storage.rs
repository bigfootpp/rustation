use std::{fs, path::PathBuf};

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::authenticator::Token;

#[derive(Debug, Deserialize, Serialize)]
pub struct AuthData {
    pub refresh: Token,
    pub access: Token,
}

pub struct Storage {
    path: PathBuf,
}

impl Storage {
    pub fn new(file: PathBuf) -> Storage {
        Self { path: file }
    }
    pub fn save(&self, data: &AuthData) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(&data)?;
        fs::write(&self.path, json)?;

        Ok(())
    }
    pub fn load(&self) -> Result<AuthData> {
        let raw_data = fs::read(&self.path)?;
        let data: AuthData = serde_json::from_slice(&raw_data)?;

        Ok(data)
    }
}
