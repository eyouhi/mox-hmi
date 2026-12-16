# MOX HMI Studio

面向申通地铁车站 BAS 场景的 HMI 编辑器与运行器 MVP。编辑器是 Dioxus Native 0.8 的 macOS 原生窗口，内嵌 Bevy WebGPU 2D/3D 场景、触控板触觉反馈和 AI 控制隧道；运行器是独立的 Dioxus Fullstack 0.8 应用，WASM 客户端使用 Bevy WebGPU 渲染，Rust 服务端持有工程与 Tag 仿真并通过 SSE 推送实时数据。运行器可通过 `?runtime=1` 直接进入只读运行态，并在支持 WebMCP 的浏览器中暴露页面内 AI 工具。两端共享 `hmi-ui` 界面层与 Bevy 场景层。

## 已实现能力

- 2D 环控工艺图：16 种分层矢量设备符号、管线、数值卡、状态灯、仪表条、按钮和基础图形编辑。设备符号统一使用金属高光、管路接头、仪表、状态灯、转子动画和分类色标，按暖通、水系统、电气消防与通行分组。
- 2D 管线支持逐折点拖拽、自动横平竖直角度吸附、`Shift` 轴锁定，端点吸附到设备边缘；3D 设备拖动吸附场景中心面，并可从检查器一键对齐 X/Y/Z 中心面。
- 默认工程为“裕安站 BAS 专业画面集”：环控大/小系统、隧道通风、模式控制、电扶梯、传感器、照明、给排水、防火阀、水表、电表、消防电源、疏散、VRV、双电源、电气火灾、旁通道、通信、火灾自动报警（FAS）、综合后备盘（IBP）和自动售检票（AFC）共 21 个专业；每个专业都配套一张可编辑 3D 机房画面，2D 页头可直接跳转对应 3D，运行态 2D/3D 标签成对切换。专业画面集自带 FAS / IBP / AFC 点位，已保存的旧工程在启动时自动补齐新增专业和点位。
- 可从左侧“画面 +”新建空白 2D 画面或 3D 机房画面；2D 与 3D 设备库均按暖通、水系统、电气/消防/通行分组。2D 提供 16 种精细矢量设备符号，3D 提供 18 种设备模型：AHU、风机、精密空调、风幕机、水泵、风管、水管、阀门、冷水机组、冷却塔、板式换热器、不锈钢水箱、控制柜、干式变压器、烟感、手报、消火栓和闸机。新增模型提供独立造型、转子、状态灯和动态细节，并可在属性检查器中编辑尺寸、颜色和 Tag 绑定。
- 2D 节点拖拽支持画板与节点中心吸附、琥珀色对齐线，以及吸附瞬间的音效和线性马达反馈。
- 2D/3D 删除节点时会召唤吃豆人逐个吃掉设备残影，带咀嚼音效和触觉反馈。
- 3D 机房数字孪生：AHU、风机、精密空调、风幕机、水泵、风管、水管、阀门、冷水机组、冷却塔、板式换热器、不锈钢水箱、控制柜、干式变压器、烟感、手报、消火栓和闸机，以及 GLB 设备加载入口。2D 设备符号与 3D 模型同步补全盘管、百叶、风帘、爬梯、三相绕组、接管、仪表和门板等细节。
- 2D/3D 均支持鼠标、MacBook 触控板、键盘和 PS5 DualSense；应用内按 `F1` 或手柄 Create 打开完整操作指引，按 Options 打开手柄菜单。
- 3D 画布右上角提供“自由 / 俯视 / 立面 / 聚焦”安全视角栏，以及环绕、平移和缩放按钮；轨道俯仰与缩放受地面安全范围约束，设备拖动、键盘轻推和手柄移动被限制在可见的琥珀色作业区内，避免设备掉出平台。
- Tag 数据字典、模拟器、输入/输出映射和画面绑定；编辑态在本地以 4 Hz 推进仿真，Fullstack 运行态由服务端以 4 Hz 推进并广播。
- 画面/节点增删改、Tag 增删改、绑定编辑、撤销/重做、JSON 导入导出、localStorage 自动保存。
- 左侧工程结构与右侧属性检查器可分别收起（`⌘B` / `⌘I`），`⌘\` 一键进入专注模式，折叠状态自动记住；2D 组态笔收进顶栏下方的工具条，画布操作提示默认收起为问号气泡，通知条不再压住视角按钮。
- 运行态只读画面、Tag 镜像、按钮写 Tag、设备详情卡；运行交互不会进入工程、撤销栈或自动保存。
- 仅 WebGPU，无 WebGL2 回退；Dioxus 与 Bevy 共用稳定的 `#bevy-canvas`，切换编辑/运行不重建画布。
- macOS 原生编辑器内嵌 WebSocket 控制隧道和 MCP streamable HTTP；无需单独启动控制 CLI。
- 中心吸附在 macOS 上通过 `NSHapticFeedbackManager` 触发触控板触觉反馈，非 Mac Web 环境继续使用 Vibration API 或静默降级。

## 可访问性与响应式

- 文档声明 `zh-CN`、深色 `color-scheme` 和首屏启动壳，CSS/字体加载前不会出现白屏闪烁；本应用只提供深色主题。
- 页面提供跳过链接、单一 `main`、按层级组织的标题、命名的侧栏和导航；画面切换使用 `aria-current`，不伪装成 ARIA tabs。
- 所有表单控件都有显式标签或可访问名称；数值字段在失焦/回车校验失败时设置 `aria-invalid`、关联并播报可见错误文本。自定义回车提交会检查 IME 组合状态。
- WebGPU 画布可获得键盘焦点；2D 支持方向键轻推、空白处拖拽平移视图、`Option/Alt` + 拖拽框选和 `Home` 恢复最佳视角；3D 支持空白处拖拽旋转视角、`Option/Alt` + 拖拽框选、方向键移动、`Q`/`E` 升降、`WASD` 平移观察中心、`Option/Alt` + 方向键旋转视角、`+`/`-` 缩放和 `Home` 恢复最佳视角。3D 轨道最低俯仰角固定在地面上方，焦点与设备位置均受安全边界约束；画布右下角在编辑态与运行态都提供“最佳视角”按钮；运行态同时提供隐藏的完整 Tag 数据列表，避免画布成为唯一信息源。
- 顶栏的“操作指引”按钮和 `F1` 可达完整键盘、鼠标、触控板与手柄映射；手柄连接状态在顶栏实时显示。编辑命令 500 ms 防抖自动保存，因此顶栏不再保留冗余的“保存”按钮。
- 字号使用 `rem`，控件高度随文本增长；支持窄窗单列布局，并为 200% 文本缩放预留重排，同时适配减少动效、增强对比度和系统强制颜色模式。

## 文档索引

- [架构说明](docs/architecture.md)：技术栈、目录职责、分层、桥接层、命令链路、场景同步、Tag 仿真与持久化。
- [操作指引](docs/operations.md)：画面编辑、手柄菜单、2D/3D 键位与手柄连接。
- [AI 控制隧道](docs/control-protocol.md)：控制服务启动、MCP 工具、WebMCP、本地端点与审计日志。
- [运行器 API 与部署](docs/runner-api.md)：运行器服务端接口、工程加载与 Release 部署。
- 设计规格与实施计划保留在 `docs/superpowers/`。

## 本地运行

前置：

```bash
cargo install dioxus-cli --version 0.8.0-alpha.4 --locked --force
```

工具链由 `rust-toolchain.toml` 固定为 nightly，并自动安装 `wasm32-unknown-unknown`。`.cargo/config.toml` 启用 nightly 并行前端（`-Zthreads=8`）和跨 crate 泛型共享（`-Zshare-generics=yes`）。日常调试的 dev profile 只保留行号调试信息，第三方依赖使用 `opt-level=1`，避免 Bevy 全量优化拖慢增量编译；release 打包仍使用体积优化。

浏览器验收会优先使用 `CHROME_PATH`，否则查找 `/tmp/chrome-dl/.../Google Chrome for Testing` 或本机 Google Chrome；需要 Chrome 120+。`check-wasm-size` 额外需要 Binaryen 的 `wasm-opt`。

开发命令：

```bash
cargo x edit
cargo x run
cargo x bundle
cargo x verify
cargo x clean
```

- `cargo x edit`：以快速 debug 构建启动 macOS 原生编辑器，带触觉反馈和控制隧道；`cargo x edit --release` 可预览接近打包版本的效果。
- `cargo x run`：只启动浏览器运行器，强制进入 `?runtime=1`，不显示编辑器面板、AI 隧道或退出运行按钮。
- `cargo x bundle`：生成 `dist/MOX HMI Studio.dmg` 和 `dist/runner-web/`，两者都使用优化后的 release 构建，不与开发构建混用。
- `cargo x verify`：依次执行格式检查、workspace 测试、WASM 编译检查和两套浏览器验收；浏览器验收默认走快速 debug 构建，`--quick` 可跳过浏览器部分。
- `cargo x clean`：删除 workspace 下的 `target/` 和 `dist/` 构建产物，不修改源码与工程数据。

常用参数：

```bash
cargo x edit --port 17900
cargo x edit --release
cargo x run --port 9000 --no-open
cargo x run --release
cargo x e2e
cargo x e2e --release
cargo x bundle
```

项目内的 `.cargo/config.toml` 将 `cargo x` 映射到 workspace 的 `xtask`。`cargo x run` 默认打开 `http://127.0.0.1:8088/?runtime=1`。

需要修改 Fullstack 客户端或服务端并使用热更新时，仍可直接使用 Dioxus CLI：

```bash
cd apps/studio
dx serve --web --port 8088
```

浏览器需为桌面版 Chrome/Edge 120+，并在可用 GPU 上启用 WebGPU；生产环境必须使用 HTTPS。Safari、Firefox 和移动端不在本期支持范围内。窄窗口会切换为纵向布局，但触屏和平板不是验收目标。

触控板线性马达反馈只在 `cargo x edit` 启动的 macOS 原生编辑器中可用；`cargo x run` 是浏览器运行器。PS5 DualSense 在原生编辑器优先通过 Apple GameController 框架读取，并通过 GameController 暴露的 CoreHaptics 引擎触发短振；无法使用时回退到 Bevy `bevy_gilrs` rumble。Web 运行器通过 Gamepad API 的 `vibrationActuator` 尽力触发振动。不支持时静默降级。

中心吸附音效使用 Web Audio，并在拖拽开始的手势内初始化；震动反馈通过 Vibration API 尽力触发，macOS 桌面 Chrome/Edge 通常不暴露该能力。

### macOS 原生编辑器

构建带应用图标的 `.app` 与 DMG：

```bash
cargo x bundle
open "target/MOX HMI Studio.app"
```

原生编辑器使用 Dioxus Native + 共享 wgpu 设备，不依赖 WebView；编辑界面直接由原生窗口承载，本地控制服务默认监听 `127.0.0.1:17880`；端点列表见 [AI 控制隧道](docs/control-protocol.md)。

可用 `--port` 和 `--token` 覆盖默认值。触觉反馈在支持 Force Touch 的 MacBook 触控板上生效；外接普通鼠标或没有线性马达的设备会静默降级。

应用图标源位于 `apps/editor/assets/AppIcon.png`，打包时自动生成 `AppIcon.icns` 并写入应用包。

## 测试与验收

完整验证：

```bash
cargo x verify
```

该命令依次执行格式检查、workspace 单元测试、WASM 编译检查、23 条浏览器交互验收，以及 MCP 控制隧道验收。浏览器套件会自行启动 `dx serve`，使用 Chrome for Testing 的 WebGPU 参数，并在结束时清理服务器。流程覆盖 WebGPU 启动、2D/3D 编辑、鼠标/触控板/键盘/DualSense、框选、多选、剪贴板、组拖拽、树选中跟随、触觉路径、面板折叠与专注模式、可访问性和窄窗重排。

检查潜在 panic 路径：

```bash
cargo cga check --config-path cga.toml
```

`cga.toml` 只放行标准库、异步运行时、渲染框架和测试工具自身的分配、析构与锁实现；`mox-hmi-*` 业务 crate 不在白名单内。

单独运行 E2E：

```bash
cargo x e2e
```

单独运行控制隧道验收：

```bash
cargo x control-e2e
```

可选环境变量：

- `CHROME_PATH`：Chrome for Testing 可执行文件路径。
- `MOX_HMI_PORT`：`dx serve` 端口。
- `MOX_HMI_URL=http://host/mox-hmi/ cargo x e2e --url-from-env`：验证已有部署或子路径构建。
- `MOX_HMI_URL=http://host/mox-hmi/ cargo x control-e2e --url-from-env`：对已有部署或子路径构建执行 MCP 控制隧道验收。

验收截图输出：

- `/tmp/mox-hmi-2d.png`
- `/tmp/mox-hmi-3d.png`
- `/tmp/mox-hmi-layout.png`
- `/tmp/mox-hmi-focus.png`
- `/tmp/mox-hmi-runtime.png`
- `/tmp/mox-hmi-ai-control.png`

失败时生成 `/tmp/mox-hmi-failure.png` 并打印最后 100 行浏览器日志。

## 字体许可

2D/3D 画面文字和空间设备标签使用完整的 Noto Serif CJK SC（Regular）：Bevy 场景读取 `NotoSerifCJKsc-Regular.otf`，Web 字体文件位于 `crates/hmi-ui/assets/web-fonts.css`；界面外壳使用 Avenir Next / SF Pro / PingFang SC 等系统无衬线字体，数值与坐标使用系统等宽字体。完整 Noto 字体覆盖 20,992 个 CJK 统一表意文字，场景中的新增中文文案或用户输入不会缺字。许可文件位于 `apps/studio/public/assets/fonts/OFL.txt`。如需重新下载并生成 Web 字体：

```bash
cargo x font-sync
```
