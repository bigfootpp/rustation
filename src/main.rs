mod api;
mod authenticator;
mod consts;
mod models;
mod storage;
mod utils;

use anyhow::{Context, Result};
use authenticator::Authenticator;
use clap::{Args, Parser, Subcommand};

use crate::{api::PsnClient, consts::DATA_PATH, storage::Storage};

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

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let storage = Storage::new(DATA_PATH.join("auth.json"));

    match cli.commands {
        Commands::Auth { actions } => match actions {
            AuthCommands::Connect { source } => {
                let mut auth_opt = None;
                if let Some(npsso) = source.npsso {
                    auth_opt = Some(Authenticator::from_npsso(&npsso).await?);
                } else if let Some(refresh_token) = source.refresh {
                    auth_opt = Some(Authenticator::from_refresh(&refresh_token).await?);
                }

                if let Some(auth) = auth_opt {
                    storage.save(&auth.get_pairs().await)?;
                    println!("Credentials save successfully");
                }
            }
        },
        Commands::Party { actions } => match actions {
            PartyCommands::List => {
                let data = storage
                    .load()
                    .context("Credentials file missing (not connected?)")?;
                let auth = Authenticator::from_tokens(data)?;
                let client = PsnClient::new(auth);
                let response = client.list_partys().await?;

                println!("Active partys:");
                println!("{:?}", response);
            }
        },
    }

    Ok(())
}
