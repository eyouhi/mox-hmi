# 运行器 API 与部署

本文档说明 Web 运行器的服务端接口、工程加载方式与发布部署；开发运行方式见 [README](../README.md) 的“本地运行”。

## Web 运行器

运行器使用 Dioxus Fullstack 0.8。服务端持有工程、Tag 仿真和写值入口，WASM 客户端通过 Server Functions 获取首个快照，并通过 SSE 持续接收 4 Hz Tag 更新：

```text
http://127.0.0.1:8088/?runtime=1
```

该入口强制进入只读运行态，隐藏编辑器面板、AI 隧道和“退出运行”按钮。服务端提供：

- `GET /api/runner/bootstrap`：工程、首个 Tag 快照和数据类型。
- `GET /api/runner/tags`：SSE 实时 Tag 流。
- `POST /api/runner/tags/write`：运行态按钮和交互的 Tag 写值入口。

服务端优先读取 `MOX_HMI_RUNNER_PROJECT` 指定的工程 JSON；未设置时读取 macOS 编辑器的默认工程 `~/Library/Application Support/MOX HMI Studio/project.json`，文件不存在则使用内置 BAS 示例。工程在服务启动后首次请求时加载，修改工程文件需要重启服务。

使用内置 BAS 示例时，运行器页面会显示“未找到运行器工程”的警告，并给出缺失的工程路径和 `MOX_HMI_RUNNER_PROJECT` 配置方式。

`cargo x bundle` 会输出 `dist/runner-web/`，其中包含 `server` 可执行文件和 `public/` 静态资源：

```bash
cd dist/runner-web
MOX_HMI_RUNNER_PROJECT=/path/to/project.json IP=0.0.0.0 PORT=8088 ./server
```

`public/index.html` 已内置运行态启动标记，不需要再追加查询参数。生产环境应在反向代理后启用 HTTPS，并限制 `POST /api/runner/tags/write` 的访问范围。

### 接口细节

- `GET /api/runner/bootstrap` 返回 `RunnerBootstrap`：`project`（完整工程）、`tags`（首个 `RunnerTagFrame`）和 `project_notice`（工程缺失时的提示）。
- `RunnerTagFrame` 含 `revision`、`generated_at_ms` 和 `values`；服务端按 `RUNNER_REFRESH_MS = 250` 推进仿真并广播。
- `GET /api/runner/tags` 是 `ServerEvents<RunnerTagFrame>` SSE 流；客户端落后时服务端记录 `Lagged` 警告并补发最新一帧，不会断开连接。
- `POST /api/runner/tags/write` 接收 `tag_id` 与 `value`；客户端通过 `install_remote_tag_writer` 把运行态写值转成服务端调用，被拒绝时用 `set_notice` 提示错误。
- 三个接口只在 `server` feature 构建中可用，客户端构建调用会直接返回错误。

## Release 构建与部署

生成可分发产物：

```bash
cargo x bundle
```

输出：

- `dist/MOX HMI Studio.dmg`：带应用图标的 macOS 安装镜像，包含应用和 Applications 快捷方式。
- `dist/runner-web/`：默认以运行态启动的 Dioxus Fullstack 运行器，包含 `server` 与 `public/`。

构建带自定义子路径的发布包：

```bash
cd apps/studio
dx build --web --release --base-path /mox-hmi/
cd ../..
cargo x check-wasm-size
```

发布输出位于 `target/dx/mox-hmi-studio/release/web/`，其中 `server` 提供服务端，`public/` 提供 WASM 与静态资源。`cargo x check-wasm-size` 使用 `wasm-opt -Oz --strip-debug` 压缩 bundle 中的 `*_bg.wasm`，硬性上限为 30 MiB；需要安装 Binaryen：

```bash
brew install binaryen
```

Fullstack 服务应将 `public` 内容映射到 `/mox-hmi/`，并满足：

- `.wasm` 返回 `application/wasm`。
- 开启 Brotli 或 gzip（至少压缩 `.wasm`、`.js`、`.css`）。
- CSP 至少允许 `script-src 'self' 'wasm-unsafe-eval'`；Dioxus 若受严格 CSP 限制，还需允许其内联样式。
- 对未知前端路由回退到 `/mox-hmi/index.html`。

资源路径会跟随 `--base-path`；Bevy `AssetPlugin` 也从 Dioxus 运行时读取同一 base path。
