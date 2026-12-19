# artcraft_plugins

ArtCraft 系设计软件（DeckCraft / CADCraft / DesignCraft / EffectCraft / FilmCraft / PDFCraft / PhotoCraft / VectorCraft）的
CLI 调用插件（`plugins_type = chat_plugins`）。

由 `chatllm` 的 `chat_plugins` 阶段命中后调用 `post_chat`，按用户提到的软件关键词（软件名、中文别名或文件扩展名）
调用该软件的 `<name>-cli.exe`（`commands` / `info`）并返回结果。

## 行为

- 「`DeckCraft` 有哪些命令 / 命令列表 / 帮助」→ `<cli> commands`（PDFCraft 为 `tools`）返回命令列表；
- 「查看 `<file>` 信息」→ `<cli> info <file>`（FilmCraft 为 `inspect`）返回文件摘要；
- 只提到软件名 → 返回该软件 CLI 路径与常用子命令概览；
- 无法识别软件 → 返回成功且 `content` 为空串（chatllm 视为跳过，回落云模型）。

## 请求

```http
POST http://127.0.0.1:44944/artcraft_plugins
Content-Type: application/libary
FFI-Symbol: post_chat
```

```json
{ "prompt": "DeckCraft 有哪些命令" }
```

## 响应

```json
{
  "code": 0,
  "data": { "content": "DeckCraft 命令列表（…）：…", "input": "DeckCraft 有哪些命令" },
  "msg": "success"
}
```

## CLI 定位

环境变量 `ARTCRAFT_CLI_DIR` / `<KEY>_CLI` → `./apps/<key>/<key>-cli.exe` →
`./designsoft/<key>/target/release/<key>-cli.exe` →
`D:/codes/github/dytescn/designsoft/<key>/target/release/<key>-cli.exe`。

## 测试

```bash
cargo test --release
cargo build --release
```
