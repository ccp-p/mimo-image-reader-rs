# Vision

## Goal

Port `mimo-image-reader-mcp` to a small Rust binary that works as a generic
MCP server, not a Claude Code-only script. One process should serve:

- local MCP over stdio;
- remote MCP over HTTP for Cloudflare Tunnel;
- an Anthropic-compatible image-routing proxy on the same HTTP port.

## Non-goals

- Authentication, audit trails, multi-tenancy, or hardening.
- Agent-specific launchers or Claude Code installation scripts.
- A full MCP SDK implementation beyond the tool operations needed here.
- Duplicating the original installer workflow.

## Product Shape

Personal devices run one binary with one HTTP port. Cloudflare Tunnel points at
that port and exposes `/mcp` plus the proxy endpoint.
