use std::{collections::HashMap, time::Duration};

use anyhow::{Context, Result, ensure};
use base64::Engine;
use reqwest::Response;
use reqwest_websocket::Upgrade;
use tokio::{
    sync::{mpsc, oneshot},
    task::JoinHandle,
};
use url::Url;

use crate::raw::{
    account::MyAccountResponse,
    party::{CustomData3Request, PartyList, PartyResponseRaw},
    push_message::{PushEvent, PushNotification},
    pushcl::PushClResponse,
    voice_chat::build_session_post,
};
use crate::{
    api::{
        Authenticator,
        push_client::{KeepAliveType, Push, PushClient},
    },
    consts::*,
    models::{Member::Known, *},
};

async fn send_custom_data3(auth: &Authenticator, session_id: &str, account_id: &str) -> Result<()> {
    println!("{}\n{}", session_id, account_id);
    let raw = format!("{session_id}\n{account_id:0>21}\n");
    let b64 = base64::prelude::BASE64_STANDARD.encode(raw);
    let body = CustomData3Request { custom_data_3: b64 };
    auth.patch(&format!(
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

struct PushClFetch {
    keep_alive_interval: Duration,
    url: Url,
}

pub struct Disconnected;
pub struct Connected {
    client: PushClient,
}
pub struct PartyConnected {
    session_id: String,
    tx: mpsc::Sender<Command>,
    handler: JoinHandle<()>,
}

pub struct PsnClient<State = Disconnected> {
    auth: Authenticator,
    account_id: String,
    state: State,
}

impl<State> PsnClient<State> {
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
            response.parties.first().context("Party not found")?.clone(),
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
            .header("X-PSN-APP-TYPE", Platform::PSAPP.get_alternative_name())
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

enum Command {
    Stop {
        to: oneshot::Sender<PushClient>,
    },
    SetKeepAlive(KeepAliveType),
    GetMembers {
        to: oneshot::Sender<HashMap<String, Member>>,
    },
}

enum ActorEvent {
    Push(Result<Push>),
    Cmd(Option<Command>),
}

async fn run_party_actor(
    mut client: PushClient,
    mut rx: mpsc::Receiver<Command>,
    auth: Authenticator,
    session_id: String,
    mut members: HashMap<String, Member>,
) {
    loop {
        // lsp don't work well with select!
        let event = tokio::select! {
            msg = client.next() => ActorEvent::Push(msg),
            cmd = rx.recv() => ActorEvent::Cmd(cmd),
        };

        match event {
            ActorEvent::Push(msg_res) => {
                let Ok(Push::Message(msg)) = msg_res else {
                    continue;
                };
                println!("{:#?}", msg);
                match msg.event {
                    PushEvent::MembersCreated(data) => {
                        let new_members: HashMap<_, _> = data
                            .data
                            .members
                            .into_iter()
                            .map(|m| (m.base.account_id.clone(), Member::from(m.base)))
                            .collect();

                        for account_id in new_members.keys() {
                            let _ = send_custom_data3(&auth, &session_id, account_id).await;
                        }
                        members.extend(new_members);
                    }
                    PushEvent::CustomMessageCreated(data) => {
                        println!("{}", data.data.custom_message.payload)
                    }
                    _ => {}
                }
            }
            ActorEvent::Cmd(Some(Command::SetKeepAlive(kind))) => {
                let _ = client.change_keep_alive_type(kind).await;
            }
            ActorEvent::Cmd(Some(Command::GetMembers { to })) => {
                let _ = to.send(members.clone());
            }
            ActorEvent::Cmd(Some(Command::Stop { to })) => {
                let _ = to.send(client);
                return;
            }
            ActorEvent::Cmd(None) => return,
        }
    }
}

impl PsnClient<Connected> {
    async fn send_join_request(&self, session_id: &str, mute: bool) -> Result<Response> {
        Ok(self
            .auth
            .post(&build_member_party_session_url(session_id))
            .await?
            .json(&build_session_post(build_data4(mute)))
            .send()
            .await?)
    }

    pub async fn join_party(self, session_id: String) -> Result<PsnClient<PartyConnected>> {
        self.state
            .client
            .change_keep_alive_type(KeepAliveType::VoiceChat)
            .await?;

        let result = self
            .send_join_request(&session_id, false)
            .await?
            .error_for_status();

        if let Err(err) = result {
            self.state
                .client
                .change_keep_alive_type(KeepAliveType::Idle)
                .await?;
            return Err(err.into());
        }

        let members = self.get_party(&session_id).await?.members;
        ensure!(
            members.values().all(|m| m.is_known()),
            "Error during joining party: at least one of the member is anonymous, can't connect"
        );
        for member in members.values() {
            if let Known { account_id, .. } = member {
                send_custom_data3(&self.auth, &session_id, account_id).await?;
            }
        }

        let (tx, rx) = mpsc::channel::<Command>(100);
        let handler = tokio::spawn(run_party_actor(
            self.state.client,
            rx,
            self.auth.clone(),
            session_id.clone(),
            members,
        ));

        Ok(PsnClient {
            auth: self.auth,
            account_id: self.account_id,
            state: PartyConnected {
                tx,
                handler,
                session_id,
            },
        })
    }
}

impl PsnClient<PartyConnected> {
    async fn send_leave_request(&self) -> Result<Response> {
        Ok(self
            .auth
            .delete(&build_member_party_session_url(&self.state.session_id))
            .await?
            .send()
            .await?)
    }

    pub async fn get_members(&self) -> Result<HashMap<String, Member>> {
        let (tx, rx) = oneshot::channel();
        self.state
            .tx
            .send(Command::GetMembers { to: tx })
            .await
            .context("Party actor stopped")?;
        Ok(rx.await?)
    }

    pub async fn leave_party(self) -> Result<PsnClient<Connected>> {
        let (tx, rx) = oneshot::channel();
        self.state
            .tx
            .send(Command::Stop { to: tx })
            .await
            .context("Party actor stopped")?;

        let client = rx
            .await
            .context("Failed to retrieve PushClient from actor")?;

        client.change_keep_alive_type(KeepAliveType::Idle).await?;
        self.send_leave_request().await?;

        Ok(PsnClient {
            auth: self.auth,
            account_id: self.account_id,
            state: Connected { client },
        })
    }
}
