# Test Plan

| Area | Test |
| --- | --- |
| MCP handshake | `initialize` preserves protocol version and capabilities |
| Tool discovery | `tools/list` exposes both image tools |
| Tool dispatch | Unknown tool returns a JSON-RPC error |
| Input validation | Missing image path returns invalid params |
| Image routing | Nested Anthropic image content is detected |
| Media detection | PNG and JPEG magic bytes map to correct media types |
| Build quality | `cargo fmt`, `cargo test`, `cargo build --release` |
