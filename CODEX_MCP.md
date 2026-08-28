# 在 Codex 里直接接入 MCP

这份指南只讲本地 Codex 直连，不需要 Cloudflare、不需要开放端口。Codex 会自己启动这个 MCP 程序。

## 1. 找到 exe

如果你克隆了这个仓库，exe 在：

```text
D:\project\my_rust_project\mimo-image-reader-rs\dist\windows\mimo-image-reader-rs.exe
```

如果你是从仓库单独下载的 exe，用你实际的存放路径即可。建议放到一个固定位置，比如：

```text
C:\Users\你的用户名\.mimo-image-reader\mimo-image-reader-rs.exe
```

## 2. 一条命令接入 Codex

如果你直接使用仓库里的 exe：

```powershell
codex mcp add mimo-image-reader `
  --env MIMO_API_KEY=你的Key `
  -- D:\project\my_rust_project\mimo-image-reader-rs\dist\windows\mimo-image-reader-rs.exe stdio
```

如果你已经把 exe 复制到了固定目录：

```powershell
$dir = "$env:USERPROFILE\.mimo-image-reader"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
Copy-Item .\dist\windows\mimo-image-reader-rs.exe "$dir\mimo-image-reader-rs.exe" -Force

codex mcp add mimo-image-reader `
  --env MIMO_API_KEY=你的Key `
  -- "$dir\mimo-image-reader-rs.exe" stdio
```

## 3. 验证是否接入成功

```powershell
codex mcp list
codex mcp get mimo-image-reader
```

看到 `mimo-image-reader` 并且状态是 `enabled` 就可以了。

## 4. 在 Codex 里直接调用

不需要手动启动服务。在 Codex 对话里直接说：

```text
帮我看看这张图片 C:/Users/你/Desktop/example.png
```

Codex 会调用 MCP 工具 `describe_image`，由 MiMo 返回文字描述。

如果图片已经是 base64 数据，可以让它调用：

```text
用 describe_image_base64 识别这张图片
```

## 5. 手动编辑配置的写法

如果你不想用命令行，也可以直接把下面这段加到：

```text
C:\Users\你的用户名\.codex\config.toml
```

```toml
[mcp_servers.mimo-image-reader]
command = 'D:\project\my_rust_project\mimo-image-reader-rs\dist\windows\mimo-image-reader-rs.exe'
args = ["stdio"]

[mcp_servers.mimo-image-reader.env]
MIMO_API_KEY = "你的 Key"
```

改完后重启 Codex。

## 6. 删除这个 MCP

```powershell
codex mcp remove mimo-image-reader
```

## 7. 不需要 Cloudflare

stdio 模式下，Codex 会把 `mimo-image-reader-rs.exe` 当作子进程拉起来，通信走标准输入输出，所以：

- 不需要占用 HTTP 端口；
- 不需要公网地址；
- 不需要 Cloudflare Tunnel；
- 不需要提前手动运行服务。
