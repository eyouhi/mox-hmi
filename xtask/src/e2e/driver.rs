use super::*;

impl Harness {
    pub fn launch() -> Result<Self, String> {
        let chrome = chrome_path()?;
        let args: Vec<&OsStr> = BROWSER_ARGS.iter().map(OsStr::new).collect();
        let options = LaunchOptions::default_builder()
            .path(Some(chrome))
            .headless(true)
            .sandbox(false)
            .enable_gpu(true)
            .window_size(Some((1440, 900)))
            .idle_browser_timeout(IDLE_BROWSER_TIMEOUT)
            .args(args)
            .build()
            .map_err(|error| format!("无法创建 Chrome 启动参数: {error}"))?;
        let browser = Browser::new(options).map_err(|error| format!("无法启动 Chrome: {error}"))?;
        let tab = Self::open_tab(&browser)?;
        Ok(Self {
            tab: RwLock::new(tab),
            browser,
            current_flow: 0,
            only_flow: None,
            from_flow: None,
        })
    }

    pub(super) fn open_tab(browser: &Browser) -> Result<Arc<Tab>, String> {
        let tab = browser
            .new_tab()
            .map_err(|error| format!("无法创建浏览器标签页: {error}"))?;
        tab.activate()
            .map_err(|error| format!("无法激活浏览器标签页: {error}"))?;
        tab.call_method(Page::AddScriptToEvaluateOnNewDocument {
            source: GAMEPAD_MOCK.to_string(),
            world_name: None,
            include_command_line_api: None,
            run_immediately: None,
        })
        .map_err(|error| format!("无法注入手柄模拟: {error}"))?;
        tab.call_method(Page::AddScriptToEvaluateOnNewDocument {
            source: LOG_HOOK.to_string(),
            world_name: None,
            include_command_line_api: None,
            run_immediately: None,
        })
        .map_err(|error| format!("无法注入控制台日志钩子: {error}"))?;
        Ok(tab)
    }

    pub(super) fn tab(&self) -> Result<Arc<Tab>, String> {
        self.tab
            .read()
            .map(|tab| Arc::clone(&tab))
            .map_err(|_| "浏览器标签页状态锁已损坏".to_string())
    }

    pub fn navigate(&self, url: &str) -> Result<(), String> {
        self.tab()?
            .navigate_to(url)
            .map_err(|error| format!("无法打开 {url}: {error}"))?;
        Ok(())
    }

    pub fn reload(&self) -> Result<(), String> {
        self.tab()?
            .reload(true, None)
            .map_err(|error| format!("无法刷新浏览器标签页: {error}"))?;
        thread::sleep(Duration::from_millis(250));
        self.browser
            .get_version()
            .map_err(|error| format!("刷新后浏览器连接已关闭: {error}"))?;
        Ok(())
    }

    pub fn wait_ready(&self) -> Result<(), String> {
        let mut state = Value::Null;
        self.wait_until("WebGPU 与编辑界面就绪", Duration::from_secs(180), || {
            state = self.eval(&format!(
                "(() => {{ const status = {}; const shell = {}; return {{ url: location.href, status: status?.textContent ?? null, alert: document.querySelector('[role=\"alert\"]')?.textContent ?? null, shell: !!shell, shellHeight: shell?.getBoundingClientRect().height ?? 0 }}; }})()",
                testid_expr("webgpu-status"),
                testid_expr("app-shell")
            ))?;
            Ok(state["status"]
                .as_str()
                .is_some_and(|text| text.contains("WebGPU ready"))
                && state["shellHeight"].as_f64().unwrap_or(0.0) > 0.0)
        })
        .map_err(|error| format!("{error}: {state}"))
    }

    pub fn eval(&self, expression: &str) -> Result<Value, String> {
        let wrapped = format!("JSON.stringify(({expression}))");
        let object = self
            .tab()?
            .evaluate(&wrapped, true)
            .map_err(|error| format!("执行页面脚本失败: {error}"))?;
        match object.value {
            Some(Value::String(serialized)) => serde_json::from_str(&serialized)
                .map_err(|error| format!("页面返回值不是合法 JSON: {error}")),
            Some(value) => Ok(value),
            None => Ok(Value::Null),
        }
    }

    pub(crate) fn eval_bool(&self, expression: &str) -> Result<bool, String> {
        Ok(self.eval(expression)?.as_bool().unwrap_or(false))
    }

    pub(super) fn eval_string(&self, expression: &str) -> Result<String, String> {
        Ok(self
            .eval(expression)?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    pub fn wait_until(
        &self,
        description: &str,
        timeout: Duration,
        mut condition: impl FnMut() -> Result<bool, String>,
    ) -> Result<(), String> {
        let deadline = Instant::now() + timeout;
        loop {
            if condition()? {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(format!("等待超时: {description}"));
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    pub(crate) fn wait_text(
        &self,
        testid: &str,
        expected: &str,
        timeout: Duration,
    ) -> Result<(), String> {
        let mut current = String::new();
        let mut count = 0;
        self.wait_until(&format!("{testid} 包含 `{expected}`"), timeout, || {
            count = self.count(testid)?;
            current = self.text(testid)?;
            Ok(current.contains(expected))
        })
        .map_err(|error| format!("{error}; {testid} 数量={count}, 当前文本={current:?}"))
    }

    pub(super) fn wait_text_ne(
        &self,
        testid: &str,
        previous: &str,
        timeout: Duration,
    ) -> Result<(), String> {
        self.wait_until(&format!("{testid} 文本发生变化"), timeout, || {
            Ok(self.text(testid)? != previous)
        })
    }

    pub(super) fn zoom_percent(&self) -> Result<f64, String> {
        let text = self.text("zoom-value")?;
        text.trim_end_matches('%')
            .parse()
            .map_err(|error| format!("无法解析缩放值 `{text}`: {error}"))
    }

    pub(super) fn wait_zoom_greater(&self, description: &str, previous: f64) -> Result<(), String> {
        self.wait_until(description, Duration::from_secs(2), || {
            Ok(self.zoom_percent()? > previous)
        })
    }

    pub(super) fn wait_value(
        &self,
        testid: &str,
        expected: &str,
        timeout: Duration,
    ) -> Result<(), String> {
        self.wait_until(&format!("{testid} 值等于 `{expected}`"), timeout, || {
            Ok(self.input_value(testid)? == expected)
        })
    }

    pub(crate) fn wait_visible(&self, testid: &str, timeout: Duration) -> Result<(), String> {
        self.wait_until(&format!("{testid} 可见"), timeout, || {
            self.visible_testid(testid)
        })
    }

    pub(super) fn wait_absent(&self, testid: &str, timeout: Duration) -> Result<(), String> {
        self.wait_until(&format!("{testid} 消失"), timeout, || {
            Ok(!self.visible_testid(testid)?)
        })
    }

    pub(crate) fn visible_testid(&self, testid: &str) -> Result<bool, String> {
        self.eval_bool(&format!(
            "(() => {{ const el = {}; if (!el) return false; const style = getComputedStyle(el); return style.display !== 'none' && style.visibility !== 'hidden' && el.getClientRects().length > 0; }})()",
            testid_expr(testid)
        ))
    }

    pub(crate) fn visible_selector(&self, selector: &str) -> Result<bool, String> {
        self.eval_bool(&format!(
            "(() => {{ const el = document.querySelector({}); if (!el) return false; const style = getComputedStyle(el); return style.display !== 'none' && style.visibility !== 'hidden' && el.getClientRects().length > 0; }})()",
            json_string(selector)
        ))
    }

    pub(super) fn count(&self, testid: &str) -> Result<usize, String> {
        Ok(self
            .eval(&format!(
                "document.querySelectorAll('[data-testid=\"' + {} + '\"]').length",
                json_string(testid)
            ))?
            .as_u64()
            .unwrap_or(0) as usize)
    }

    pub(super) fn count_selector(&self, selector: &str) -> Result<usize, String> {
        Ok(self
            .eval(&format!(
                "document.querySelectorAll({}).length",
                json_string(selector)
            ))?
            .as_u64()
            .unwrap_or(0) as usize)
    }

    pub(crate) fn text(&self, testid: &str) -> Result<String, String> {
        self.eval_string(&format!(
            "(() => {{ const el = {}; return el ? el.textContent : ''; }})()",
            testid_expr(testid)
        ))
    }

    pub(super) fn input_value(&self, testid: &str) -> Result<String, String> {
        self.eval_string(&format!(
            "(() => {{ const el = {}; return el ? String(el.value ?? '') : ''; }})()",
            testid_expr(testid)
        ))
    }

    pub(super) fn attr(&self, testid: &str, name: &str) -> Result<String, String> {
        self.eval_string(&format!(
            "(() => {{ const el = {}; return el ? String(el.getAttribute({}) ?? '') : ''; }})()",
            testid_expr(testid),
            json_string(name)
        ))
    }

    pub(crate) fn click(&self, testid: &str) -> Result<(), String> {
        let clicked = self.eval_bool(&format!(
            "(() => {{ const el = {}; if (!el) return false; el.click(); return true; }})()",
            testid_expr(testid)
        ))?;
        ensure!(clicked, "找不到可点击元素: {testid}");
        Ok(())
    }

    pub(crate) fn click_selector(&self, selector: &str) -> Result<(), String> {
        let clicked = self.eval_bool(&format!(
            "(() => {{ const el = document.querySelector({}); if (!el) return false; el.click(); return true; }})()",
            json_string(selector)
        ))?;
        ensure!(clicked, "找不到可点击元素: {selector}");
        Ok(())
    }

    pub(crate) fn click_by_label(&self, label: &str) -> Result<(), String> {
        let clicked = self.eval_bool(&format!(
            "(() => {{ const el = [...document.querySelectorAll('button')].find((button) => (button.getAttribute('aria-label') || button.textContent || '').trim() === {}); if (!el) return false; el.click(); return true; }})()",
            json_string(label)
        ))?;
        ensure!(clicked, "找不到按钮: {label}");
        Ok(())
    }

    pub(super) fn center_of(&self, testid: &str) -> Result<(f64, f64), String> {
        let value = self.eval(&format!(
            "(() => {{ const el = {}; if (!el) return null; const r = el.getBoundingClientRect(); return {{ x: r.x + r.width / 2, y: r.y + r.height / 2 }}; }})()",
            testid_expr(testid)
        ))?;
        ensure!(!value.is_null(), "找不到元素: {testid}");
        Ok((
            value["x"].as_f64().unwrap_or(0.0),
            value["y"].as_f64().unwrap_or(0.0),
        ))
    }

    pub(super) fn focus(&self, testid: &str) -> Result<(), String> {
        let focused = self.eval_bool(&format!(
            "(() => {{ const el = {}; if (!el) return false; el.focus(); return document.activeElement === el; }})()",
            testid_expr(testid)
        ))?;
        ensure!(focused, "无法聚焦元素: {testid}");
        Ok(())
    }

    pub(super) fn focus_selector(&self, selector: &str) -> Result<(), String> {
        let focused = self.eval_bool(&format!(
            "(() => {{ const el = document.querySelector({}); if (!el) return false; el.focus(); return document.activeElement === el; }})()",
            json_string(selector)
        ))?;
        ensure!(focused, "无法聚焦元素: {selector}");
        Ok(())
    }

    pub(super) fn fill(&self, testid: &str, value: &str) -> Result<(), String> {
        self.focus(testid)?;
        let filled = self.eval_bool(&format!(
            "(() => {{ const el = {}; if (!el) return false; const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; setter.call(el, {}); el.dispatchEvent(new Event('input', {{ bubbles: true }})); el.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()",
            testid_expr(testid),
            json_string(value)
        ))?;
        ensure!(filled, "无法填写输入框: {testid}");
        thread::sleep(Duration::from_millis(50));
        Ok(())
    }

    pub(super) fn press(&self, key: &str) -> Result<(), String> {
        self.tab()?
            .press_key(key)
            .map_err(|error| format!("无法发送按键 {key}: {error}"))?;
        self.flush_frame()
    }

    pub(super) fn press_meta(&self, key: &str) -> Result<(), String> {
        self.press_modifier("Meta", "MetaLeft", 91, 4, true)?;
        self.tab()?
            .press_key_with_modifiers(key, Some(&[ModifierKey::Meta]))
            .map_err(|error| format!("无法发送 Command+{key}: {error}"))?;
        self.flush_frame()?;
        self.press_modifier("Meta", "MetaLeft", 91, 4, false)?;
        self.flush_frame()
    }

    pub(super) fn press_shift(&self, key: &str) -> Result<(), String> {
        // Chrome's CDP synthesizes a Shift keyup before the modified key arrives,
        // so send DOM keyboard events in separate frames to exercise the same
        // winit path while keeping the modifier held.
        let dispatch = |event: &str, key: &str, code: &str, shift: bool| {
            self.eval_bool(&format!(
                "(() => {{ const el = document.querySelector('#bevy-canvas'); if (!el) return false; el.dispatchEvent(new KeyboardEvent({}, {{ key: {}, code: {}, shiftKey: {}, bubbles: true, cancelable: true }})); return true; }})()",
                json_string(event),
                json_string(key),
                json_string(code),
                shift
            ))
        };
        ensure!(
            dispatch("keydown", "Shift", "ShiftLeft", true)?,
            "无法发送 Shift 按下"
        );
        self.flush_frame()?;
        ensure!(
            dispatch("keydown", key, key, true)?,
            "无法发送 Shift+键按下"
        );
        self.flush_frame()?;
        ensure!(dispatch("keyup", key, key, true)?, "无法发送 Shift+键抬起");
        ensure!(
            dispatch("keyup", "Shift", "ShiftLeft", false)?,
            "无法发送 Shift 抬起"
        );
        self.flush_frame()
    }
}
