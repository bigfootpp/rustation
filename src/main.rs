mod authenticator;
mod consts;
mod storage;
mod utils;

use anyhow::Result;
use authenticator::Authenticator;
use clap::{Args, Parser, Subcommand};

use crate::{
    consts::DATA_PATH,
    storage::{AuthData, Storage},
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
}

#[derive(Subcommand)]
enum AuthCommands {
    Connect {
        #[command(flatten)]
        source: ConnectSource,
    },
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

    match cli.commands {
        Commands::Auth { actions } => match actions {
            AuthCommands::Connect { source } => {
                let storage = Storage::new(DATA_PATH.join("auth.json"));
                let mut auth_opt = None;
                if let Some(npsso) = source.npsso {
                    auth_opt = Some(Authenticator::from_npsso(&npsso).await?);
                } else if let Some(refresh_token) = source.refresh {
                    auth_opt = Some(Authenticator::from_refresh(&refresh_token).await?);
                }

                if let Some(auth) = auth_opt {
                    storage.save(&AuthData {
                        refresh: auth.get_refresh_token().clone(),
                        access: auth.get_access_token().clone(),
                    })?;
                    println!("Credentials save successfully");
                }
            }
        },
    }

    Ok(())
}
