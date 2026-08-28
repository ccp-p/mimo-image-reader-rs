mod config;
mod http_server;
mod image;
mod mcp;
mod mimo;
mod proxy;
mod stdio;

use crate::config::Config;
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Clone)]
struct AppState {
    mcp: mcp::McpState,
    mimo: mimo::MimoClient,
}

#[derive(Parser, Debug)]
#[command(
    name = "mimo-image-reader-rs",
    version,
    about = "Generic MiMo image MCP server"
)]
struct Cli {
    #[arg(long, global = true)]
    api_key: Option<String>,
    #[arg(long, global = true)]
    base_url: Option<String>,
    #[arg(long, global = true)]
    image_model: Option<String>,
    #[arg(long, global = true)]
    text_model: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Run the MCP protocol over stdin/stdout.
    Stdio,
    /// Run HTTP MCP and the Anthropic-compatible proxy on one port.
    Serve {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8080)]
        port: u16,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut config = Config::from_env()?;
    if let Some(api_key) = cli.api_key {
        config.api_key = api_key;
    }
    if let Some(base_url) = cli.base_url {
        config.base_url = base_url.trim_end_matches('/').to_string();
    }
    if let Some(image_model) = cli.image_model {
        config.image_model = image_model;
    }
    if let Some(text_model) = cli.text_model {
        config.text_model = text_model;
    }

    match cli.command.unwrap_or(Commands::Serve {
        host: "127.0.0.1".to_string(),
        port: 8080,
    }) {
        Commands::Stdio => stdio::run(config).await,
        Commands::Serve { host, port } => http_server::run(config, host, port).await,
    }
}
