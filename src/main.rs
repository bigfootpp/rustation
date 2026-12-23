mod authenticator;
mod consts;
mod utils;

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
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.commands {
        Commands::Auth { actions } => match actions {
            AuthCommands::Login { source } => {
                let npsso = source.npsso.unwrap();
                let auth = Authenticator::from_npsso(&npsso).await?;
                println!("Generated refresh token {}", auth.get_refresh_token().token)
            }
        },
    }

    Ok(())
}
