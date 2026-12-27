use std::time::Duration;

use anyhow::{Context, Result};
use reqwest_websocket::Upgrade;
use url::Url;

struct PushClFetch {
    keep_alive_interval: std::time::Duration,
    url: Url,
}

use crate::{
    api::{
        Authenticator,
        account_models::MyAccountResponse,
        party_models::{PartyList, PartyResponseRaw},
        push_client::PushClient,
        pushcl::PushClResponse,
    },
    consts::*,
    models::*,
};

pub struct PsnClient {
    auth: Authenticator,
    account_id: String,
    client: Option<PushClient>,
}

impl PsnClient {
    pub async fn from_auth(auth: Authenticator) -> Result<Self> {
        let account_response: MyAccountResponse =
            auth.get(MY_ACCOUNT_URL).await?.send().await?.json().await?;

        Ok(Self {
            auth: auth,
            account_id: account_response.account_id,
            client: None,
        })
    }

    pub fn get_account_id(&self) -> String {
        self.account_id.clone()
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

    async fn fetch_pushcl(&self) -> Result<PushClFetch> {
        let response: PushClResponse = self
            .auth
            .get(PUSHCL_URL)
            .await?
            .send()
            .await?
            .json()
            .await?;

        let url = Url::parse(&format!("https://{}", response.fqdn))?.join(WS_PATH)?;

        Ok(PushClFetch {
            url: url,
            keep_alive_interval: Duration::from_millis(
                response.keep_alive_status.client_keep_alive_interval,
            ),
        })
    }

    pub async fn connect_ws(&mut self) -> Result<()> {
        let fetch = self.fetch_pushcl().await?;
        let response = self
            .auth
            .get(fetch.url.as_str())
            .await?
            .header("X-PSN-RECONNECTION", "false")
            .header("X-PSN-OS-VER", OS_VER)
            .header("X-PSN-KEEP-ALIVE-STATUS-TYPE", "6")
            .header("X-PSN-PROTOCOL-VERSION", "3.0")
            .header("X-PSN-APP-TYPE", "MOBILE_APP.PSAPP")
            .header("X-PSN-APP-VER", APP_VER_BARE)
            .upgrade()
            .protocols(["np-pushpacket"])
            .send()
            .await?;

        self.client = Some(
            PushClient::connect(
                response,
                &self.auth.get_pairs().await.access_token.token,
                self.account_id.parse::<u64>()?,
                fetch.keep_alive_interval,
            )
            .await?,
        );

        Ok(())
    }

    pub async fn next(&mut self) -> Result<String> {
        Ok(self
            .client
            .as_mut()
            .context("Not connected")?
            .next()
            .await?)
    }
}
