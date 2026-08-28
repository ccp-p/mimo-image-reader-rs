# 一键安装 / 直接接入 Codex MCP

这是一个可直接运行的 Windows x64 构建。下面只需要 PowerShell，不要求安装 Rust，也不需要 Cloudflare。

## 1. 获取 exe

推荐直接把 exe 下载到一个固定位置：

```powershell
$installDir = "$env:USERPROFILE\.mimo-image-reader"
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Invoke-WebRequest `
  -Uri 'https://raw.githubusercontent.com/ccp-p/mimo-image-reader-rs/master/dist/windows/mimo-image-reader-rs.exe' `
  -OutFile "$installDir\mimo-image-reader-rs.exe"
```

如果你克隆了仓库，也可以直接使用：

```powershell
git clone https://github.com/ccp-p/mimo-image-reader-rs.git
cd mimo-image-reader-rs
.\dist\windows\mimo-image-reader-rs.exe --help
```

## 2. 接入 Codex MCP

把 `你的Key` 换成你的 MiMo API Key，然后在 PowerShell 里执行：

```powershell
codex mcp add mimo-image-reader `
  --env MIMO_API_KEY=你的Key `
  -- "$env:USERPROFILE\.mimo-image-reader\mimo-image-reader-rs.exe" stdio
```

如果你使用的是克隆仓库里的 exe，则改用：

```powershell
codex mcp add mimo-image-reader `
  --env MIMO_API_KEY=你的Key `
  -- D:\project\my_rust_project\mimo-image-reader-rs\dist\windows\mimo-image-reader-rs.exe stdio
```

## 3. 验证接入

```powershell
codex mcp list
codex mcp get mimo-image-reader
```

看到 `mimo-image-reader` 是 `enabled` 就说明接好了。

## 4. 在 Codex 里直接用

不需要手动启动服务，也不需要 HTTP 地址。在 Codex 对话里直接说：

```text
帮我看看这张图片 C:/Users/你/Desktop/example.png
```

Codex 会启动这个 MCP 程序，调用 `describe_image`，由 MiMo 返回文字描述。

如果图片已经是 base64 数据，也可以让它调用：

```text
用 describe_image_base64 识别这张图片
```

## 5. 手动配置写法

如果你更喜欢手动改配置，可以把下面这段加到 `C:\Users\你的用户名\.codex\config.toml`。

```toml
[mcp_servers.mimo-image-reader]
command = 'C:\Users\你的用户名\.mimo-image-reader\mimo-image-reader-rs.exe'
args = ["stdio"]

[mcp_servers.mimo-image-reader.env]
MIMO_API_KEY = "你的 Key"
```

改完后重启 Codex。

## 6. 删除 MCP

```powershell
codex mcp remove mimo-image-reader
```

## 7. 常见问题

- `Invalid API Key`：说明 `MIMO_API_KEY` 不对，或者 Codex 是在修改配置之前启动的，重启 Codex 即可。
- 图片路径找不到：`describe_image` 读取的是运行 MCP 的那台电脑的本地文件。Codex 在本机运行时，直接给它本机路径即可。
- 想重新接入：先执行 `codex mcp remove mimo-image-reader`，再重新执行第 2 步。
