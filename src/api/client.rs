use anyhow::Result;

use crate::{
    api::{
        Authenticator,
        party_models::{PartyList, PartyResponseRaw},
        pushcl::PushClResponse,
    },
    consts::*,
    models::*,
};

pub struct PsnClient {
    auth: Authenticator,
}

impl PsnClient {
    pub fn new(auth: Authenticator) -> Self {
        Self { auth: auth }
    }

    pub async fn list_partys(&self) -> Result<Vec<Party>> {
        let body = PartyList {
            group_invited_party_sessions: [],
        };
        let response: PartyResponseRaw = self
            .auth
            .post(LIST_PARTY_URL)
            .await?
            .json(&body)
            .send()
            .await?
            .json()
            .await?;

        Ok(Vec::from(response))
    }

    pub async fn get_ws_url(&self) -> Result<String> {
        let response: PushClResponse = self
            .auth
            .get(PUSHCL_URL)
            .await?
            .send()
            .await?
            .json()
            .await?;

        Ok(response.fqdn)
    }

    pub async fn connect_ws(&self) -> Result<()> {
        Ok(())
    }
}
