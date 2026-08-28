# MCP Service Spec

## Schema

Runtime fields:

| Field | Source | Default |
| --- | --- | --- |
| `api_key` | `MIMO_API_KEY` or `--api-key` | required |
| `base_url` | `MIMO_BASE_URL` | `https://token-plan-cn.xiaomimimo.com/anthropic` |
| `image_model` | `MIMO_IMAGE_MODEL` | `mimo-v2.5` |
| `text_model` | `MIMO_TEXT_MODEL` | `mimo-v2.5-pro` |

## Types

The HTTP MCP handler accepts one JSON-RPC object or an array of objects.
Requests receive JSON responses. Notifications receive HTTP 204.

Supported operations:

- `initialize`
- `notifications/initialized`
- `ping`
- `tools/list`
- `tools/call`

## Errors

| Case | JSON-RPC result |
| --- | --- |
| Invalid JSON | `-32700` |
| Unknown method | `-32601` |
| Missing tool argument | `-32602` |
| File/upstream tool failure | tool result with `isError: true` |

## Divergences

- HTTP transport is added; this is Class B because stdio remains available.
- Claude installation logic is removed; this is intentional architecture.
- Upstream TLS verification is enabled; this is Class B for personal use.
