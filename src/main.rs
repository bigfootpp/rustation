mod authenticator;
mod consts;
mod utils;

use std::io::Bytes;

use anyhow::Result;
use authenticator::Authenticator;
use clap::{Args, Parser, Subcommand};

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
    Login {
        #[command(flatten)]
        source: LoginSource,
    },
}

#[derive(Args)]
#[group(required = true, multiple = false)]
struct LoginSource {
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
            AuthCommands::Login { source } => {
                if let Some(npsso) = source.npsso {
                    let auth = Authenticator::from_npsso(&npsso).await?;
                    println!("--- refresh token:\n{}", auth.get_refresh_token().token)
                } else if let Some(refresh_token) = source.refresh {
                    let auth = Authenticator::from_refresh(&refresh_token).await?;
                    println!("--- access token:\n{}", auth.get_access_token().token)
                }
            }
        },
    }

    Ok(())
}
