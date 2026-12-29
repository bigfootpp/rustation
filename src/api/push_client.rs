use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
use reqwest_websocket::{Message, UpgradeResponse, WebSocket};
use tokio::{
    sync::{Mutex, mpsc, watch},
    task::JoinHandle,
    time,
};

use crate::raw::{
    push_message::PushNotification,
    pushcl::{Auth, HelloMessage, HelloResponse, KeepAliveMessage, KeepAliveUpdate},
};

type MessageType = PushNotification;

async fn send_hello_message(ws: &mut WebSocket, access: &str, account_id: u64) -> Result<()> {
    let body = HelloMessage {
        version: "3.0".to_string(),
        method: 1003,
        tran_id: "0".to_string(),
        account_id,
        status: "active".to_string(),
        auth: Auth {
            access_token: access.to_string(),
        },
    };

    ws.send(Message::Text(serde_json::to_string(&body)?))
        .await?;
    Ok(())
}

#[derive(Debug)]
pub enum Push {
    Message(PushNotification),
    Disconnect,
}

#[derive(Clone, Copy)]
pub enum KeepAliveType {
    Idle = 6,
    VoiceChat = 3,
}

type WsSink = SplitSink<WebSocket, Message>;

pub struct PushClient {
    counter: AtomicU64,
    ws_tx: Arc<Mutex<WsSink>>,
    rx: mpsc::Receiver<Push>,
    keep_alive_task: JoinHandle<()>,
    dispatcher_task: JoinHandle<()>,
    disconnect_rx: watch::Receiver<bool>,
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
        let Message::Text(text) = response else {
            bail!("Wrong hello response format, got {response:?}");
        };

        let hello_response: HelloResponse = serde_json::from_str(&text)?;
        ensure!(
            hello_response.return_code == 0,
            "Return with error {}",
            hello_response.return_code
        );

        let (ws_send, mut ws_read) = ws.split();
        let (push_tx, push_rx) = mpsc::channel(100);
        let (interval_tx, mut interval_rx) = watch::channel(interval_duration);
        let (disconnect_tx, disconnect_rx) = watch::channel(false);

        let ws_tx = Arc::new(Mutex::new(ws_send));

        let ws_tx_ping = Arc::clone(&ws_tx);
        let keep_alive_task = tokio::spawn(async move {
            loop {
                let interval = *interval_rx.borrow_and_update();
                println!("Sleeping {:.3}s", interval.as_secs_f32());
                match time::timeout(interval, interval_rx.changed()).await {
                    // interval not changed
                    Err(_elapsed) => {
                        if ws_tx_ping
                            .lock()
                            .await
                            .send(Message::Ping(vec![].into()))
                            .await
                            .is_err()
                        {
                            break;
                        }
                    }

                    // interval got changed
                    Ok(Ok(())) => {}

                    // sender destroyed
                    Ok(Err(_closed)) => {
                        break;
                    }
                }
            }
        });

        let ping_abort = keep_alive_task.abort_handle();
        let dispatcher_task = tokio::spawn(async move {
            while let Some(message) = ws_read.next().await {
                match message {
                    Ok(Message::Text(text)) => {
                        if let Ok(update) = serde_json::from_str::<KeepAliveUpdate>(&text) {
                            let new_interval = Duration::from_millis(
                                update.keep_alive_status.client_keep_alive_interval,
                            );
                            println!("Interval changed to {:.3}s", new_interval.as_secs_f32());
                            let _ = interval_tx.send(new_interval);
                        } else if let Ok(data) = serde_json::from_str(&text) {
                            if push_tx.send(Push::Message(data)).await.is_err() {
                                break;
                            }
                        }
                    }
                    Ok(Message::Close { .. }) | Err(_) => {
                        let _ = push_tx.send(Push::Disconnect).await;
                        break;
                    }
                    _ => {}
                }
            }

            ping_abort.abort();
            let _ = disconnect_tx.send(true);
        });

        Ok(Self {
            // hello message already use 0
            counter: AtomicU64::new(1),
            ws_tx,
            rx: push_rx,
            keep_alive_task,
            dispatcher_task,
            disconnect_rx,
        })
    }

    pub async fn next(&mut self) -> Result<Push> {
        self.rx.recv().await.context("Disconnected")
    }

    pub fn is_connected(&self) -> bool {
        !self.dispatcher_task.is_finished()
    }

    pub async fn wait_for_disconnected(self) -> () {
        let mut rx = self.disconnect_rx.clone();
        let _ = rx.wait_for(|disconnected| *disconnected).await;
    }

    pub async fn change_keep_alive_type(&self, ka_type: KeepAliveType) -> Result<()> {
        let id = self.counter.fetch_add(1, Ordering::Relaxed);
        let message = KeepAliveMessage {
            version: "3.0".to_string(),
            method: 1007,
            tran_id: id.to_string(),
            keep_alive_status_type: ka_type as u64,
        };

        let json = serde_json::to_string(&message)?;
        self.ws_tx.lock().await.send(Message::Text(json)).await?;
        Ok(())
    }
}

impl Drop for PushClient {
    fn drop(&mut self) {
        self.keep_alive_task.abort();
        self.dispatcher_task.abort();
    }
}
