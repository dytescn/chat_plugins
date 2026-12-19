# artcraft_plugins ArtCraft 设计软件 CLI

在 AI 对话（`chat_plugins` 阶段）调用 ArtCraft 系设计软件的命令行接口（`*-cli.exe`）：

| 软件 | CLI | 列出命令 | 文件信息 |
| --- | --- | --- | --- |
| DeckCraft | `deckcraft-cli.exe` | `commands` | `info <file>` |
| CADCraft | `cadcraft-cli.exe` | `commands` | `info <file>` |
| DesignCraft | `designcraft-cli.exe` | `commands` | — |
| EffectCraft | `effectcraft-cli.exe` | `commands` | `info <file>` |
| FilmCraft | `filmcraft-cli.exe` | `commands` | `inspect <file>` |
| PDFCraft | `pdfcraft-cli.exe` | `tools` | `info <file>` |
| PhotoCraft | `photocraft-cli.exe` | `commands` | `info <file>` |
| VectorCraft | `vectorcraft-cli.exe` | `commands` | `info <file>` |

## 触发条件

- 用户消息里出现软件名：`DeckCraft / CADCraft / DesignCraft / EffectCraft / FilmCraft / PDFCraft / PhotoCraft / VectorCraft`（大小写不敏感）或中文别名（演示文稿、幻灯片、CAD 绘图、排版、特效、剪辑、修图、矢量图等）；
- 或出现该软件的文件扩展名（`.deckcraft`、`.pptx`、`.dxf`、`.pdf`、`.pcraft`、`.svg` 等）。

## 可处理的请求

| 用户意图 | 执行 | 返回 |
| --- | --- | --- |
| 「`DeckCraft` 有哪些命令 / 命令列表 / 帮助」 | `<cli> commands`（PDFCraft：`tools`） | 命令列表前 40 行与总数 |
| 「查看 `<file>` 信息 / `info`」 | `<cli> info <file>` | 文件摘要（JSON） |
| 只提到软件名 | 不执行命令 | 软件 CLI 路径与常用子命令概览 |

## CLI 定位顺序

1. 环境变量 `ARTCRAFT_CLI_DIR` 目录下的 `<key>-cli.exe`；
2. 环境变量 `<KEY>_CLI`（如 `DECKCRAFT_CLI`）指向的可执行文件；
3. `./apps/<key>/<key>-cli.exe`、`./designsoft/<key>/target/release/<key>-cli.exe`；
4. `D:/codes/github/dytescn/designsoft/<key>/target/release/<key>-cli.exe`。

未定位到 CLI 时返回明确错误提示，不编造结果。
