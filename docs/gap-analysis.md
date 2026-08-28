# Gap Analysis

| Original behavior | Port decision |
| --- | --- |
| Python stdio MCP tied to Claude Code install instructions | Rust `stdio` subcommand with generic MCP messages |
| Separate Smart Proxy on port 15723 | HTTP fallback proxy on the same port as MCP |
| Image detection and model rewrite in Python | `proxy::has_image_content` and model rewrite in Rust |
| `describe_image` / `describe_image_base64` tools | Preserve both tools and schemas |
| Hard-coded MiMo model and endpoint | Environment/CLI overrides with same defaults |
| Disabled upstream TLS verification | Use normal HTTPS verification; personal-use does not need an insecure toggle |
| Claude-centric README | Personal deployment and Cloudflare Tunnel instructions |

Behavior intentionally preserved: tool names, tool argument names, MiMo API
shape, image model routing, and JSON-RPC results.
