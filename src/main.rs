mod api;
mod consts;
mod models;
mod storage;
mod utils;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use tabled::{Table, Tabled};

use crate::{
    api::{Authenticator, PsnClient},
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

async fn list_partys(storage: &Storage) -> Result<Vec<Party>> {
    let data = storage
        .load()
        .context("Credentials file missing (not connected?)")?;
    let auth = Authenticator::from_tokens(data)?;
    let client = PsnClient::new(auth);
    let response = client.list_partys().await?;

    Ok(response)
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
                let partys = list_partys(&storage).await?;
                let rows = table_from_partys(&partys);

                println!("{}", rows);
            }
        },
    }

    Ok(())
}
