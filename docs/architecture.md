# 架构说明

本文档说明 MOX HMI Studio 的技术栈、目录职责、分层结构与关键数据链路。安装运行、测试验收与字体许可见 [README](../README.md)；键位与操作见 [操作指引](operations.md)；AI 控制隧道见 [AI 控制隧道](control-protocol.md)；运行器接口与部署见 [运行器 API 与部署](runner-api.md)。

## 技术栈

- Rust nightly（Edition 2024），开发构建启用并行前端与泛型共享。
- Bevy `0.20.1`，`webgpu`、2D/3D PBR、`bevy_picking`、GLB。
- 编辑器：Dioxus Native `0.8.0-alpha.4` + Blitz，Bevy `0.20.1` 通过共享 wgpu 设备渲染到原生纹理。
- 运行器：Dioxus Fullstack `0.8.0-alpha.4` + Bevy WebGPU；WASM 客户端、Axum 服务端、Server Functions 与 SSE。
- `winit` 原生窗口、`wasm32-unknown-unknown` + `wasm-bindgen`。

### 目录与职责

```text
crates/hmi-core/              领域模型、校验、Tag 仿真、命令与撤销、持久化
crates/hmi-ui/                Dioxus UI、桥接信号、编辑器和运行器布局
crates/hmi-control-protocol/  控制隧道消息、控制状态与 MCP 工具清单
apps/studio/                  Bevy 场景层、网格渲染/拾取、Fullstack 运行器客户端与服务端
apps/editor/                  Dioxus Native 窗口、内嵌 Bevy 画布、控制服务与触觉反馈
apps/control/                 控制 Hub、WebSocket、MCP stdio/HTTP 传输
xtask/                        统一开发入口：运行、编辑、打包、验证、E2E、字体与体积检查
docs/                         设计规格、实施计划与专题文档
spikes/                       历史技术验证，仅作参考，不参与生产构建
```

`hmi-ui` 与 Bevy 保持 crate 边界，避免 UI 依赖和场景依赖互相污染，也让 Web 运行器与原生编辑器共用同一份界面代码。

编辑器采用 **Dioxus Native 0.8 原生外壳**，Blitz 负责 UI，Bevy 通过 `ManualTextureView` 渲染到共享 wgpu 纹理并作为 custom widget 嵌入。运行器采用 **Dioxus Fullstack 0.8 + Bevy WebGPU**，两者共享同一套 UI 和场景层。

## 分层与依赖方向

依赖只向下流动：`hmi-core` 只依赖 `serde`、`serde_json` 和 `thiserror`，不感知 UI 或场景。

- `hmi-core`：领域模型、校验、Tag 仿真、命令与撤销、绑定解析、几何、持久化，以及默认工程（`station`、`demo`）。
- `hmi-control-protocol`：控制隧道的浏览器/服务端消息、控制状态与 MCP 工具清单；`PROTOCOL_VERSION = 1`，默认端口 `17880`，默认路径 `/control`。
- `hmi-ui`：Dioxus 界面与桥接层，原生编辑器与 Web 运行器共用；通过 `install_engine_starter` 与 `install_native_viewport` 让外壳注入 Bevy 启动器和画布。
- `apps/studio`：Bevy 场景层（`scene` feature）与 Fullstack 运行器；`pub use mox_hmi_ui::bridge` 让场景代码用 `crate::bridge` 访问桥接层。
- `apps/editor`：macOS 原生窗口、内嵌 Bevy 画布、触觉反馈与内嵌控制服务。
- `apps/control`：独立控制服务（WebSocket + MCP stdio/HTTP），用于纯 Web 开发环境或没有原生壳的部署。

## 桥接层（bridge）

`hmi-ui::bridge` 是 UI 与场景层之间唯一的状态入口。会话保存在 thread-local 的 `Rc<RefCell<EditorSession>>` 中，跨层状态通过 Dioxus `GlobalSignal` 暴露，例如 `DOCUMENT_REVISION`、`TAG_REVISION`、`ACTIVE_SCREEN`、`SELECTED_NODES`、`SAVE_STATUS` 和 `WEBGPU_READY`。

- 读路径：`project()` 仍返回整份工程克隆，兼容既有调用；4 Hz Tag 刷新、状态栏、设备详情和运行态面板等高频路径改用 `with_project(|project| …)` 与 `with_tag_snapshot(|snapshot| …)` 只读借用，`tag_definitions()` 只克隆 Tag 定义，不再深拷贝全部画面节点。
- 写路径：`execute`、`execute_batch`、`undo`、`redo` 和 `import_json` 修改会话后统一走 `after_document_change`，刷新 `DOCUMENT_REVISION` 与 `TAG_REVISION`、把 `SAVE_STATUS` 置为 `Pending`，并清理已失效的选择。
- 借用约束：`with_project` 与 `with_tag_snapshot` 的闭包内不能再调用会修改会话的桥接函数，否则会触发 `RefCell` 重入 panic。

## 命令链路与撤销

所有工程修改都收敛到 `EditorCommand`：`bridge::execute` → `EditorSession::execute` → 在克隆出的候选工程上应用命令 → `validate_candidate` 校验 → 提交并把旧工程压入撤销栈。校验失败时当前工程保持不变。

- `execute_batch` 把多条命令应用到同一份候选工程，只产生一条撤销记录；组拖拽、组轻推、剪切、粘贴和删除都走批量路径。
- 撤销栈上限为 `UNDO_LIMIT = 50`，提交新命令会清空重做栈。
- 工具栏、快捷键、手柄菜单和 AI 控制隧道共用这条链路，因此校验、撤销/重做与自动保存规则不会被绕过。
- 运行态交互（按钮写 Tag、读 Tag）只改 Tag 快照，不进入工程、撤销栈或自动保存。

## 场景同步

`sync_scene`（`apps/studio/src/scene/plugin.rs`）每帧比较 `DOCUMENT_REVISION` 与 `ACTIVE_SCREEN`，两者都没变就直接返回。

- 同一画面且类型不变（2D 或 3D）时走增量路径：`patch_two_d_screen` 与 `patch_three_d_screen` 按节点 id diff，只 despawn 并重建新增或内容发生变化的节点，同时清理已删除的节点；未变化的节点保留原有实体、网格与材质。
- 2D 层级由 `node.z` 决定而不是生成顺序，局部重建不会改变遮挡关系；3D 的选择环是独立于设备根节点的顶层实体，删除设备时一并 despawn。
- 切换画面、切换 2D/3D 类型或首次进入时走全量路径：despawn 全部 `HmiScreenContent` 实体后重新生成整屏。
- 增量路径返回被重建或删除的节点数，`0` 表示画面内容没有变化。

## Tag 仿真

`TagSimulation` 由 `EditorSession::tick_tags` 驱动，按 `SIMULATION_TICK_MS = 250`（4 Hz）推进，正弦仿真周期为 `SINE_PERIOD_MS = 12_000`。

- 仿真器种类：Constant、Manual、Pulse、Sine、Step、RandomWalk；每个 Tag 的随机相位由 id 的 FNV-1a 哈希决定，同一工程每次启动的曲线一致。
- `write` 先校验可写性与值类型，再把该 Tag 标记为手动覆盖，后续 tick 不再改动它；`resume` 恢复自动仿真。
- `replace_definitions` 在 Tag 定义变化时保留同类型 Tag 的当前值与手动覆盖状态。
- 编辑态在本地推进仿真；Fullstack 运行态由服务端推进并通过 SSE 广播，WASM 客户端用 `apply_remote_tag_snapshot` 写入桥接层。

## 持久化与自动保存

- 序列化：`to_json` 输出带缩进的规范 JSON，用于导出与备份；`to_storage_json` 同样先校验，但输出紧凑 JSON，用于自动保存。默认工程实测体积约为前者的一半、耗时约为三分之一。
- 触发时机：工程命令后 500 ms 防抖调用 `bridge::persist_now`；页面 `visibilitychange`（隐藏）与 `pagehide` 时调用 `flush_pending_save`，只有 `SAVE_STATUS` 为 `Pending` 才真正写盘，因此不会丢掉防抖窗口内的最后一次修改。
- 存储位置：Web 端写 localStorage（`mox-hmi.project.v1`）；原生端写 `MOX_HMI_STORAGE_PATH`，未设置时写 `~/Library/Application Support/MOX HMI Studio/project.json`，先写临时文件再 `rename` 替换。
- 崩溃兜底：原生编辑器安装 panic hook，先在 `catch_unwind` 中尝试 `flush_pending_save`，再把 panic 信息追加到数据目录的 `crash.log`，最后交回默认钩子；release profile 不设置 `panic = "abort"`，保留 unwind，析构与 hook 才能生效。
- 运行态（`remote_runner_active`）不落盘，直接把 `SAVE_STATUS` 置为 `Saved`。

## 工程数据

- 固定设计坐标：`1600 x 900`，左上原点，Y 轴向下。
- JSON `schema_version` 为 `1`，字段使用 `snake_case`，拒绝未知字段。
- localStorage key：`mox-hmi.project.v1`。
- 工程命令后 500 ms 防抖自动保存；导入上限 5 MB，校验通过后才替换当前工程。
- 导入失败、未知版本、非法绑定或损坏的自动保存数据均不会覆盖当前有效工程。

## 当前非目标

- Modbus、BACnet、OPC UA 等真实工业协议接入。
- 用户权限、审计、报警管理、脚本引擎、历史库和多用户协作；运行器写 Tag API 当前不内置鉴权。（AI 控制请求的落盘审计日志见 [AI 控制隧道](control-protocol.md#审计日志)，不属于这里的审计管理。）
- Safari、Firefox、移动端适配及 WebGL2 兼容层。
- 工业级 3D 模型编辑；本期仅提供设备参数和 GLB 加载入口。
