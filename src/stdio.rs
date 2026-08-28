use crate::mcp::McpState;
use crate::{Config, mimo::MimoClient};
use anyhow::Result;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

pub async fn run(config: Config) -> Result<()> {
    let mimo = MimoClient::new(config)?;
    let state = McpState::new(mimo);
    let mut stdout = tokio::io::stdout();
    let stdin = tokio::io::stdin();
    let mut lines = BufReader::new(stdin).lines();

    while let Some(line) = lines.next_line().await? {
        if line.trim().is_empty() {
            continue;
        }

        match serde_json::from_str::<Value>(&line) {
            Ok(message) => {
                if let Some(response) = state.handle_message(&message).await {
                    let encoded = serde_json::to_string(&response)?;
                    stdout.write_all(encoded.as_bytes()).await?;
                    stdout.write_all(b"\n").await?;
                    stdout.flush().await?;
                }
            }
            Err(error) => {
                let response = json!({
                    "jsonrpc":"2.0",
                    "id":null,
                    "error":{"code":-32700,"message":error.to_string()}
                });
                let encoded = serde_json::to_string(&response)?;
                stdout.write_all(encoded.as_bytes()).await?;
                stdout.write_all(b"\n").await?;
                stdout.flush().await?;
            }
        }
    }

    Ok(())
}
