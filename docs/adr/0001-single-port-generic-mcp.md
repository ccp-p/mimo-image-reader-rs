# ADR-0001: Single-port generic MCP deployment

## Status

Accepted

## Context

The original project starts a stdio MCP server and a background HTTP proxy.
That model assumes a local Agent launcher and requires two ports. The user wants
to deploy on a tablet and expose it through Cloudflare Tunnel without security
controls.

## Decision

1. Keep `stdio` as a first-class transport for locally launched MCP clients.
2. Provide HTTP MCP at `POST /mcp` for tunnel access.
3. Put the Anthropic-compatible proxy in the same axum server as a fallback.
4. Keep the service stateless and unauthenticated by explicit product decision.
5. Do not replicate Claude Code install scripts.

## Consequences

- One tunnel target serves both MCP and direct model requests.
- No process orchestration is needed on the tablet.
- A generic MCP client can use the service without knowing about Claude.
