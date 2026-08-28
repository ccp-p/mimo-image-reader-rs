# MiMo Image Reader MCP

一个纯 Rust 的通用图片识别 MCP 服务。它保留了原 Python 项目的两个工具和
MiMo 模型路由，但不再依赖 Claude Code，也可以直接通过 Cloudflare Tunnel 从
其他设备访问。

## 构建

Windows / macOS / Linux 都可以直接构建：

```powershell
cargo build --release
```

可执行文件位于：

```text
target/release/mimo-image-reader-rs
```

Windows 上是 `mimo-image-reader-rs.exe`。

## 配置

```powershell
$env:MIMO_API_KEY = "你的 MiMo API Key"
```

可选变量：

| 变量 | 默认值 |
| --- | --- |
| `MIMO_BASE_URL` | `https://token-plan-cn.xiaomimimo.com/anthropic` |
| `MIMO_IMAGE_MODEL` | `mimo-v2.5` |
| `MIMO_TEXT_MODEL` | `mimo-v2.5-pro` |

也可以用 `--api-key`、`--base-url`、`--image-model`、`--text-model` 覆盖。

## 本地 MCP

```powershell
.\target\release\mimo-image-reader-rs.exe stdio
```

通用 MCP 客户端配置示例：

```json
{
  "mcpServers": {
    "mimo-image-reader": {
      "command": "D:/project/my_rust_project/mimo-image-reader-rs/target/release/mimo-image-reader-rs.exe",
      "args": ["stdio"],
      "env": {
        "MIMO_API_KEY": "你的 MiMo API Key"
      }
    }
  }
}
```

## HTTP MCP 和 Cloudflare Tunnel

启动单端口服务：

```powershell
.\target\release\mimo-image-reader-rs.exe serve --host 127.0.0.1 --port 8080
```

快速创建临时公网隧道：

```powershell
cloudflared tunnel --url http://127.0.0.1:8080
```

Cloudflare 会输出一个 `https://...trycloudflare.com` 地址。MCP 地址是：

```text
https://你的隧道地址/mcp
```

Anthropic 兼容代理地址是：

```text
https://你的隧道地址/v1/messages
```

健康检查：

```text
https://你的隧道地址/health
```

## MCP 工具

### `describe_image`

读取服务端本机图片文件，例如：

```json
{
  "image_path": "C:/Users/you/Desktop/screenshot.png",
  "prompt": "请详细描述这张图片的内容。"
}
```

### `describe_image_base64`

输入 base64 图片数据：

```json
{
  "image_data": "base64-data",
  "media_type": "image/png"
}
```

也可以直接传 `data:image/png;base64,...`。

## 代理模式

同一端口上的 `/v1/messages` 是 Anthropic Messages 兼容代理。当请求体里的
messages 包含 image block 时，代理会把 `model` 重写为图片模型；纯文本请求保持
原模型。

## 测试

```powershell
cargo fmt
cargo test
cargo clippy -- -D warnings
cargo build --release
```
