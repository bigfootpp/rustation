use std::time::Duration;

use anyhow::{Context, Ok, Result, anyhow};
use base64::Engine;
use reqwest::Response;
use reqwest_websocket::Upgrade;
use tokio::task::JoinHandle;
use url::Url;

use crate::{
    api::{
        Authenticator,
        push_client::{KeepAliveType, Push, PushClient},
    },
    consts::*,
    models::{Member::Known, *},
    raw::{
        account::MyAccountResponse,
        party::{CustomData3Request, PartyList, PartyResponseRaw},
        pushcl::PushClResponse,
        voice_chat::build_session_post,
    },
};

struct PushClFetch {
    keep_alive_interval: Duration,
    url: Url,
}

pub trait HasPushClient {
    fn push_client_ref_mut(&mut self) -> &mut PushClient;
}

pub struct Disconnected;
pub struct Connected {
    client: PushClient,
}
pub struct VcConnected {
    client: PushClient,
    session_id: String,
    handler: JoinHandle<()>,
}

impl HasPushClient for Connected {
    fn push_client_ref_mut(&mut self) -> &mut PushClient {
        &mut self.client
    }
}

impl HasPushClient for VcConnected {
    fn push_client_ref_mut(&mut self) -> &mut PushClient {
        &mut self.client
    }
}

pub struct PsnClient<State = Disconnected> {
    auth: Authenticator,
    account_id: String,
    state: State,
}

impl<State> PsnClient<State> {
    async fn send_custom_data3(&self, session_id: &str, account_id: &str) -> Result<()> {
        let b64 =
            base64::prelude::BASE64_STANDARD.encode(&format!("{}\n{}", session_id, account_id));
        let body = CustomData3Request { custom_data_3: b64 };
        self.auth
            .patch(&format!(
                "https://m.np.playstation.com/api/sessionManager/v2/partySessions/{}/members/me",
                session_id
            ))
            .await?
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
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

    pub async fn get_party(&self, session_id: &str) -> Result<Party> {
        let response: PartyResponseRaw = self
            .auth
            .get("https://m.np.playstation.com/api/sessionManager/v2/partySessions")
            .await?
            .query(&[("view", "v3")])
            .header("X-PSN-SESSION-MANAGER-SESSION-IDS", session_id)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        Ok(Party::from(
            response.parties.get(0).context("Party not found")?.clone(),
        ))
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
            url,
            keep_alive_interval: Duration::from_millis(
                response.keep_alive_status.client_keep_alive_interval,
            ),
        })
    }
}

impl PsnClient<Disconnected> {
    pub async fn from_auth(auth: Authenticator) -> Result<Self> {
        let account_response: MyAccountResponse =
            auth.get(MY_ACCOUNT_URL).await?.send().await?.json().await?;

        Ok(Self {
            auth,
            account_id: account_response.account_id,
            state: Disconnected,
        })
    }

    pub async fn connect_ws(self) -> Result<PsnClient<Connected>> {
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

        let push_client = PushClient::connect(
            response,
            &self.auth.get_pairs().await.access_token.token,
            self.account_id.parse::<u64>()?,
            fetch.keep_alive_interval,
        )
        .await?;

        Ok(PsnClient {
            auth: self.auth,
            account_id: self.account_id,
            state: Connected {
                client: push_client,
            },
        })
    }
}

impl PsnClient<Connected> {
    async fn send_join_request(&self, session_id: &str, mute: bool) -> Result<Response> {
        Ok(self
            .auth
            .post(&build_member_party_session_url(&session_id))
            .await?
            .json(&build_session_post(build_data4(mute)))
            .send()
            .await?)
    }

    pub async fn join_party(self, session_id: String) -> Result<PsnClient<VcConnected>> {
        self.state
            .client
            .change_keep_alive_type(KeepAliveType::VoiceChat)
            .await?;
        let result = self
            .send_join_request(&session_id, false)
            .await?
            .error_for_status();

        if let Some(err) = result.err() {
            self.state
                .client
                .change_keep_alive_type(KeepAliveType::Idle)
                .await?;
            return Err(err.into());
        }

        let members = self.get_party(&session_id).await?.members;
        members.iter().all(|m| m.is_known()).ok_or(anyhow!(
            "Error during joining party: at least one of the member is anonymous, can't connect"
        ))?;
        for member in &members {
            if let Known {
                account_id,
                online_id: _,
                platform: _,
            } = member
            {
                self.send_custom_data3(&session_id, account_id).await?;
            }
        }

        let handler = tokio::spawn(async move {});

        Ok(PsnClient {
            auth: self.auth,
            account_id: self.account_id,
            state: VcConnected {
                handler,
                client: self.state.client,
                session_id,
            },
        })
    }
}

impl PsnClient<VcConnected> {
    async fn send_leave_request(&self) -> Result<Response> {
        Ok(self
            .auth
            .delete(&build_member_party_session_url(&self.state.session_id))
            .await?
            .send()
            .await?)
    }

    pub async fn leave_party(self) -> Result<PsnClient<Connected>> {
        self.state
            .client
            .change_keep_alive_type(KeepAliveType::Idle)
            .await?;
        self.send_leave_request().await?;
        self.state.handler.abort();

        Ok(PsnClient {
            auth: self.auth,
            account_id: self.account_id,
            state: Connected {
                client: self.state.client,
            },
        })
    }
}

impl<State: HasPushClient> PsnClient<State> {
    pub async fn next(&mut self) -> Result<Push> {
        self.state.push_client_ref_mut().next().await
    }
}
