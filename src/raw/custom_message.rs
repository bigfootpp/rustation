use anyhow::{Context, Result, ensure};
use base64::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::Platform;

const PREFIX: &str = "ver=1.0, type=binary, body=";

#[derive(Debug, Serialize, Deserialize)]
pub struct CustomMessageDecodedPayload {
    pub from: User,
    pub global_seq_num: i64,
    pub medias: Vec<Media>,
    pub sdp: String,
    pub sdp_sequence_number: String,
    pub to: User,
    #[serde(rename = "type")]
    pub message_type: PayloadType,
    pub users: Vec<User>,
}

impl CustomMessageDecodedPayload {
    pub fn new(
        from_id: String,
        to_id: String,
        to_platform_id: i64,
        message_type: PayloadType,
        sdp: String,
        global_seq_num: i64,
    ) -> Self {
        let from_user = User {
            account_id: from_id,
            platform: i64::from(Platform::PSAPP.get_id()),
        };

        Self {
            from: from_user.clone(),
            global_seq_num,
            medias: vec![Media {
                media_records: vec![MediaRecord {
                    media_identifier: "voice_chat".to_string(),
                    mid: "0".to_string(),
                }],
                msids: vec!["0".to_string()],
                user: from_user.clone(),
            }],
            sdp,
            sdp_sequence_number: "1".to_string(),
            to: User {
                account_id: to_id,
                platform: i64::from(Platform::PSAPP.get_id()),
            },
            message_type,
            users: vec![from_user],
        }
    }
    fn add_headers(original_data: Vec<u8>, account_id: u64) -> Vec<u8> {
        let separator = "1/1/1\n".as_bytes().to_vec();
        let json_len = (separator.len() + original_data.len()) as u32;

        let mut data: Vec<u8> = Vec::new();
        data.extend_from_slice(&1u64.to_le_bytes());
        data.extend_from_slice(&1u64.to_le_bytes());
        data.extend_from_slice(&account_id.to_le_bytes());
        data.extend_from_slice(&Platform::PSAPP.get_id().to_le_bytes());
        data.extend_from_slice(&[0u8; 12]);
        data.extend_from_slice(&json_len.to_le_bytes());
        data.extend_from_slice(&separator);
        data.extend_from_slice(&original_data);
        data
    }
    pub fn remove_headers(data: &Vec<u8>) -> Result<&[u8]> {
        ensure!(data.len() >= 50, "Data length less than 50");
        Ok(&data[50..])
    }
    pub fn encode_b64(&self) -> Result<String> {
        let serialized_data = serde_json::to_vec(self)?;
        let account_id: u64 = self.from.account_id.parse()?;
        let data = Self::add_headers(serialized_data, account_id);

        Ok(BASE64_STANDARD.encode(&data))
    }
    pub fn encode(&self) -> Result<String> {
        let encoded = self.encode_b64()?;
        Ok(format!("{}{}", PREFIX, encoded))
    }
    pub fn decode_b64(data: &str) -> Result<Self> {
        let data = BASE64_STANDARD.decode(data)?;
        let removed_data = Self::remove_headers(&data)?;
        Ok(serde_json::from_slice(removed_data)?)
    }
    pub fn decode(data: &str) -> Result<Self> {
        let new = data.strip_prefix(PREFIX).context(format!(
            "Can't decode: prefix '{}' missing, if data is in b64 format, use decode_b64 instead",
            PREFIX
        ))?;
        Ok(Self::decode_b64(&new)?)
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PayloadType {
    Answer,
    Offer,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub account_id: String,
    pub platform: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Media {
    pub media_records: Vec<MediaRecord>,
    pub msids: Vec<String>,
    pub user: User,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MediaRecord {
    pub media_identifier: String,
    pub mid: String,
}
