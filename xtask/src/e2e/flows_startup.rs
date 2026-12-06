use super::*;

impl Harness {
    pub(super) fn flow_startup(&self) -> Result<(), String> {
        let mut boot_state = Value::Null;
        self.wait_until(
            "启动 loading spinner 可见",
            Duration::from_secs(30),
            || {
                boot_state = self.eval(
                    r#"(() => {
                  const shell = document.querySelector('#boot-shell');
                  const spinner = document.querySelector('#boot-shell .boot-spinner');
                  const style = spinner ? getComputedStyle(spinner) : null;
                  return {
                    shell: !!shell,
                    spinner: !!spinner,
                    display: style?.display ?? '',
                    visibility: style?.visibility ?? '',
                    animationName: style?.animationName ?? '',
                    rects: spinner?.getClientRects().length ?? 0,
                    mainLength: document.querySelector('#main')?.children.length ?? -1,
                  };
                })()"#,
                )?;
                Ok(boot_state["shell"].as_bool() == Some(true)
                    && boot_state["spinner"].as_bool() == Some(true)
                    && boot_state["visibility"].as_str() != Some("hidden")
                    && boot_state["animationName"]
                        .as_str()
                        .is_some_and(|name| name != "none"))
            },
        )
        .map_err(|error| format!("{error}: {boot_state}"))?;
        thread::sleep(Duration::from_millis(900));
        self.eval("localStorage.clear()")?;
        self.reload()?;
        self.wait_ready()?;
        ensure!(self.eval_bool("!!navigator.gpu")?, "navigator.gpu 不可用");
        let logs = self.logs()?;
        ensure!(
            logs.iter().any(|line| line.contains("BrowserWebGpu")),
            "缺少 BrowserWebGpu 初始化日志"
        );
        ensure!(
            logs.iter()
                .any(|line| line.contains("MOX HMI runtime ready")),
            "缺少 MOX HMI runtime ready 日志"
        );
        ensure!(
            self.count_selector("#bevy-canvas")? == 1,
            "Bevy 画布数量不是 1"
        );
        Ok(())
    }

    pub(super) fn flow_default_project(&self) -> Result<(), String> {
        ensure!(
            self.text("project-name")?.contains("BAS"),
            "默认工业项目名称缺失"
        );
        ensure!(
            self.count("screen-tab-screen-station-hvac-major")? == 1,
            "缺少默认环控大系统 2D 画面"
        );
        ensure!(
            self.count("screen-tab-screen-station-hvac-major-3d")? == 1,
            "环控大系统缺少配套 3D 画面"
        );
        ensure!(
            self.attr("screen-tab-screen-station-hvac-major", "aria-current")? == "page",
            "默认启动画面不是环控大系统"
        );
        ensure!(
            self.count("screen-tab-screen-bas-2d")? == 1,
            "缺少默认 2D 画面"
        );
        ensure!(
            self.count("screen-tab-screen-bas-3d")? == 1,
            "缺少默认 3D 画面"
        );
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;

        self.click("screen-tab-screen-station-hvac-major-3d")?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        self.click("screen-tab-screen-station-hvac-major")?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;

        self.click("screen-tab-screen-bas-3d")?;
        self.wait_visible("screen-loading", Duration::from_secs(1))?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        self.wait_absent("screen-loading", Duration::from_secs(2))?;

        self.click("screen-tab-screen-bas-2d")?;
        self.wait_visible("screen-loading", Duration::from_secs(1))?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;
        self.wait_absent("screen-loading", Duration::from_secs(2))?;
        Ok(())
    }

    pub(super) fn flow_create_3d_screen(&self) -> Result<(), String> {
        self.click("add-screen")?;
        self.wait_visible("add-screen-2d", Duration::from_secs(5))?;
        self.wait_visible("add-screen-3d", Duration::from_secs(5))?;
        self.click("add-screen-3d")?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        self.wait_visible("screen-tab-screen-new-1", Duration::from_secs(5))?;
        ensure!(
            self.attr("screen-tab-screen-new-1", "aria-current")? == "page",
            "新建 3D 画面未成为当前标签页"
        );
        thread::sleep(Duration::from_millis(600));
        self.click("screen-tab-screen-bas-2d")?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_operation_guide(&self) -> Result<(), String> {
        self.click("guide-button")?;
        self.wait_visible("guide-dialog", Duration::from_secs(5))?;
        self.wait_text(
            "guide-content",
            "新建 2D 或 3D 画面",
            Duration::from_secs(5),
        )?;
        self.click("guide-tab-2d")?;
        self.wait_text("guide-content", "2D：PS5 DualSense", Duration::from_secs(5))?;
        self.wait_text("guide-content", "触控板双指滚动", Duration::from_secs(5))?;
        self.wait_text(
            "guide-content",
            "DualSense 触摸板按下",
            Duration::from_secs(5),
        )?;
        self.wait_text(
            "guide-content",
            "参数模式：方向键 ← / →",
            Duration::from_secs(5),
        )?;
        self.click("guide-tab-3d")?;
        self.wait_text("guide-content", "3D：PS5 DualSense", Duration::from_secs(5))?;
        self.wait_text(
            "guide-content",
            "3D：键盘（先点击画布）",
            Duration::from_secs(5),
        )?;
        self.wait_text("guide-content", "拖拽设备", Duration::from_secs(5))?;
        self.click("guide-tab-gamepad")?;
        self.wait_text("guide-content", "组件库：手柄添加", Duration::from_secs(5))?;
        self.wait_text(
            "guide-content",
            "数据字典：浏览与选中 Tag",
            Duration::from_secs(5),
        )?;
        ensure!(
            self.eval_bool(
                "(() => { const el = document.querySelector('[data-testid=\"guide-content\"]'); return el ? el.scrollHeight > el.clientHeight : false; })()"
            )?,
            "手柄操作指引未形成独立滚动区域"
        );
        ensure!(
            self.eval_bool(
                "(() => { const el = document.querySelector('[data-testid=\"guide-content\"]'); el.scrollTop = el.scrollHeight; return el.scrollTop + el.clientHeight >= el.scrollHeight - 1; })()"
            )?,
            "手柄操作指引无法滚动到底部"
        );
        self.click("guide-close")?;
        self.wait_absent("guide-dialog", Duration::from_secs(5))?;

        self.focus_selector("#bevy-canvas")?;
        ensure!(
            self.eval_string("document.activeElement?.id")? == "bevy-canvas",
            "画布未获得焦点"
        );
        self.press("F1")?;
        self.wait_visible("guide-dialog", Duration::from_secs(5))?;
        self.press("Escape")?;
        self.wait_absent("guide-dialog", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_select_2d(&self) -> Result<(), String> {
        thread::sleep(Duration::from_millis(1_500));
        let (x, y) = self.design_to_page(780.0, 340.0)?;
        self.click_at(x, y)?;
        thread::sleep(Duration::from_secs(3));
        self.wait_text("selection-id", "node.ahu", Duration::from_secs(15))?;
        self.wait_value("node-name", "AHU-01", Duration::from_secs(5))?;

        let (snap_x, snap_y) = self.design_to_page(805.0, 455.0)?;
        self.drag((x, y), (snap_x, snap_y), 12, None)?;
        self.wait_value("node-x", "670", Duration::from_secs(5))?;
        self.wait_value("node-y", "360", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;
        self.wait_value("node-y", "250", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_keyboard_nudge_2d(&self) -> Result<(), String> {
        self.focus_selector("#bevy-canvas")?;
        self.press("ArrowRight")?;
        self.wait_value("node-x", "651", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;

        self.focus_selector("#bevy-canvas")?;
        self.press_shift("ArrowRight")?;
        self.wait_value("node-x", "660", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_gamepad_2d(&self) -> Result<(), String> {
        self.wait_text("gamepad-status", "DualSense", Duration::from_secs(10))?;
        let (x, y) = self.design_to_page(780.0, 340.0)?;
        self.click_at(x, y)?;
        self.wait_text("selection-id", "node.ahu", Duration::from_secs(5))?;
        thread::sleep(Duration::from_millis(250));

        self.set_gamepad_axis(0, 0.8)?;
        self.flush_frames(4)?;
        self.set_gamepad_axis(0, 0.0)?;
        self.flush_frames(2)?;
        let moved = self.input_value("node-x")?.parse::<f64>().unwrap_or(650.0);
        ensure!(moved != 650.0, "DualSense 左摇杆没有移动 2D 节点");
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;

        let (snap_x, snap_y) = self.design_to_page(805.0, 455.0)?;
        self.drag((x, y), (snap_x, snap_y), 12, None)?;
        self.wait_until(
            "对齐时触发 DualSense 振动",
            Duration::from_secs(5),
            || {
                let haptic = self.eval("window.__moxPadMock.lastHaptic")?;
                Ok(haptic["type"].as_str() == Some("dual-rumble"))
            },
        )?;
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;

        self.press_gamepad_button(8)?;
        self.wait_visible("guide-dialog", Duration::from_secs(5))?;
        self.press_gamepad_button(1)?;
        self.wait_absent("guide-dialog", Duration::from_secs(5))?;
        self.wait_text("selection-id", "node.ahu", Duration::from_secs(5))?;

        self.press_gamepad_button(17)?;
        self.wait_visible("controller-tuning", Duration::from_secs(5))?;
        self.wait_text("controller-tuning", "X", Duration::from_secs(5))?;
        self.press_gamepad_button(15)?;
        self.wait_value("node-x", "651", Duration::from_secs(5))?;
        self.press_gamepad_button(13)?;
        self.wait_text("controller-tuning", "Y", Duration::from_secs(5))?;
        self.press_gamepad_button(14)?;
        self.wait_value("node-y", "249", Duration::from_secs(5))?;
        self.press_gamepad_button(1)?;
        self.wait_absent("controller-tuning", Duration::from_secs(5))?;
        self.wait_text("selection-id", "node.ahu", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;
        self.wait_value("node-y", "250", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_edit_and_undo(&self) -> Result<(), String> {
        self.wait_value("node-x", "650", Duration::from_secs(5))?;
        self.fill("node-x", "700")?;
        self.press("Enter")?;
        self.wait_value("node-x", "700", Duration::from_secs(5))?;
        self.fill("node-x", "820")?;
        self.press("Enter")?;
        self.wait_value("node-x", "820", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_value("node-x", "700", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;
        Ok(())
    }
}
