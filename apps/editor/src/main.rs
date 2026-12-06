mod bevy_widget;
mod control_native;
mod haptic;
mod mcp_settings;

use control_native::NativeControl;
use dioxus::prelude::*;
use dioxus_native::{Config as NativeConfig, LogicalSize, WindowAttributes, use_window_event};
use mcp_settings::{McpSettings, mcp_endpoint};
use mox_hmi_control::{
    ControlHub,
    http::{self, HttpConfig},
};
use mox_hmi_ui::control::{NativeMcpBridge, install_native_mcp_bridge};
use parley::FontContext;
use parley::fontique::{Blob, FontInfoOverride, FontWeight};
use std::{
    env, fs,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    time::Duration,
};

const DEFAULT_PORT: u16 = 17_880;

#[derive(Debug)]
struct Options {
    port: u16,
    token: Option<String>,
}

impl Options {
    fn parse() -> Result<Self, String> {
        let mut port = DEFAULT_PORT;
        let mut token = None;
        let mut args = env::args().skip(1);

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--port" => {
                    port = next_value(&mut args, "--port")?
                        .parse()
                        .map_err(|error| format!("无效端口: {error}"))?;
                }
                "--token" => token = Some(next_value(&mut args, "--token")?),
                "-h" | "--help" => {
                    print_help();
                    std::process::exit(0);
                }
                other => return Err(format!("未知参数 `{other}`")),
            }
        }

        Ok(Self { port, token })
    }
}

fn next_value(args: &mut impl Iterator<Item = String>, option: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{option} 缺少参数值"))
}

fn print_help() {
    println!(
        "MOX HMI Studio · native Dioxus + Bevy editor\n\n\
         用法:\n  mox-hmi-editor [OPTIONS]\n\n\
         选项:\n  --port <PORT>       本地控制与 MCP 端口，默认 17880\n  \
         --token <TOKEN>     可选的控制令牌\n\n\
         MCP 默认关闭，可在应用的“AI 操作隧道”面板中启用。"
    );
}

fn main() {
    if let Err(error) = run() {
        eprintln!("mox-hmi-editor: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let options = Options::parse()?;
    install_panic_hook();
    mox_hmi_ui::bridge::initialize()?;
    mox_hmi_ui::bridge::install_native_haptic(haptic::snap);
    haptic::activate_app();

    let mcp_settings = Arc::new(McpSettings::load());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("创建 Tokio 运行时失败: {error}"))?;
    // AI 控制请求全部落盘审计，便于事后追溯谁在什么时候改了工程。
    let hub = ControlHub::with_audit_log(
        options.token.clone(),
        mox_hmi_ui::bridge::storage::native_data_dir().join("audit.log"),
    );
    let native_control = NativeControl::start(hub.clone(), runtime.handle())?;
    let http_hub = hub.clone();
    let (address_tx, address_rx) = mpsc::channel::<Result<SocketAddr, String>>();
    let server_port = options.port;
    let server_token = options.token.clone();
    let http_mcp_settings = mcp_settings.clone();

    std::thread::spawn(move || {
        runtime.block_on(async move {
            let listener = match tokio::net::TcpListener::bind(("127.0.0.1", server_port)).await {
                Ok(listener) => listener,
                Err(error) => {
                    let _ =
                        address_tx.send(Err(format!("无法监听 127.0.0.1:{server_port}: {error}")));
                    return;
                }
            };
            let address = match listener.local_addr() {
                Ok(address) => address,
                Err(error) => {
                    let _ = address_tx.send(Err(format!("读取监听地址失败: {error}")));
                    return;
                }
            };
            let _ = address_tx.send(Ok(address));
            let config = HttpConfig {
                token: server_token,
                web_dir: None,
                haptic: Some(Arc::new(haptic::snap)),
                control_enabled: Some(Arc::new(move || http_mcp_settings.enabled())),
            };
            if let Err(error) = http::serve(listener, http_hub, config).await {
                eprintln!("mox-hmi-editor: 本地服务退出: {error}");
            }
        });
    });

    let address = address_rx
        .recv_timeout(Duration::from_secs(10))
        .map_err(|_| "启动本地服务超时".to_string())??;
    eprintln!("MOX HMI Studio (native): http://{address}/");
    if mcp_settings.enabled() {
        eprintln!(
            "MCP endpoint: {}",
            mcp_endpoint(address, options.token.as_deref())
        );
    } else {
        eprintln!("MCP disabled: enable it in the AI control tunnel panel");
    }

    let enabled_settings = mcp_settings.clone();
    let toggle_settings = mcp_settings;
    let toggle_hub = hub;
    let endpoint = mcp_endpoint(address, options.token.as_deref());
    install_native_mcp_bridge(NativeMcpBridge::new(
        Arc::new(move || enabled_settings.enabled()),
        Arc::new(move |enabled| {
            toggle_settings.set_enabled(enabled)?;
            toggle_hub.mark_ai_disconnected();
            Ok(())
        }),
        Arc::new(move || endpoint.clone()),
    ))?;

    let assets = asset_path()?;
    bevy_widget::install_asset_path(assets.clone());
    mox_hmi_ui::control::install_preview_capture(bevy_widget::capture_preview)?;
    mox_hmi_ui::install_native_viewport(bevy_widget::viewport);
    control_native::install(native_control);

    let config = NativeConfig::new()
        .with_font_ctx(ui_font_context(Path::new(&assets)))
        .with_window_attributes(
            WindowAttributes::default()
                .with_title("MOX HMI Studio")
                .with_surface_size(LogicalSize::new(1440.0, 900.0))
                .with_min_surface_size(LogicalSize::new(1080.0, 680.0)),
        );
    dioxus_native::launch_cfg(EditorRoot, Vec::new(), vec![Box::new(config)]);
    Ok(())
}

/// 安装崩溃钩子：先把未落盘的修改写盘，再记录崩溃日志，最后交回默认钩子。
///
/// 只有在 UI 线程上 panic 时会话才可访问（会话是 thread-local），其他线程上的
/// panic 只会写崩溃日志。落盘调用包在 `catch_unwind` 里，避免会话正处于借用状态时
/// 在 hook 内二次 panic。
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = std::panic::catch_unwind(|| mox_hmi_ui::bridge::flush_pending_save());
        append_crash_log(info);
        previous(info);
    }));
}

fn append_crash_log(info: &std::panic::PanicHookInfo<'_>) {
    use std::io::Write;

    let dir = mox_hmi_ui::bridge::storage::native_data_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    let line = format!("[{timestamp}] {info}\n");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("crash.log"))
    {
        let _ = file.write_all(line.as_bytes());
    }
}

fn ui_font_context(assets: &Path) -> FontContext {
    let mut context = FontContext::new();
    let path = assets.join("fonts/NotoSerifCJKsc-Regular.otf");
    match fs::read(&path) {
        Ok(bytes) => {
            let blob = Blob::new(Arc::new(bytes) as _);
            context.collection.register_fonts(
                blob,
                Some(FontInfoOverride {
                    family_name: Some("Noto Serif CJK SC"),
                    weight: Some(FontWeight::NORMAL),
                    ..FontInfoOverride::default()
                }),
            );
        }
        Err(error) => eprintln!("无法加载 UI 中文字体 {}: {error}", path.display()),
    }
    context
}

#[component]
fn EditorRoot() -> Element {
    use_window_event(|event, _| {
        if let dioxus_native::winit::event::WindowEvent::PinchGesture { delta, phase, .. } = event
            && *phase != dioxus_native::winit::event::TouchPhase::Started
        {
            bevy_widget::queue_pinch(*delta as f32);
        }
    });
    rsx! {
        mox_hmi_ui::App {}
    }
}

fn asset_path() -> Result<String, String> {
    if let Some(path) = env::var_os("MOX_HMI_ASSET_DIR") {
        return Ok(PathBuf::from(path).to_string_lossy().into_owned());
    }

    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace = manifest
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| "无法定位 workspace".to_string())?;
    let mut candidates = vec![workspace.join("apps/studio/public/assets")];
    if let Ok(executable) = env::current_exe()
        && let Some(contents) = executable.parent().and_then(Path::parent)
    {
        candidates.push(contents.join("Resources/assets"));
        candidates.push(contents.join("Resources/web/assets"));
    }
    if let Ok(current) = env::current_dir() {
        candidates.push(current.join("apps/studio/public/assets"));
    }
    candidates
        .into_iter()
        .find(|path| path.is_dir())
        .map(|path| path.to_string_lossy().into_owned())
        .ok_or_else(|| "找不到 Bevy 资源目录".to_string())
}
