# 一键安装 / 使用

这是一个可直接运行的 Windows x64 构建。下面步骤只需要 PowerShell，不要求安装 Rust。

## 1. 下载可执行文件

方式 A：克隆仓库

```powershell
git clone https://github.com/ccp-p/mimo-image-reader-rs.git
cd mimo-image-reader-rs
.\dist\windows\mimo-image-reader-rs.exe --help
```

方式 B：只下载单个 exe

```powershell
$installDir = "$env:USERPROFILE\.mimo-image-reader"
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Invoke-WebRequest `
  -Uri 'https://raw.githubusercontent.com/ccp-p/mimo-image-reader-rs/master/dist/windows/mimo-image-reader-rs.exe' `
  -OutFile "$installDir\mimo-image-reader-rs.exe"
```

## 2. 配置 API Key

把下面这行里的内容换成你自己的 MiMo API Key。

```powershell
$env:MIMO_API_KEY = "你的 MiMo API Key"
```

可选配置：

```powershell
$env:MIMO_BASE_URL = "https://token-plan-cn.xiaomimimo.com/anthropic"
$env:MIMO_IMAGE_MODEL = "mimo-v2.5"
$env:MIMO_TEXT_MODEL = "mimo-v2.5-pro"
```

## 3. 本机启动 MCP

方式 A：HTTP MCP

```powershell
& "$env:USERPROFILE\.mimo-image-reader\mimo-image-reader-rs.exe" serve --host 127.0.0.1 --port 8080
```

如果是克隆仓库，直接这样启动：

```powershell
.\dist\windows\mimo-image-reader-rs.exe serve --host 127.0.0.1 --port 8080
```

启动后可用的地址：

```text
MCP      http://127.0.0.1:8080/mcp
健康检查 http://127.0.0.1:8080/health
代理     http://127.0.0.1:8080/v1/messages
```

方式 B：本地 stdio MCP

```powershell
.\dist\windows\mimo-image-reader-rs.exe stdio
```

## 4. 在 Codex 里使用

把下面这段加到 `C:\Users\你的用户名\.codex\config.toml`。

```toml
[mcp_servers.mimo-image-reader]
command = 'C:\Users\你的用户名\.mimo-image-reader\mimo-image-reader-rs.exe'
args = ["stdio"]

[mcp_servers.mimo-image-reader.env]
MIMO_API_KEY = "你的 MiMo API Key"
```

然后重启 Codex，就可以直接说：

```text
帮我看看这张图片 C:/Users/你/Desktop/example.png
```

## 5. 让其他电脑访问

启动服务后，在另开一个 PowerShell 窗口里运行：

```powershell
cloudflared tunnel --url http://127.0.0.1:8080
```

Cloudflare 会返回一个类似下面这样的地址：

```text
https://xxxx.trycloudflare.com
```

把 MCP 地址填成：

```text
https://xxxx.trycloudflare.com/mcp
```

如果想长期稳定，建议给 Cloudflare Tunnel 绑定自己的域名。

## 6. 常见问题

- `Invalid API Key`：说明 `MIMO_API_KEY` 不对，或者当前进程是在修改环境变量之前启动的，重启终端即可。
- 其他电脑访问不了：确认防火墙放行了 8080 端口，或者直接用 Cloudflare Tunnel。
- `describe_image` 只能读取“服务所在电脑”的本地文件。其他电脑想识别自己本地的图片，请使用 `describe_image_base64`。
