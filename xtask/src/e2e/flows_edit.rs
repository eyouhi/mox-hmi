use super::*;

impl Harness {
    pub(super) fn flow_accessibility_and_reflow(&self) -> Result<(), String> {
        ensure!(
            self.eval_string("document.documentElement.lang")? == "zh-CN",
            "页面 lang 不是 zh-CN"
        );
        self.wait_until("#boot-shell 隐藏", Duration::from_secs(5), || {
            Ok(!self.visible_selector("#boot-shell")?)
        })?;

        self.click("screen-tab-screen-bas-2d")?;
        self.click("node-row-node-ahu")?;
        self.wait_visible("node-name", Duration::from_secs(5))?;

        let audit = self.eval(
            r#"(() => {
              const isVisible = (el) => {
                const style = getComputedStyle(el);
                return style.display !== 'none' && style.visibility !== 'hidden' &&
                  el.getClientRects().length > 0;
              };
              const headings = [...document.querySelectorAll('h1,h2,h3,h4,h5,h6')]
                .filter(isVisible)
                .map((el) => Number(el.tagName.slice(1)));
              const controls = [...document.querySelectorAll('input, select, textarea')]
                .filter((el) => el.type !== 'hidden' && !el.hidden && isVisible(el));
              const badControls = controls
                .filter((el) => !el.labels?.length && !el.getAttribute('aria-label') &&
                  !el.getAttribute('aria-labelledby'))
                .map((el) => el.getAttribute('data-testid') || el.id || el.tagName);
              const buttons = [...document.querySelectorAll('button')].filter(isVisible);
              const badButtons = buttons
                .filter((el) => {
                  const name = (el.getAttribute('aria-label') || el.textContent || '').trim();
                  return name.length < 2;
                })
                .map((el) => el.getAttribute('data-testid') || el.textContent.trim());
              return {
                headings,
                badControls,
                badButtons,
                visibleH1: [...document.querySelectorAll('h1')].filter(isVisible).length,
                mains: document.querySelectorAll('main').length,
                tablists: document.querySelectorAll('[role="tablist"]').length,
              };
            })()"#,
        )?;
        ensure!(
            audit["visibleH1"].as_u64() == Some(1),
            "可见 h1 数量不是 1: {audit}"
        );
        ensure!(
            audit["mains"].as_u64() == Some(1),
            "main 数量不是 1: {audit}"
        );
        ensure!(
            audit["tablists"].as_u64() == Some(0),
            "不应使用 ARIA tablist: {audit}"
        );
        let headings: Vec<u64> = audit["headings"]
            .as_array()
            .map(|items| items.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default();
        let mut previous = 0;
        for level in headings {
            ensure!(level <= previous + 1, "标题层级跳级: {audit}");
            previous = level;
        }
        ensure!(
            audit["badControls"].as_array().is_none_or(Vec::is_empty),
            "存在无可访问名称的控件: {audit}"
        );
        ensure!(
            audit["badButtons"].as_array().is_none_or(Vec::is_empty),
            "存在没有可访问名称的按钮: {audit}"
        );

        self.fill("node-x", "not-a-number")?;
        self.press("Enter")?;
        ensure!(
            self.attr("node-x", "aria-invalid")? == "true",
            "非法数字没有设置 aria-invalid"
        );
        self.wait_visible("error-node-x", Duration::from_secs(5))?;
        self.wait_text("field-error-live", "请输入有效数值", Duration::from_secs(5))?;
        self.fill("node-x", "650")?;
        ensure!(
            self.attr("node-x", "aria-invalid")? == "false",
            "恢复合法数字后 aria-invalid 仍为 true"
        );
        self.wait_until("实时错误信息清空", Duration::from_secs(5), || {
            Ok(self.text("field-error-live")?.is_empty())
        })?;
        self.focus("node-x")?;
        self.press("Escape")?;

        self.set_viewport(720, 900)?;
        self.wait_until("切换到 720x900 视口", Duration::from_secs(5), || {
            self.eval_bool("window.innerWidth === 720 && window.innerHeight === 900")
        })?;
        let _ = self.stable_canvas_rect()?;
        self.wait_visible("left-panel", Duration::from_secs(5))?;
        self.wait_visible("inspector", Duration::from_secs(5))?;
        ensure!(self.no_overflow()?, "720px 视口出现横向溢出");
        self.set_viewport(1440, 900)?;
        self.wait_until("恢复到 1440x900 视口", Duration::from_secs(5), || {
            self.eval_bool("window.innerWidth === 1440 && window.innerHeight === 900")
        })?;
        let _ = self.stable_canvas_rect()?;
        Ok(())
    }

    pub(super) fn flow_selection_and_clipboard_2d(&self) -> Result<(), String> {
        self.click("screen-tab-screen-bas-2d")?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;
        thread::sleep(Duration::from_millis(500));

        self.marquee_design((295.0, 235.0), (455.0, 355.0), false)?;
        self.wait_text("selection-id", "node.valve_fresh", Duration::from_secs(5))?;
        self.marquee_design((1180.0, 245.0), (1260.0, 355.0), true)?;
        ensure!(
            self.selection_count()? == 2,
            "Shift + Option 框选没有追加第二个节点"
        );
        self.wait_visible("multi-inspector", Duration::from_secs(5))?;

        let (start_x, start_y) = self.design_to_page(375.0, 300.0)?;
        self.drag(
            (start_x, start_y),
            (start_x + 30.0, start_y + 15.0),
            12,
            None,
        )?;
        self.wait_until("组拖拽保持多选", Duration::from_secs(5), || {
            Ok(self.selection_count()? == 2)
        })?;
        self.focus_selector("#bevy-canvas")?;
        self.press_meta("z")?;
        thread::sleep(Duration::from_millis(250));

        self.click("node-row-node-valve-fresh")?;
        self.wait_value("node-x", "330", Duration::from_secs(5))?;
        self.wait_value("node-y", "260", Duration::from_secs(5))?;
        self.click("node-row-node-valve-return")?;
        self.wait_value("node-x", "1160", Duration::from_secs(5))?;
        self.wait_value("node-y", "260", Duration::from_secs(5))?;

        self.click("node-row-node-valve-fresh")?;
        self.focus_selector("#bevy-canvas")?;
        self.press_meta("c")?;
        self.press_meta("v")?;
        self.wait_text(
            "selection-id",
            "node.valve_fresh.copy1",
            Duration::from_secs(5),
        )?;
        self.wait_visible("node-row-node-valve-fresh-copy1", Duration::from_secs(5))?;
        self.press_meta("z")?;
        self.wait_absent("node-row-node-valve-fresh-copy1", Duration::from_secs(5))?;

        self.click("node-row-node-valve-fresh")?;
        self.focus_selector("#bevy-canvas")?;
        self.press_meta("x")?;
        self.wait_absent("node-row-node-valve-fresh", Duration::from_secs(5))?;
        self.wait_text("selection-id", "未选择", Duration::from_secs(5))?;
        self.press_meta("z")?;
        self.wait_visible("node-row-node-valve-fresh", Duration::from_secs(5))?;

        self.focus_selector("#bevy-canvas")?;
        self.press_meta("a")?;
        ensure!(self.selection_count()? > 10, "Command+A 没有全选可见节点");
        self.press("Escape")?;
        ensure!(self.selection_count()? == 0, "Escape 没有清空选择");

        self.focus_selector("#bevy-canvas")?;
        let rect = self.stable_canvas_rect()?;
        self.drag(
            (rect.x + 20.0, rect.y + 20.0),
            (rect.x + rect.width * 0.82, rect.y + rect.height * 0.85),
            12,
            None,
        )?;
        thread::sleep(Duration::from_millis(250));
        ensure!(
            self.selection_count()? == 0,
            "2D 空白处普通拖拽不应触发框选"
        );
        Ok(())
    }

    pub(super) fn marquee_design(
        &self,
        start: (f64, f64),
        end: (f64, f64),
        shift: bool,
    ) -> Result<(), String> {
        let rect = self.stable_canvas_rect()?;
        let start = self.design_to_page_with(rect, start.0, start.1);
        let end = self.design_to_page_with(rect, end.0, end.1);
        if std::env::var_os("MOX_E2E_DEBUG").is_some() {
            eprintln!("marquee canvas={rect:?} start={start:?} end={end:?} shift={shift}");
        }
        self.focus_selector("#bevy-canvas")?;
        self.set_alt_held(true)?;
        if shift {
            self.set_shift_held(true, true)?;
        }
        let modifiers = 1 | if shift { 8 } else { 0 };
        let result = self.drag(start, end, 12, Some(modifiers));
        if shift {
            self.set_shift_held(false, true)?;
        }
        self.set_alt_held(false)?;
        if std::env::var_os("MOX_E2E_DEBUG").is_some() && result.is_ok() {
            eprintln!("marquee selection={:?}", self.selection_count());
        }
        result
    }

    pub(super) fn stable_canvas_rect(&self) -> Result<Rect, String> {
        let mut previous = self.canvas_rect()?;
        self.wait_until("画布布局稳定", Duration::from_secs(5), || {
            thread::sleep(Duration::from_millis(50));
            let current = self.canvas_rect()?;
            let stable = (current.x - previous.x).abs() < 0.5
                && (current.y - previous.y).abs() < 0.5
                && (current.width - previous.width).abs() < 0.5
                && (current.height - previous.height).abs() < 0.5;
            previous = current;
            Ok(stable)
        })?;
        Ok(previous)
    }

    pub(super) fn flow_selection_and_group_drag_3d(&self) -> Result<(), String> {
        self.click("screen-tab-screen-bas-3d")?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        thread::sleep(Duration::from_millis(1_200));
        let rect = self.canvas_rect()?;

        let gizmo_before = self.axis_gizmo_x_position()?;
        let orbit_start = (rect.x + 20.0, rect.y + 20.0);
        let orbit_end = (rect.x + 110.0, rect.y + 75.0);
        self.drag(orbit_start, orbit_end, 10, None)?;
        self.wait_until(
            "3D 空白处单指拖拽旋转视角",
            Duration::from_secs(5),
            || {
                let gizmo_after = self.axis_gizmo_x_position()?;
                Ok(
                    (gizmo_after.0 - gizmo_before.0).abs() + (gizmo_after.1 - gizmo_before.1).abs()
                        > 1.0,
                )
            },
        )?;

        self.focus_selector("#bevy-canvas")?;
        self.press("Home")?;
        thread::sleep(Duration::from_millis(300));

        let marquee_start = (rect.x + 20.0, rect.y + 20.0);
        let marquee_end = (rect.x + rect.width * 0.82, rect.y + rect.height * 0.85);
        self.set_alt_held(true)?;
        let marquee = self.drag(marquee_start, marquee_end, 16, Some(1));
        self.set_alt_held(false)?;
        marquee?;
        self.wait_until("3D 框选选中设备", Duration::from_secs(5), || {
            Ok(self.selection_count()? >= 2)
        })?;
        self.wait_visible("multi-inspector", Duration::from_secs(5))?;
        self.wait_text("multi-inspector", "AHU-01", Duration::from_secs(5))?;
        self.wait_text("multi-inspector", "SF-01", Duration::from_secs(5))?;

        let start = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        self.drag(start, (start.0 + 90.0, start.1 + 28.0), 12, None)?;
        thread::sleep(Duration::from_millis(500));
        self.click("node-row-node-3d-ahu")?;
        let x_after = self
            .input_value("node-position-x")?
            .parse::<f64>()
            .unwrap_or(0.0);
        ensure!(x_after != 0.0, "拖拽选中的 3D 设备没有移动整组");
        self.click("undo-button")?;
        self.wait_value("node-position-x", "0", Duration::from_secs(5))?;

        self.click("node-row-node-3d-supply-fan")?;
        self.wait_value("node-position-x", "-4.2", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_shortcut_isolation_in_text_fields(&self) -> Result<(), String> {
        self.click("screen-tab-screen-bas-2d")?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;
        thread::sleep(Duration::from_millis(500));
        self.click("node-row-node-ahu")?;
        self.focus_selector("#bevy-canvas")?;
        self.press_meta("c")?;

        self.focus("node-x")?;
        self.press_meta("a")?;
        ensure!(
            self.selection_count()? == 1,
            "输入框内 Command+A 选中了画布"
        );
        self.press_meta("d")?;
        ensure!(
            self.count("node-row-node-ahu-copy1")? == 0,
            "输入框内 Command+D 复制了节点"
        );
        self.press_meta("v")?;
        ensure!(
            self.count("node-row-node-ahu-copy1")? == 0,
            "输入框内 Command+V 粘贴了节点"
        );
        self.press("Backspace")?;
        self.wait_visible("node-row-node-ahu", Duration::from_secs(5))?;
        ensure!(self.selection_count()? == 1, "编辑输入框清空了画布选择");
        self.fill("node-x", "650")?;
        self.focus_selector("#bevy-canvas")?;
        Ok(())
    }

    pub(super) fn flow_input_capability_audit(&self) -> Result<(), String> {
        self.click("screen-tab-screen-bas-2d")?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;
        thread::sleep(Duration::from_millis(600));
        self.click("node-row-node-ahu")?;
        self.wait_text("selection-id", "node.ahu", Duration::from_secs(5))?;
        ensure!(
            self.eval_string("document.activeElement?.id")? == "bevy-canvas",
            "从场景树选择节点后画布没有获得焦点"
        );

        self.press_meta("d")?;
        self.wait_text("selection-id", "node.ahu.copy1", Duration::from_secs(5))?;
        self.wait_visible("node-row-node-ahu-copy1", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_absent("node-row-node-ahu-copy1", Duration::from_secs(5))?;
        self.click("node-row-node-ahu")?;

        let zoom_before = self.zoom_percent()?;
        self.dispatch_wheel(-120.0, 1)?;
        self.wait_zoom_greater("向上滚动应放大 2D 画布", zoom_before)?;
        let zoom_after_wheel = self.zoom_percent()?;
        self.dispatch_safari_pinch(1.12, 4)?;
        self.wait_zoom_greater("向外捏合应放大 2D 画布", zoom_after_wheel)?;
        self.click("reset-view-button")?;
        self.wait_text("zoom-value", "100%", Duration::from_secs(2))?;

        self.press_gamepad_button(2)?;
        self.wait_text("selection-id", "node.ahu.copy1", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.click("node-row-node-ahu")?;

        self.open_gamepad_menu()?;
        self.gamepad_menu_down(1)?;
        self.gamepad_menu_confirm()?;
        self.gamepad_menu_down(5)?;
        self.gamepad_menu_confirm()?;
        self.wait_text("selection-id", "未选择", Duration::from_secs(5))?;
        self.wait_absent("node-row-node-ahu", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.click("node-row-node-ahu")?;
        self.wait_text("selection-id", "node.ahu", Duration::from_secs(5))?;

        self.focus_selector("#bevy-canvas")?;
        self.press("ArrowRight")?;
        self.wait_value("node-x", "651", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;
        self.open_gamepad_menu()?;
        self.gamepad_menu_down(3)?;
        self.gamepad_menu_confirm()?;
        self.wait_value("node-x", "651", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_value("node-x", "650", Duration::from_secs(5))?;

        self.open_gamepad_menu()?;
        self.gamepad_menu_down(6)?;
        self.gamepad_menu_confirm()?;
        self.gamepad_menu_down(1)?;
        self.gamepad_menu_confirm()?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        self.wait_absent("screen-loading", Duration::from_secs(5))?;
        thread::sleep(Duration::from_millis(1_500));
        self.click("node-row-node-3d-ahu")?;
        self.wait_text("selection-id", "node.3d.ahu", Duration::from_secs(5))?;
        let gizmo_before = self.eval(
            "(() => { const el = document.querySelector('.axis-gizmo-label.is-x'); if (!el) return null; const r = el.getBoundingClientRect(); return { x: r.x, y: r.y }; })()",
        )?;
        let position_before = self.input_value("node-position-x")?;
        self.set_gamepad_axis(2, 0.7)?;
        thread::sleep(Duration::from_millis(700));
        self.set_gamepad_axis(2, 0.0)?;
        ensure!(!gizmo_before.is_null(), "3D 坐标方位标识没有布局区域");
        self.wait_until("DualSense 右摇杆旋转 3D 相机", Duration::from_secs(5), || {
            let gizmo_after = self.eval(
                "(() => { const el = document.querySelector('.axis-gizmo-label.is-x'); if (!el) return null; const r = el.getBoundingClientRect(); return { x: r.x, y: r.y }; })()",
            )?;
            if gizmo_after.is_null() {
                return Ok(false);
            }
            let gizmo_dx = gizmo_after["x"].as_f64().unwrap_or(0.0)
                - gizmo_before["x"].as_f64().unwrap_or(0.0);
            let gizmo_dy = gizmo_after["y"].as_f64().unwrap_or(0.0)
                - gizmo_before["y"].as_f64().unwrap_or(0.0);
            Ok(gizmo_dx.abs() + gizmo_dy.abs() > 1.0)
        })?;
        ensure!(
            self.input_value("node-position-x")? == position_before,
            "3D 相机平移移动了选中设备"
        );
        self.press_meta("d")?;
        self.wait_text("selection-id", "node.3d.ahu.copy1", Duration::from_secs(5))?;
        self.wait_value("node-position-x", "0.5", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_text("selection-id", "未选择", Duration::from_secs(5))?;
        self.wait_absent("node-row-node-3d-ahu-copy1", Duration::from_secs(5))?;

        self.open_gamepad_menu()?;
        self.gamepad_menu_down(6)?;
        self.gamepad_menu_confirm()?;
        self.gamepad_menu_confirm()?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;
        self.wait_absent("screen-loading", Duration::from_secs(5))?;
        self.click("node-row-node-ahu")?;
        self.wait_text("selection-id", "node.ahu", Duration::from_secs(5))?;
        Ok(())
    }
}
