use crate::mcp::McpState;
use crate::proxy;
use crate::{AppState, Config, mimo::MimoClient};
use anyhow::{Context, Result};
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use axum::{Json, Router};
use serde_json::{Value, json};
use std::sync::Arc;

pub async fn run(config: Config, host: String, port: u16) -> Result<()> {
    let mimo = MimoClient::new(config)?;
    let state = Arc::new(AppState {
        mcp: McpState::new(mimo.clone()),
        mimo,
    });

    let app = Router::new()
        .route("/", get(status))
        .route("/health", get(status))
        .route("/mcp", any(mcp_endpoint))
        .fallback(any(proxy::proxy))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind((host.as_str(), port))
        .await
        .with_context(|| format!("failed to bind {host}:{port}"))?;
    println!("MCP HTTP listening on http://{host}:{port}/mcp");
    println!("Anthropic-compatible proxy listening on http://{host}:{port}/v1/messages");

    axum::serve(listener, app).await?;
    Ok(())
}

async fn status(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "mimo-image-reader-rs",
        "mcp": "/mcp",
        "proxy": "/v1/messages",
        "models": {
            "text": state.mimo.config().text_model,
            "image": state.mimo.config().image_model
        }
    }))
}

async fn mcp_endpoint(State(state): State<Arc<AppState>>, method: Method, body: Body) -> Response {
    if method != Method::POST {
        return (
            StatusCode::METHOD_NOT_ALLOWED,
            Json(json!({
                "jsonrpc":"2.0",
                "id":null,
                "error":{"code":-32601,"message":"MCP HTTP requires POST"}
            })),
        )
            .into_response();
    }

    let raw = match to_bytes(body, usize::MAX).await {
        Ok(raw) => raw,
        Err(error) => {
            return rpc_error(
                Value::Null,
                -32700,
                error.to_string(),
                StatusCode::BAD_REQUEST,
            );
        }
    };

    let message: Value = match serde_json::from_slice(&raw) {
        Ok(message) => message,
        Err(error) => {
            return rpc_error(
                Value::Null,
                -32700,
                error.to_string(),
                StatusCode::BAD_REQUEST,
            );
        }
    };

    if let Value::Array(messages) = message {
        let mut responses = Vec::new();
        for message in messages {
            if let Some(response) = state.mcp.handle_message(&message).await {
                responses.push(response);
            }
        }

        return if responses.is_empty() {
            StatusCode::NO_CONTENT.into_response()
        } else {
            (StatusCode::OK, Json(Value::Array(responses))).into_response()
        };
    }

    match state.mcp.handle_message(&message).await {
        Some(response) => (StatusCode::OK, Json(response)).into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}

fn rpc_error(id: Value, code: i32, message: String, status: StatusCode) -> Response {
    (
        status,
        Json(json!({
            "jsonrpc":"2.0",
            "id":id,
            "error":{"code":code,"message":message}
        })),
    )
        .into_response()
}
