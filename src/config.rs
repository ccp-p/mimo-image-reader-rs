use anyhow::{Context, Result};

#[derive(Clone, Debug)]
pub struct Config {
    pub api_key: String,
    pub base_url: String,
    pub image_model: String,
    pub text_model: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("MIMO_API_KEY")
            .context("MIMO_API_KEY is required")?
            .trim()
            .to_string();

        Ok(Self {
            api_key,
            base_url: std::env::var("MIMO_BASE_URL")
                .unwrap_or_else(|_| "https://token-plan-cn.xiaomimimo.com/anthropic".to_string())
                .trim_end_matches('/')
                .to_string(),
            image_model: std::env::var("MIMO_IMAGE_MODEL")
                .unwrap_or_else(|_| "mimo-v2.5".to_string()),
            text_model: std::env::var("MIMO_TEXT_MODEL")
                .unwrap_or_else(|_| "mimo-v2.5-pro".to_string()),
        })
    }
}
