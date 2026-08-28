use crate::AppState;
use axum::Error;
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::sync::Arc;

pub async fn proxy(State(state): State<Arc<AppState>>, request: Request<Body>) -> Response {
    if request.method() != Method::POST {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }

    let (parts, body) = request.into_parts();
    let raw = match to_bytes(body, usize::MAX).await {
        Ok(raw) => raw,
        Err(error) => return json_error(StatusCode::BAD_REQUEST, error.to_string()),
    };

    let mut payload: Value = match serde_json::from_slice(&raw) {
        Ok(payload) => payload,
        Err(error) => return json_error(StatusCode::BAD_REQUEST, error.to_string()),
    };

    if has_image_content(&payload) {
        payload["model"] = json!(state.mimo.config().image_model);
    } else if payload.get("model").is_none() {
        payload["model"] = json!(state.mimo.config().text_model);
    }

    let mut headers = HeaderMap::new();
    headers.insert("content-type", HeaderValue::from_static("application/json"));
    headers.insert("accept", HeaderValue::from_static("application/json"));
    if let Some(version) = parts.headers.get("anthropic-version") {
        headers.insert("anthropic-version", version.clone());
    } else {
        headers.insert("anthropic-version", HeaderValue::from_static("2023-06-01"));
    }

    if let Some(api_key) = parts.headers.get("x-api-key") {
        headers.insert("x-api-key", api_key.clone());
    } else {
        let api_key = HeaderValue::from_str(&state.mimo.config().api_key)
            .expect("configured API key is a valid header");
        headers.insert("x-api-key", api_key);
    }

    let target = format!("{}{}", state.mimo.config().base_url, parts.uri);
    let response = match state
        .mimo
        .http()
        .post(target)
        .headers(headers)
        .json(&payload)
        .send()
        .await
    {
        Ok(response) => response,
        Err(error) => return json_error(StatusCode::BAD_GATEWAY, error.to_string()),
    };

    let status = response.status();
    let upstream_headers = response.headers().clone();
    let stream = response
        .bytes_stream()
        .map(|result| result.map_err(Error::new));
    let mut response = Response::builder()
        .status(status)
        .body(Body::from_stream(stream))
        .expect("stream response is valid");

    let response_headers = response.headers_mut();
    for (name, value) in upstream_headers.iter() {
        let lower = name.as_str().to_ascii_lowercase();
        if lower == "content-length" || lower == "transfer-encoding" || lower == "connection" {
            continue;
        }
        response_headers.insert(name.clone(), value.clone());
    }

    response
}

pub fn has_image_content(payload: &Value) -> bool {
    let Some(messages) = payload.get("messages").and_then(Value::as_array) else {
        return false;
    };

    messages
        .iter()
        .filter_map(|message| message.get("content"))
        .any(|content| match content {
            Value::Array(blocks) => blocks
                .iter()
                .any(|block| block.get("type").and_then(Value::as_str) == Some("image")),
            Value::Object(_) => content.get("type").and_then(Value::as_str) == Some("image"),
            _ => false,
        })
}

fn json_error(status: StatusCode, message: String) -> Response {
    let body = json!({"error": {"type": "proxy_error", "message": message}});
    (status, axum::Json(body)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nested_image_block() {
        let payload = json!({
            "messages":[{"content":[{"type":"image","source":{"type":"base64"}}]}]
        });
        assert!(has_image_content(&payload));
    }

    #[test]
    fn text_only_request_is_not_routed() {
        let payload = json!({"messages":[{"content":[{"type":"text","text":"hi"}]}]});
        assert!(!has_image_content(&payload));
    }
}
