use crate::config::Config;
use anyhow::{Context, Result, anyhow};
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Clone)]
pub struct MimoClient {
    http: reqwest::Client,
    config: Config,
}

impl MimoClient {
    pub fn new(config: Config) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent("mimo-image-reader-rs/0.1")
            .timeout(Duration::from_secs(120))
            .build()
            .context("failed to build HTTP client")?;

        Ok(Self { http, config })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    pub async fn describe_image(
        &self,
        image_data: String,
        media_type: &str,
        prompt: &str,
        max_tokens: u32,
    ) -> Result<String> {
        let body = json!({
            "model": self.config.image_model,
            "max_tokens": max_tokens,
            "messages": [{
                "role": "user",
                "content": [
                    {
                        "type": "image",
                        "source": {
                            "type": "base64",
                            "media_type": media_type,
                            "data": image_data
                        }
                    },
                    {"type": "text", "text": prompt}
                ]
            }]
        });

        let response = self
            .http
            .post(format!("{}/v1/messages", self.config.base_url))
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .await
            .context("request to MiMo failed")?;

        let status = response.status();
        let text = response
            .text()
            .await
            .context("reading MiMo response failed")?;
        if !status.is_success() {
            return Err(anyhow!("MiMo returned {status}: {text}"));
        }

        let payload: Value =
            serde_json::from_str(&text).with_context(|| format!("invalid MiMo JSON: {text}"))?;
        extract_text(&payload).ok_or_else(|| anyhow!("MiMo response contained no text"))
    }
}

pub fn extract_text(payload: &Value) -> Option<String> {
    let mut chunks = Vec::new();
    if let Some(content) = payload.get("content").and_then(Value::as_array) {
        for block in content {
            if block.get("type").and_then(Value::as_str) == Some("text")
                && let Some(text) = block.get("text").and_then(Value::as_str)
            {
                chunks.push(text.to_string());
            }
        }
    } else if let Some(text) = payload.get("content").and_then(Value::as_str) {
        chunks.push(text.to_string());
    }

    if chunks.is_empty() {
        None
    } else {
        Some(chunks.join("\n"))
    }
}
