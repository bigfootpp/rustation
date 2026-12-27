use std::{sync::Arc, time::Duration};

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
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

pub struct PushClient {
    rx: mpsc::Receiver<String>,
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
            return Err(anyhow::anyhow!("Wrong hello response format"));
        }

        let (mut ws_tx, mut ws_rx) = ws.split();
        let (tx, rx) = mpsc::channel::<String>(100);

        let interval = Arc::new(Mutex::new(interval_duration));
        let interval_ref1 = interval.clone();

        let keep_alive_task: JoinHandle<()> = tokio::spawn(async move {
            let tran_id: u64 = 1;
            loop {
                let interval_lock = interval.lock().await;
                let interval_clone = interval_lock.clone();
                drop(interval_lock);
                println!("Sleeping {:.3}s", interval_clone.as_secs_f32());
                time::sleep(interval_clone).await;
                let message = KeepAliveMessage {
                    version: "3.0".to_string(),
                    method: 1007,
                    tran_id: tran_id.to_string(),
                    keep_alive_status_type: 6,
                };
                let _ = ws_tx
                    .send(Message::Text(serde_json::to_string(&message).unwrap()))
                    .await;
            }
        });

        let dispatcher_task: JoinHandle<()> = tokio::spawn(async move {
            while let Some(message) = ws_rx.next().await {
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
                            let _ = tx.send(text).await;
                        }
                    }
                    Ok(Message::Close { code: _, reason: _ }) | Err(_) => {
                        break;
                    }
                    _ => {}
                }
            }
        });

        Ok(Self {
            rx: rx,
            keep_alive_task: keep_alive_task,
            dispatcher_task: dispatcher_task,
        })
    }

    pub async fn next(&mut self) -> Result<String> {
        self.rx.recv().await.context("Not connected")
    }
}

impl Drop for PushClient {
    fn drop(&mut self) {
        self.keep_alive_task.abort();
        self.dispatcher_task.abort();
    }
}
