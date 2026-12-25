use std::{fs, path::PathBuf};

use anyhow::Result;

use crate::models::TokensPairs;

pub struct Storage {
    path: PathBuf,
}

impl Storage {
    pub fn new(file: PathBuf) -> Storage {
        Self { path: file }
    }
    pub fn save(&self, data: &TokensPairs) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(&data)?;
        fs::write(&self.path, json)?;

        Ok(())
    }
    pub fn load(&self) -> Result<TokensPairs> {
        let raw_data = fs::read(&self.path)?;
        let data: TokensPairs = serde_json::from_slice(&raw_data)?;

        Ok(data)
    }
}
