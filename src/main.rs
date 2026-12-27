mod api;
mod consts;
mod models;
mod storage;
mod utils;

use std::time::Duration;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use cpal::{
    SampleFormat,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use reqwest_websocket::Message;
use tabled::{Table, Tabled};
use tokio::time;

use crate::{
    api::{Authenticator, PsnClient, push_client::Push},
    consts::DATA_PATH,
    models::Party,
    storage::Storage,
};

#[derive(Parser)]
#[command(version, about = "Playstation client in rust")]
struct Cli {
    #[command(subcommand)]
    commands: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Auth {
        #[command(subcommand)]
        actions: AuthCommands,
    },
    Party {
        #[command(subcommand)]
        actions: PartyCommands,
    },
}

#[derive(Subcommand)]
enum AuthCommands {
    Connect {
        #[command(flatten)]
        source: ConnectSource,
    },
}

#[derive(Subcommand)]
enum PartyCommands {
    List,
    Join { session_id: String },
}

#[derive(Args)]
#[group(required = true, multiple = false)]
struct ConnectSource {
    #[arg(long)]
    npsso: Option<String>,
    #[arg(long)]
    refresh: Option<String>,
}

#[derive(Tabled)]
struct PartyRow {
    #[tabled(rename = "Session ID")]
    session_id: String,
    #[tabled(rename = "Owner")]
    owner: String,
    #[tabled(rename = "Max members")]
    max_member: u64,
    #[tabled(rename = "Members")]
    members: String,
}

async fn client_from_storage(storage: &Storage) -> Result<PsnClient> {
    let data = storage
        .load()
        .context("Credentials file missing (not connected?)")?;
    let auth = Authenticator::from_tokens(data)?;
    let client = PsnClient::from_auth(auth).await?;

    Ok(client)
}

async fn auth_from_source(source: &ConnectSource) -> Result<Authenticator> {
    let mut auth_opt = None;
    if let Some(npsso) = &source.npsso {
        auth_opt = Some(Authenticator::from_npsso(npsso).await?);
    } else if let Some(refresh_token) = &source.refresh {
        auth_opt = Some(Authenticator::from_refresh(refresh_token).await?);
    }
    Ok(auth_opt.unwrap())
}

#[allow(dead_code)]
async fn get_stream() -> Result<()> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .context("Default device not found")?;
    println!("Using {}", device);

    let config = device.default_input_config()?;
    println!(
        "Config : {} Hz, {} canal(aux), format {:?}",
        config.sample_rate(),
        config.channels(),
        config.sample_format()
    );

    let err_fn = |err| eprintln!("Erreur audio : {err}");

    let stream = match config.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            config.into(),
            move |data: &[f32], _| {
                let sum: f32 = data.iter().map(|s| s * s).sum();
                let rms = (sum / data.len().max(1) as f32).sqrt();
                if rms > 0.0 {
                    println!("{}", rms);
                }
            },
            err_fn,
            None,
        )?,
        SampleFormat::I16 => device.build_input_stream(
            config.into(),
            move |data: &[i16], _| {
                let sum: f32 = data
                    .iter()
                    .map(|&s| {
                        let f = s as f32 / i16::MAX as f32;
                        f * f
                    })
                    .sum();
                let rms = (sum / data.len().max(1) as f32).sqrt();
                if rms > 0.0 {
                    println!("{}", rms);
                }
            },
            err_fn,
            None,
        )?,
        other => return Err(anyhow::anyhow!("Format non géré : {other:?}")),
    };

    println!("Playing");
    stream.play()?;

    Ok(())
}

fn table_from_partys(partys: &Vec<Party>) -> Table {
    let rows: Vec<_> = partys
        .iter()
        .map(|party| PartyRow {
            session_id: party.session_id.clone(),
            owner: party.owner.get_name(),
            max_member: party.max_member,
            members: party
                .members
                .iter()
                .map(|member| member.get_name())
                .collect::<Vec<_>>()
                .join(" - "),
        })
        .collect();

    Table::new(rows)
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let storage = Storage::new(DATA_PATH.join("auth.json"));

    match cli.commands {
        Commands::Auth { actions } => match actions {
            AuthCommands::Connect { source } => {
                let auth = auth_from_source(&source).await?;

                storage.save(&auth.get_pairs().await)?;
                println!("Credentials save successfully");
            }
        },
        Commands::Party { actions } => match actions {
            PartyCommands::List => {
                let client = client_from_storage(&storage).await?;
                let partys = client.list_partys().await?;
                let rows = table_from_partys(&partys);

                println!("{}", rows);
            }
            PartyCommands::Join { session_id } => {
                println!("Connecting {}", session_id);
                let mut client = client_from_storage(&storage).await?;
                client.connect_ws().await?;
                while let Some(Push::Message(msg)) = client.next().await {
                    println!("{}", msg);
                }
                println!("Disconnected");
            }
        },
    }

    Ok(())
}
