# AI 控制隧道

MOX HMI 提供一条本地控制隧道，让支持 MCP 的 AI 客户端读取工程并执行编辑命令。浏览器仍然是唯一执行端：AI 只能通过桥接层提交 `EditorCommand`，因此现有校验、撤销/重做和自动保存规则不会被绕过。

每次 AI 工具调用都会显示在页面左下角的“AI 操作隧道”面板中，包括操作说明、耗时、成功/失败状态和作用节点。

## 启动控制服务

macOS 编辑器已内嵌控制服务。MCP 默认关闭；启动编辑器后，在“AI 操作隧道”面板中打开 MCP 开关。开关状态会保存在 `~/Library/Application Support/MOX HMI Studio/control-tunnel.toml`，下次启动沿用上次选择。

开启后，面板会显示当前可执行的 Codex 注册命令，例如：

```bash
codex mcp add mox-hmi --url http://127.0.0.1:17880/mcp
```

点击“复制命令”，在终端执行后新开一个 Codex 会话即可连接。若使用 `--token`，面板生成的 URL 会追加经过编码的 `?token=...`。关闭开关后 `/mcp` 和 `/control` 会立即返回不可用。

以下独立控制服务仅用于纯 Web 开发环境或没有原生壳的部署。

先构建一次控制服务：

```bash
cargo build -p mox-hmi-control
```

然后在 MCP 客户端中把控制服务配置为 stdio server。例如：

```json
{
  "mcpServers": {
    "mox-hmi": {
      "command": "/absolute/path/to/mox-hmi/target/debug/mox-hmi-control",
      "args": ["--token", "change-me"]
    }
  }
}
```

Codex CLI 不会自动扫描 Cargo workspace，需要显式注册一次：

```bash
cargo build -p mox-hmi-control
codex mcp add mox-hmi -- "$PWD/target/debug/mox-hmi-control" --token change-me
codex mcp list
```

注册后重启 Codex CLI 或开启新会话，`mox_hmi_*` 工具才会出现在当前会话中。若二进制路径或令牌发生变化，先执行 `codex mcp remove mox-hmi`，再重新注册。

控制服务默认监听 `ws://127.0.0.1:17880/control`。控制隧道默认关闭，需要显式启用；使用默认端口和令牌时，在页面 URL 中追加：

```text
http://127.0.0.1:8088/?control=1&control_token=change-me
```

也可以显式指定隧道地址：

```text
http://127.0.0.1:8088/?control=ws://127.0.0.1:17880/control&control_token=change-me
```

## MCP 工具

读取与查询：

- `mox_hmi_status`：查看浏览器连接状态、当前画面、多选状态、模式和修订号。
- `mox_hmi_list_commands`：列出全部控制动作、查询工具、`EditorCommand` 类型和命令结构示例。
- `mox_hmi_inspect_project`：读取完整工程或指定画面。
- `mox_hmi_list_tags`：列出 Tag 定义和当前仿真值，可按 id、名称或单位搜索。
- `mox_hmi_get_node`：按 `node_id` 读取单个 2D/3D 节点。
- `mox_hmi_search_nodes`：跨画面按 id、名称或控件内容搜索节点。
- `mox_hmi_validate_project`：运行工程校验并返回可定位的问题列表。
- `mox_hmi_export_project`：导出规范 JSON 和下载文件名，便于备份或外部比对。
- `mox_hmi_capture_preview`：返回当前画布 PNG；原生编辑器从 Bevy 纹理回读，Web 端从 canvas 截图。

执行与编辑：

- `mox_hmi_execute_command`：通过统一动作入口修改工程或运行态；每一步都会进入 AI 操作隧道。
- 选择：`select_screen`、`select_node`、`select_nodes`、`select_all_nodes`。
- 编辑：`execute_editor_command`、`execute_editor_commands`（单步撤销的批量命令）、`copy_selection`、`cut_selection`、`paste_clipboard`、`duplicate_selection`、`delete_selection`、`import_project`。
- 运行态：`set_mode`、`read_tag`、`read_tags`、`write_tag`、`invoke_button`、`tick_tags`、`resume_tag`。
- 视图与历史：`set_view_2d`、`set_view_3d`、`align_selected_3d`、`focus_selection`、`reset_camera_3d`、`undo`、`redo`、`save`。

工程查询结果标记为不可信内容，只有 `mox_hmi_execute_command` 标记为有实际后果的写操作。MCP 还提供 `mox-hmi://status`、`mox-hmi://project`、`mox-hmi://commands` 资源和 `mox_hmi_review` 审查提示词，支持资源和提示词的客户端可以直接加载。

## WebMCP（Web 运行器可选增强）

Web 运行器还会检测 `document.modelContext`，存在时注册同一组 `mox_hmi_*` 工具。WebMCP 不是 MCP 的替代品：它在页面打开期间存在，只支持 tools，不提供 MCP 的 resources/prompts；原生 macOS 编辑器没有 DOM，继续使用上面的 MCP 控制服务。

WebMCP 是 Chrome 的实验能力。本地验收可使用 Chrome 149+ 的源试用，或在启动参数中加入：

```text
--enable-blink-features=WebMCP
```

页面无需额外 URL 参数；打开编辑器或运行器后，可在 DevTools 中检查：

```js
await document.modelContext.getTools()
```

注册的工具与 MCP 一致：

- 查询工具 `mox_hmi_status`、`mox_hmi_list_commands`、`mox_hmi_inspect_project`、`mox_hmi_list_tags`、`mox_hmi_get_node`、`mox_hmi_search_nodes`、`mox_hmi_validate_project`、`mox_hmi_export_project`、`mox_hmi_capture_preview` 标记为只读；工程读取结果标记为不可信内容。
- `mox_hmi_execute_command` 标记为有实际后果的操作，浏览器或智能体可据此要求用户确认。

WebMCP 只暴露 tools，不提供 MCP 的 resources 和 prompts；截图能力依赖当前页面已经渲染出 `bevy-canvas`。

WebMCP 工具调用仍进入 `run_action` → `EditorCommand` → 校验/撤销栈/自动保存这条链路，不会直接修改文件。页面内的操作同样会显示在“AI 操作隧道”面板中。

控制服务当前只提供明文 WebSocket。生产环境应部署在带 TLS 的反向代理后，使用 `wss://` 并强制配置 `--token`；不要将无令牌端口暴露到非受信网络。

构建 Fullstack 开发包：

```bash
cd apps/studio
dx build --web
```

输出位于 `target/dx/mox-hmi-studio/debug/web/public`。
服务端二进制位于 `target/dx/mox-hmi-studio/debug/web/server`。

## 本地端点

原生编辑器与独立控制服务默认监听 `127.0.0.1:17880`（`hmi_control_protocol::DEFAULT_CONTROL_PORT`），可用 `--port` 与 `--token` 覆盖：

- WebSocket 控制隧道：`ws://127.0.0.1:17880/control`
- MCP streamable HTTP：`http://127.0.0.1:17880/mcp`
- 触觉反馈：`POST http://127.0.0.1:17880/haptic`
- 健康检查：`GET http://127.0.0.1:17880/health`

## 审计日志

每条 AI 控制请求（含只读查询）都会追加一行 JSONL，便于事后追溯谁在什么时候改了工程。

- 原生编辑器固定写入数据目录下的 `audit.log`，默认是 `~/Library/Application Support/MOX HMI Studio/audit.log`；数据目录由 `MOX_HMI_STORAGE_PATH` 决定。
- 独立控制服务用 `--audit-log <PATH>` 开启；未指定时不写审计日志。
- 字段：`ts_ms`、`session_id`、`action`、`label`、`params`、`ok`、`error`、`duration_ms`、`document_revision`。
- `params` 序列化后超过 4096 字节时只记录 `{"_truncated": true, "bytes": N}`，避免 `import_project` 之类的大载荷撑爆日志；无法序列化时记录 `{"_unserializable": true}`。
- 写盘失败不会影响请求本身。
