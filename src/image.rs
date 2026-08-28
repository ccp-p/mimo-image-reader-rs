use anyhow::{Context, Result, anyhow};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub fn normalize_path(input: &str) -> PathBuf {
    let trimmed = input.trim().trim_matches('"').trim_matches('\'');
    let expanded = if let Some(rest) = trimmed.strip_prefix("~/") {
        dirs::home_dir()
            .map(|home| home.join(rest))
            .unwrap_or_else(|| PathBuf::from(trimmed))
    } else if trimmed == "~" {
        dirs::home_dir().unwrap_or_else(|| PathBuf::from(trimmed))
    } else {
        PathBuf::from(trimmed)
    };

    match expanded.canonicalize() {
        Ok(path) => path,
        Err(_) => expanded,
    }
}

pub fn detect_media_type(path: &Path, data: &[u8]) -> String {
    let guessed = mime_guess::from_path(path).first_raw().unwrap_or_default();
    if guessed.starts_with("image/") {
        return guessed.to_string();
    }

    if data.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        "image/png".to_string()
    } else if data.starts_with(&[0xff, 0xd8, 0xff]) {
        "image/jpeg".to_string()
    } else if data.starts_with(b"GIF8") {
        "image/gif".to_string()
    } else if data.starts_with(b"RIFF") && data.len() >= 12 && &data[8..12] == b"WEBP" {
        "image/webp".to_string()
    } else {
        "image/png".to_string()
    }
}

pub fn read_image_file(path: &Path) -> Result<(String, String)> {
    let data = std::fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    let media_type = detect_media_type(path, &data);
    Ok((BASE64.encode(data), media_type))
}

pub fn parse_inline_image(args: &Value) -> Result<(String, String)> {
    let raw = args
        .get("image_data")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("missing required argument: image_data"))?
        .trim();

    if let Some(data_uri) = raw.strip_prefix("data:") {
        let (media, data) = data_uri
            .split_once(";base64,")
            .ok_or_else(|| anyhow!("data URI is not base64"))?;
        return Ok((data.trim().to_string(), media.to_string()));
    }

    let media_type = args
        .get("media_type")
        .and_then(Value::as_str)
        .unwrap_or("image/png")
        .to_string();

    Ok((raw.to_string(), media_type))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_png_and_jpeg_magic() {
        let png = detect_media_type(
            Path::new("x"),
            &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
        );
        let jpeg = detect_media_type(Path::new("x"), &[0xff, 0xd8, 0xff, 0xe0]);
        assert_eq!(png, "image/png");
        assert_eq!(jpeg, "image/jpeg");
    }

    #[test]
    fn parses_data_uri_media_type() {
        let value = serde_json::json!({"image_data": "data:image/webp;base64,AAAA"});
        let (data, media) = parse_inline_image(&value).unwrap();
        assert_eq!(data, "AAAA");
        assert_eq!(media, "image/webp");
    }
}
