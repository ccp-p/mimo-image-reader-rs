## Build Commands

- `cargo fmt`
- `cargo test`
- `cargo build --release`

Runtime config comes from environment variables. `MIMO_API_KEY` is required
for image description; `MIMO_BASE_URL`, `MIMO_IMAGE_MODEL`, and
`MIMO_TEXT_MODEL` have local defaults.

## Architecture

```text
MCP client / generic Anthropic client
        |
        v
axum HTTP server (single port)
  /mcp      -> stateless JSON-RPC MCP endpoint
  /health   -> status JSON
  fallback  -> Anthropic-compatible proxy

MCP tool call
        |
        v
MimoClient -> MiMo Anthropic-compatible /v1/messages
```

## Key Patterns

- `Config::from_env` owns endpoint and model names.
- `MimoClient` owns all HTTP calls to the upstream provider.
- `McpState::handle_message` owns JSON-RPC semantics.
- `proxy` rewrites only the model when the request contains image content.

## How to Add a New MCP Tool

1. Add a definition in `mcp::tools`.
2. Add a match arm in `mcp::handle_tools_call`.
3. Implement the handler and add a focused unit test.

## Project Boundary

This is an explicitly personal-use deployment. Authentication is out of scope
by design; do not add auth, audit logs, or threat-model work unless asked.
