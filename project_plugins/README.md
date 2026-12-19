# project_plugins

workspace 项目 / 设计文件对话插件（`plugins_type = chat_plugins`）。

由 `chatllm` 的 `chat_plugins` 阶段命中后调用 `post_chat`，识别设计文件相关的对话意图，
通过 `workspace_lib` 的 `design_file_list` / `design_type_list` 查询文件信息，并结合请求携带的
对话 `uuid`（workspace 设计文件对话中即该文件的 `fuid`，文件 ↔ 对话一对一）返回反馈。

## 行为

- 「开始编辑 <文件名> 文件了。」→ 返回文件名称、类型、最新版本、fuid 以及下一步操作提示；
- 未找到对应设计文件 → 返回未找到提示；
- 「当前打开的这个文件 / 当前文件 / 这个文件」等上下文指代 → 按对话 `uuid` 定位当前文件并确认上下文；
- 「将文件中的图片，作为素材，放到素材库中。」→ 读取当前对话关联文件的归档原件（pptx 等 zip 容器），
  提取 `ppt/media/*` 图片（png/jpg/jpeg/gif/bmp/webp），经 `ostfil.post_storage` 归档并写入
  `material_lib`（`post_file_create` + `post_version_create`，封面复制到 `web/assets`），返回入库数量与示例；
- 「设计文件列表 / 项目文件 / 查看设计文件」等 → 返回当前 workspace 设计文件概览；
- 其它无法识别的输入 → 返回成功且 `content` 为空串，由 `chatllm` 视为本插件跳过（回落云模型）。

## 请求

```http
POST http://127.0.0.1:44944/project_plugins
Content-Type: application/libary
FFI-Symbol: post_chat
```

```json
{
  "prompt": "将文件中的图片，作为素材，放到素材库中。",
  "keyword": "将文件中的图片，作为素材，放到素材库中。",
  "prompts": ["将文件中的图片，作为素材，放到素材库中。"],
  "inputs": ["将文件中的图片，作为素材，放到素材库中。"],
  "step": 1,
  "uuid": "d3f49bc5-a358-47ef-8b5b-51b289c84a42"
}
```

- `uuid`：当前对话 uuid（= 当前设计文件 `fuid`），可选；用于「当前打开的这个文件」等上下文匹配；
- `limit`：可选，限制图片入素材库的数量（调试 / 测试用），默认最多 120 张；
- `prompt` / `input` / `messages` / `keyword` 至少一个提供有效内容。

## 响应

```json
{
  "code": 0,
  "data": {
    "content": "已定位 workspace 设计文件：……",
    "input": "开始编辑 技术卡片20261120_中石油风格美化版.pptx 文件了。"
  },
  "msg": "success"
}
```

## 依赖的系统库

| 库 | 符号 | 用途 |
| --- | --- | --- |
| `workspace_lib` | `post_design_file_list` / `post_design_type_list` | 设计文件、设计类型查询 |
| `sysinfo` | `post_cur_dir` | 运行目录（`storage/`、`web/assets` 路径） |
| `ostfil` | `post_get_fil` / `post_storage` | 归档原件恢复、图片入 ostfil 存储 |
| `material_lib` | `post_file_create` / `post_version_create` | 素材与版本入库 |

## 测试

```bash
cargo test --release
cargo build --release
```
