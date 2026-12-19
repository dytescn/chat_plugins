# chat_plugins 开发规范（skills）

本目录记录 `chat_plugins` 的开发、测试、联调和发布约定，参考
`coreldraw_plugins/skills` 的组织方式，但只保留适用于聊天供应商插件的内容。

## 文档索引

| 文档 | 用途 |
| --- | --- |
| [instro.md](instro.md) | 仓库结构、两个插件的职责与调用链 |
| [1.build_test.md](1.build_test.md) | 本地构建、单元测试、常见编译问题 |
| [2.publish.md](2.publish.md) | `dytes.json`、版本与发布前检查 |
| [3.ffi_test.md](3.ffi_test.md) | `dytes test` 搭建环境，Deno 直连测试 FFI |
| [rust.md](rust.md) | Rust FFI / JSON 协议的编码约定 |
| [test_env.md](test_env.md) | 测试环境变量与运行前置条件 |

## 阅读顺序

1. 不熟悉仓库：先读 `instro.md`；
2. 写代码：读 `rust.md`；
3. 本地构建与测试：读 `1.build_test.md`；
4. 测试 FFI 接口：读 `test_env.md`、`3.ffi_test.md`；
5. 准备发布：读 `2.publish.md`。

## 约定

- 每份文档只写一个主题；命令以仓库实际路径为准；
- 真实 API Key 只写入本地 `info.db`，不进入 README、脚本或提交；
- 本地运行产物（`.dytes/`、`target/`、`deno.lock`）不入库；
- 新增插件时同步更新根 README、`dytes.json` 和本文档索引；
- 与 `chatllm` 的边界保持清晰：本仓库负责模型生成，不写对话数据库；
- **AI 对话逻辑修改优先落在插件**：任何和 AI 对话相关的逻辑需要修改时，尽量在 `chat_plugins` 插件侧实现，**不要修改 `chatllm` 的工作逻辑**；
- **插件内容字段职责**：`dytes.json` 的 `description`（介绍）用于 kv 检索、更容易被搜索到；`mcp.json` 是接口规范；`skills/*.md` 是 Markdown 文档内容；
- **插件调用与 AI 对话**：调用对应插件时，如果该插件有对应 `skills`，先创建（或复用已有）AI 对话并把 `skills` 文档内容写入；后续调用该插件时复用对应的对话。
