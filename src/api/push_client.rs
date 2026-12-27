use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
use reqwest_websocket::{Message, UpgradeResponse, WebSocket};
use tokio::{
    sync::{Mutex, mpsc},
    task::JoinHandle,
    time,
};

use crate::api::pushcl::{Auth, HelloMessage, HelloResponse, KeepAliveMessage, KeepAliveUpdate};

fn validate_hello_response(response: &HelloResponse) -> Result<()> {
    if response.return_code == 0 {
        Ok(())
    } else {
        Err(anyhow::anyhow!(format!(
            "Return with error {}",
            response.return_code
        )))
    }
}

async fn send_hello_message(ws: &mut WebSocket, access: &str, account_id: u64) -> Result<()> {
    let body = HelloMessage {
        version: "3.0".to_string(),
        method: 1003,
        tran_id: "0".to_string(),
        account_id: account_id,
        status: "active".to_string(),
        auth: Auth {
            access_token: access.to_string(),
        },
    };

    let json = serde_json::to_string(&body)?;
    ws.send(Message::Text(json)).await?;
    Ok(())
}

#[derive(Debug)]
pub enum Push {
    Message(String),
    Disconnect,
}

pub enum KeepAliveType {
    Idle,
    VoiceChat,
}

impl KeepAliveType {
    pub fn get_keep_alive_id(&self) -> u64 {
        match self {
            Self::Idle => 6,
            Self::VoiceChat => 3,
        }
    }
}

type WsSink = SplitSink<WebSocket, Message>;

pub struct PushClient {
    counter: AtomicU64,
    wx: Arc<Mutex<WsSink>>,
    rx: Mutex<mpsc::Receiver<Push>>,
    keep_alive_task: JoinHandle<()>,
    dispatcher_task: JoinHandle<()>,
}

impl PushClient {
    pub async fn connect(
        response: UpgradeResponse,
        access: &str,
        account_id: u64,
        interval_duration: Duration,
    ) -> Result<Self> {
        let mut ws = response.into_websocket().await?;

        send_hello_message(&mut ws, access, account_id).await?;
        let response = ws.next().await.context("Connection got closed")??;
        if let Message::Text(text) = response {
            let hello_response: HelloResponse = serde_json::from_str(&text)?;
            validate_hello_response(&hello_response)?;
        } else {
            return Err(anyhow::anyhow!(
                "Wrong hello response format, got {:?}",
                response
            ));
        }

        let (ws_send, mut ws_read) = ws.split();
        let (sender, receiver) = mpsc::channel::<Push>(100);

        let ws_tx = Arc::new(Mutex::new(ws_send));
        let ws_tx_ref = ws_tx.clone();

        let interval = Arc::new(Mutex::new(interval_duration));
        let interval_ref1 = interval.clone();

        let keep_alive_task: JoinHandle<()> = tokio::spawn(async move {
            loop {
                let interval_lock = interval.lock().await;
                let interval_clone = interval_lock.clone();
                drop(interval_lock);
                println!("Sleeping {:.3}s", interval_clone.as_secs_f32());
                time::sleep(interval_clone).await;
                let _ = ws_tx_ref
                    .lock()
                    .await
                    .send(Message::Ping(vec![].into()))
                    .await;
            }
        });

        let dispatcher_task: JoinHandle<()> = tokio::spawn(async move {
            while let Some(message) = ws_read.next().await {
                match message {
                    Ok(Message::Text(text)) => {
                        if let Ok(response) = serde_json::from_str::<KeepAliveUpdate>(&text) {
                            let mut interval = interval_ref1.lock().await;
                            *interval = Duration::from_millis(
                                response.keep_alive_status.client_keep_alive_interval,
                            );
                            println!(
                                "Interval changed to {:.3}s",
                                Duration::from_millis(
                                    response.keep_alive_status.client_keep_alive_interval
                                )
                                .as_secs_f32()
                            )
                        } else {
                            if let Err(_) = sender.send(Push::Message(text)).await {
                                break;
                            }
                        }
                    }
                    Ok(Message::Close { code: _, reason: _ }) | Err(_) => {
                        let _ = sender.send(Push::Disconnect).await;
                        break;
                    }
                    _ => {}
                }
            }
        });

        Ok(Self {
            // 1 cuz of the hello message
            counter: AtomicU64::new(1),
            wx: ws_tx,
            rx: Mutex::new(receiver),
            keep_alive_task: keep_alive_task,
            dispatcher_task: dispatcher_task,
        })
    }

    pub async fn next(&self) -> Result<Push> {
        self.rx.lock().await.recv().await.context("Disconnected")
    }

    pub async fn change_keep_alive_type(&self, ka_type: &KeepAliveType) -> Result<()> {
        let id = self.counter.fetch_add(1, Ordering::Relaxed);
        let message = KeepAliveMessage {
            version: "3.0".to_string(),
            method: 1007,
            tran_id: id.to_string(),
            keep_alive_status_type: ka_type.get_keep_alive_id(),
        };
        let _ = self
            .wx
            .lock()
            .await
            .send(Message::Text(serde_json::to_string(&message).unwrap()))
            .await?;
        Ok(())
    }
}

impl Drop for PushClient {
    fn drop(&mut self) {
        self.keep_alive_task.abort();
        self.dispatcher_task.abort();
    }
}
