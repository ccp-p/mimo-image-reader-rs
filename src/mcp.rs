use crate::image::{normalize_path, parse_inline_image, read_image_file};
use crate::mimo::MimoClient;
use anyhow::{Result, anyhow};
use serde_json::{Value, json};

#[derive(Clone)]
pub struct McpState {
    mimo: MimoClient,
}

impl McpState {
    pub fn new(mimo: MimoClient) -> Self {
        Self { mimo }
    }

    pub async fn handle_message(&self, request: &Value) -> Option<Value> {
        let method = request
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let id = request.get("id")?.clone();

        match method {
            "initialize" => Some(response(
                id,
                json!({
                    "protocolVersion": request
                        .pointer("/params/protocolVersion")
                        .cloned()
                        .unwrap_or_else(|| json!("2024-11-05")),
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "mimo-image-reader-rs", "version": "0.1.0"}
                }),
            )),
            "ping" => Some(response(id, json!({}))),
            "tools/list" => Some(response(id, json!({"tools": tools()}))),
            "tools/call" => Some(self.handle_tools_call(id, request).await),
            "notifications/initialized" | "notifications/cancelled" => None,
            _ => Some(error_response(
                id,
                -32601,
                format!("method not found: {method}"),
            )),
        }
    }

    async fn handle_tools_call(&self, id: Value, request: &Value) -> Value {
        let Some(name) = request.pointer("/params/name").and_then(Value::as_str) else {
            return error_response(id, -32602, "missing params.name".to_string());
        };

        let arguments = request
            .pointer("/params/arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));

        let result = match name {
            "describe_image" => self.describe_file(&arguments).await,
            "describe_image_base64" => self.describe_base64(&arguments).await,
            _ => return error_response(id, -32602, format!("unknown tool: {name}")),
        };

        match result {
            Ok(text) => response(
                id,
                json!({
                    "content": [{"type": "text", "text": text}],
                    "isError": false
                }),
            ),
            Err(error) => response(
                id,
                json!({
                    "content": [{"type": "text", "text": error.to_string()}],
                    "isError": true
                }),
            ),
        }
    }

    async fn describe_file(&self, args: &Value) -> Result<String> {
        let path = args
            .get("image_path")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("missing required argument: image_path"))?;

        let path = normalize_path(path);
        let (data, media_type) = read_image_file(&path)?;
        self.call_describe(args, data, media_type).await
    }

    async fn describe_base64(&self, args: &Value) -> Result<String> {
        let (data, media_type) = parse_inline_image(args)?;
        self.call_describe(args, data, media_type).await
    }

    async fn call_describe(
        &self,
        args: &Value,
        data: String,
        media_type: String,
    ) -> Result<String> {
        let prompt = args
            .get("prompt")
            .and_then(Value::as_str)
            .unwrap_or("请详细描述这张图片的内容，包括文字、布局、颜色等所有可见信息。");
        let max_tokens = args
            .get("max_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(4096) as u32;

        self.mimo
            .describe_image(data, &media_type, prompt, max_tokens)
            .await
    }
}

fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "describe_image",
            "description": "Read a local image file and return a detailed text description using the configured MiMo vision model.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "image_path": {"type": "string", "description": "Absolute path to the image file"},
                    "prompt": {"type": "string", "description": "Optional custom prompt"},
                    "max_tokens": {"type": "integer", "minimum": 1, "default": 4096}
                },
                "required": ["image_path"]
            }
        }),
        json!({
            "name": "describe_image_base64",
            "description": "Describe base64 image data, optionally using a data URI in image_data.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "image_data": {"type": "string", "description": "Base64 image data or a data URI"},
                    "media_type": {"type": "string", "description": "Image MIME type", "default": "image/png"},
                    "prompt": {"type": "string", "description": "Optional custom prompt"},
                    "max_tokens": {"type": "integer", "minimum": 1, "default": 4096}
                },
                "required": ["image_data"]
            }
        }),
    ]
}

fn response(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error_response(id: Value, code: i32, message: String) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> McpState {
        let config = crate::config::Config {
            api_key: "test".to_string(),
            base_url: "https://example.invalid".to_string(),
            image_model: "image".to_string(),
            text_model: "text".to_string(),
        };
        McpState::new(MimoClient::new(config).unwrap())
    }

    #[tokio::test]
    async fn handles_initialize_and_tools_list() {
        let state = state();
        let init = state
            .handle_message(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}))
            .await
            .unwrap();
        assert_eq!(
            init.pointer("/result/protocolVersion"),
            Some(&json!("2024-11-05"))
        );

        let list = state
            .handle_message(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
            .await
            .unwrap();
        let name = list
            .pointer("/result/tools/0/name")
            .unwrap()
            .as_str()
            .unwrap();
        assert_eq!(name, "describe_image");
    }

    #[tokio::test]
    async fn unknown_tool_is_invalid_params() {
        let state = state();
        let message = json!({
            "jsonrpc":"2.0",
            "id":3,
            "method":"tools/call",
            "params":{"name":"nope","arguments":{}}
        });
        let response = state.handle_message(&message).await.unwrap();
        assert_eq!(response.pointer("/error/code"), Some(&json!(-32602)));
    }
}
