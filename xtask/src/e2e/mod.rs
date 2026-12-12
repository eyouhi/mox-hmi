use crate::server::{DevServer, choose_port};
use headless_chrome::{
    Browser, LaunchOptions, Tab,
    browser::tab::ModifierKey,
    protocol::cdp::{Emulation, Input, Page},
};
use serde_json::Value;
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, RwLock},
    thread,
    time::{Duration, Instant},
};

const TOTAL_FLOWS: usize = 23;
const DEFAULT_CHROME: &str = "/tmp/chrome-dl/app/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing";
const BROWSER_ARGS: &[&str] = &[
    "--enable-unsafe-webgpu",
    "--enable-features=WebGPU",
    "--enable-blink-features=WebMCP",
    "--ignore-gpu-blocklist",
    "--disable-gpu-sandbox",
    "--disable-background-timer-throttling",
    "--disable-renderer-backgrounding",
    "--disable-backgrounding-occluded-windows",
    "--disable-features=CalculateNativeWinOcclusion,IntensiveWakeUpThrottling",
];

// headless_chrome 的浏览器级事件循环空闲超过这个时长就会退出，之后任何浏览器级事件
// （例如整页刷新引起的 TargetInfoChanged）都会让传输层关闭整条连接。全量验收里
// 流程 3 与流程 23 的刷新之间可能好几分钟没有浏览器级事件，所以留足余量。
// 这个值同时也是单次 CDP 调用的等待上限。
const IDLE_BROWSER_TIMEOUT: Duration = Duration::from_secs(1800);

const GAMEPAD_MOCK: &str = r#"
(() => {
  const makeButton = () => {
    const button = Object.create(GamepadButton.prototype);
    Object.defineProperties(button, {
      pressed: { value: false, writable: true, configurable: true },
      touched: { value: false, writable: true, configurable: true },
      value: { value: 0, writable: true, configurable: true },
    });
    return button;
  };
  const state = {
    axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 18 }, makeButton),
    lastHaptic: null,
  };
  const pad = Object.create(Gamepad.prototype);
  Object.defineProperties(pad, {
    id: { value: 'DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)' },
    index: { value: 0 },
    connected: { value: true },
    mapping: { value: 'standard' },
    timestamp: { value: performance.now() },
    axes: { get: () => state.axes },
    buttons: { get: () => state.buttons },
    vibrationActuator: { value: {
      playEffect: (type, options) => {
        state.lastHaptic = { type, options };
        return Promise.resolve('complete');
      },
      reset: () => Promise.resolve('complete'),
    } },
  });
  Object.defineProperty(navigator, 'getGamepads', { value: () => [pad], configurable: true });
  window.__moxPadMock = state;
})();
"#;

const LOG_HOOK: &str = r#"
(() => {
  try {
    let logs = [];
    try { logs = JSON.parse(sessionStorage.getItem('__moxE2eLogs') || '[]'); } catch (_) {}
    const format = (value) => {
      if (typeof value === 'string') return value;
      try { return JSON.stringify(value); } catch (_) { return String(value); }
    };
    const push = (kind, values) => {
      try {
        logs.push('[' + kind + '] ' + values.map(format).join(' '));
        if (logs.length > 2000) logs.splice(0, logs.length - 2000);
        sessionStorage.setItem('__moxE2eLogs', JSON.stringify(logs));
      } catch (_) {}
    };
    for (const kind of ['log', 'info', 'warn', 'error']) {
      const original = console[kind].bind(console);
      console[kind] = (...values) => { push(kind, values); original(...values); };
    }
    window.addEventListener('error', (event) => {
      push('pageerror', [event.message + ' @ ' + event.filename + ':' + event.lineno]);
    });
    window.addEventListener('unhandledrejection', (event) => {
      push('pageerror', [String(event.reason)]);
    });
  } catch (_) {}
})();
"#;

macro_rules! ensure {
    ($condition:expr, $($arg:tt)*) => {
        let passed = $condition;
        if !passed {
            return Err(format!($($arg)*));
        }
    };
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

pub struct Harness {
    tab: RwLock<Arc<Tab>>,
    browser: Browser,
    current_flow: usize,
    only_flow: Option<usize>,
    from_flow: Option<usize>,
}

fn json_string(value: &str) -> String {
    serde_json::to_string(value).expect("字符串必须可序列化")
}

fn testid_expr(testid: &str) -> String {
    format!(
        "document.querySelector('[data-testid=\"' + {} + '\"]')",
        json_string(testid)
    )
}

fn sanitize_test_id(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}

fn chrome_path() -> Result<PathBuf, String> {
    let candidates = [
        std::env::var_os("CHROME_PATH").map(PathBuf::from),
        Some(PathBuf::from(DEFAULT_CHROME)),
        Some(PathBuf::from(
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        )),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            "未找到 Chrome for Testing。请设置 CHROME_PATH 或把浏览器放到默认测试路径。".to_string()
        })
}

pub fn run(args: Vec<String>) -> Result<(), String> {
    let url_from_env = args.iter().any(|arg| arg == "--url-from-env");
    let release = args.iter().any(|arg| arg == "--release");
    let port = option_value(&args, "--port")
        .and_then(|value| value.parse::<u16>().ok())
        .or_else(|| {
            std::env::var("MOX_HMI_PORT")
                .ok()
                .and_then(|value| value.parse::<u16>().ok())
        })
        .unwrap_or(choose_port()?);

    let mut server = None;
    let url = if url_from_env {
        let mut url = std::env::var("MOX_HMI_URL")
            .map_err(|_| "使用 --url-from-env 时必须设置 MOX_HMI_URL".to_string())?;
        if !url.ends_with('/') {
            url.push('/');
        }
        url
    } else {
        println!(
            "Starting dx serve ({}) on http://127.0.0.1:{port}/",
            if release { "release" } else { "debug" }
        );
        let mut dev = DevServer::start(&crate::workspace_root(), port, release)?;
        dev.wait_ready()?;
        let url = dev.url.clone();
        server = Some(dev);
        url
    };

    if server.is_none() {
        wait_for_remote(&url)?;
    }

    let mut harness = Harness::launch()?;
    harness.only_flow = option_value(&args, "--flow").and_then(|value| value.parse().ok());
    harness.from_flow = option_value(&args, "--from-flow").and_then(|value| value.parse().ok());
    let result = harness.run_flows(&url);
    drop(server);
    result
}

fn wait_for_remote(url: &str) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(180);
    while Instant::now() < deadline {
        let output = Command::new("curl")
            .args(["-fsS", "--max-time", "2", url])
            .output();
        if output.is_ok_and(|output| output.status.success()) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err(format!("远端页面未就绪: {url}"))
}

fn option_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().enumerate().find_map(|(index, arg)| {
        if arg == name {
            return args.get(index + 1).map(String::as_str);
        }
        arg.strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('='))
    })
}

mod driver;
mod flows_edit;
mod flows_layout;
mod flows_scene;
mod flows_startup;
mod gamepad;
mod page;
mod pointer;
mod runner;
