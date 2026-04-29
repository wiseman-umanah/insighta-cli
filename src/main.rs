mod auth;
mod client;
mod credentials;
mod output;
mod pkce;
mod profiles;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "insighta")]
#[command(about = "Insighta Labs+ CLI")]
struct Cli {
    #[arg(
        long,
        env = "INSIGHTA_API_URL",
        default_value = "http://localhost:3000"
    )]
    api_url: String,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Login,
    Logout,
    Whoami,
    Profiles {
        #[command(subcommand)]
        command: profiles::ProfilesCommand,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Login => auth::login(&cli.api_url).await,
        Command::Logout => auth::logout(&cli.api_url).await,
        Command::Whoami => auth::whoami().await,
        Command::Profiles { command } => profiles::run(&cli.api_url, command).await,
    }
}
