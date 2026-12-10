use super::*;

impl Harness {
    pub(super) fn flow_add_and_reload(&self) -> Result<(), String> {
        self.click("add-value-card")?;
        self.wait_text("selection-id", "node.value-card.", Duration::from_secs(5))?;
        let node_id = self.text("selection-id")?;
        let row_testid = format!("node-row-{}", sanitize_test_id(&node_id));
        self.wait_visible(&row_testid, Duration::from_secs(5))?;
        self.wait_text("save-status", "已保存", Duration::from_secs(10))?;
        let saved = self.eval_string("localStorage.getItem('mox-hmi.project.v1')")?;
        ensure!(saved.contains(&node_id), "自动保存内容缺少新节点 {node_id}");
        let screen_tab = self.eval_string(
            "document.querySelector('[data-testid^=\"screen-tab-\"][aria-current=\"page\"]')?.dataset.testid ?? ''",
        )?;
        ensure!(!screen_tab.is_empty(), "刷新前没有活动画面标签");

        self.reload()?;
        self.wait_ready()?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;
        // 应用只持久化工程，刷新后总是打开 startup_screen；
        // 需要切回编辑时的画面，才能在结构树里看到刷新前新增的节点行。
        self.click(&screen_tab)?;
        self.wait_until(
            &format!("{screen_tab} 重新成为活动画面"),
            Duration::from_secs(5),
            || Ok(self.attr(&screen_tab, "aria-current")? == "page"),
        )?;
        self.wait_visible(&row_testid, Duration::from_secs(5))?;
        let persisted = self.eval_string("localStorage.getItem('mox-hmi.project.v1')")?;
        ensure!(
            persisted.contains(&node_id),
            "刷新后持久化项目缺少 {node_id}"
        );
        Ok(())
    }

    pub(super) fn flow_select_3d(&self) -> Result<(), String> {
        self.click("screen-tab-screen-bas-3d")?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        thread::sleep(Duration::from_millis(1_500));
        let rect = self.canvas_rect()?;
        self.click_at(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)?;
        self.wait_text("selection-id", "node.3d.ahu", Duration::from_secs(5))?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        self.wait_visible("axis-gizmo", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_keyboard_move_3d(&self) -> Result<(), String> {
        self.focus_selector("#bevy-canvas")?;
        self.press("ArrowRight")?;
        self.wait_value("node-position-x", "0.1", Duration::from_secs(5))?;
        self.click("undo-button")?;
        self.wait_value("node-position-x", "0", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_gamepad_3d(&self) -> Result<(), String> {
        self.wait_text("selection-id", "node.3d.ahu", Duration::from_secs(5))?;
        thread::sleep(Duration::from_millis(250));
        self.set_gamepad_axis(0, 0.6)?;
        thread::sleep(Duration::from_millis(900));
        self.set_gamepad_axis(0, 0.0)?;
        self.wait_until(
            "DualSense 左摇杆移动 3D 设备",
            Duration::from_secs(5),
            || {
                Ok(self
                    .input_value("node-position-x")?
                    .parse::<f64>()
                    .unwrap_or(0.0)
                    != 0.0)
            },
        )?;
        self.click("undo-button")?;
        self.wait_value("node-position-x", "0", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_tree_follows_selection(&self) -> Result<(), String> {
        self.click("screen-tab-screen-bas-3d")?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        self.wait_absent("screen-loading", Duration::from_secs(5))?;
        self.wait_text("selection-id", "未选择", Duration::from_secs(5))?;

        self.press_gamepad_button(4)?;
        self.wait_text(
            "selection-id",
            "node.3d.control_cabinet",
            Duration::from_secs(5),
        )?;

        let tree_state = || {
            self.eval(
                r#"(() => {
                    const list = document.querySelector('[data-testid="node-list"]');
                    const row = list?.querySelector('.node-row.is-active');
                    if (!list || !row) return { found: false };
                    const listRect = list.getBoundingClientRect();
                    const rowRect = row.getBoundingClientRect();
                    return {
                        found: true,
                        active: row.getAttribute('data-testid'),
                        scrollTop: list.scrollTop,
                        visible: rowRect.top >= listRect.top - 1
                            && rowRect.bottom <= listRect.bottom + 1,
                    };
                })()"#,
            )
        };
        self.wait_until(
            "左侧树滚动到选中节点",
            Duration::from_secs(5),
            || Ok(tree_state()?["visible"].as_bool().unwrap_or(false)),
        )?;
        let state = tree_state()?;
        ensure!(
            state["active"].as_str() == Some("node-row-node-3d-control-cabinet"),
            "左侧树未高亮当前选中节点: {state}"
        );
        ensure!(
            state["scrollTop"].as_f64().unwrap_or(0.0) > 0.0,
            "左侧树没有滚动到选中节点: {state}"
        );
        Ok(())
    }

    pub(super) fn flow_trackpad_move_3d(&self) -> Result<(), String> {
        self.wait_text("selection-id", "node.3d.ahu", Duration::from_secs(5))?;
        self.focus_selector("#bevy-canvas")?;
        let rect = self.canvas_rect()?;
        let start = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        self.drag(start, (start.0 + 96.0, start.1 + 24.0), 12, None)?;
        self.wait_until(
            "3D 设备拖拽移动选中对象",
            Duration::from_secs(5),
            || {
                Ok(self
                    .input_value("node-position-x")?
                    .parse::<f64>()
                    .unwrap_or(0.0)
                    != 0.0)
            },
        )?;
        self.click("undo-button")?;
        self.wait_value("node-position-x", "0", Duration::from_secs(5))?;

        self.click("node-row-node-3d-valve-chilled")?;
        self.wait_text(
            "selection-id",
            "node.3d.valve_chilled",
            Duration::from_secs(5),
        )?;
        let mut label = Value::Null;
        let mut probe = Value::Null;
        self.wait_until("冷冻水阀标签可见", Duration::from_secs(5), || {
            probe = self.eval(
                r#"(() => {
                    const info = (el) => {
                        if (!el) return null;
                        const rect = el.getBoundingClientRect();
                        const style = getComputedStyle(el);
                        const layer = el.closest('.device-label-layer')?.getBoundingClientRect();
                        const pointX = Number(el.dataset.pointX);
                        const pointY = Number(el.dataset.pointY);
                        return {
                            testid: el.getAttribute('data-testid'),
                            text: el.textContent,
                            classes: el.className,
                            x: rect.x,
                            y: rect.y,
                            width: rect.width,
                            height: rect.height,
                            clientRects: el.getClientRects().length,
                            display: style.display,
                            visibility: style.visibility,
                            opacity: style.opacity,
                            point: layer && Number.isFinite(pointX) && Number.isFinite(pointY)
                                ? {
                                    x: layer.x + pointX / 100 * layer.width,
                                    y: layer.y + pointY / 100 * layer.height,
                                }
                                : null,
                        };
                    };
                    const target = document.querySelector('[data-testid="device-label-node-3d-valve-chilled"]');
                    return {
                        target: info(target),
                        labels: [...document.querySelectorAll('.device-label')].map(info),
                    };
                })()"#,
            )?;
            label = probe["target"].clone();
            Ok(label["width"].as_f64().unwrap_or(0.0) > 0.0
                && label["height"].as_f64().unwrap_or(0.0) > 0.0
                && !label["classes"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("is-hidden")
                && !label["point"].is_null())
        })
        .map_err(|error| format!("{error}; DOM={probe}"))?;
        ensure!(!label.is_null(), "冷冻水阀标签没有布局区域");
        ensure!(!label["point"].is_null(), "冷冻水阀标签没有设备投影点");
        let x_before = self.input_value("node-position-x")?;
        let y_before = self.input_value("node-position-y")?;
        let valve_x = label["point"]["x"].as_f64().unwrap_or(0.0);
        let valve_y = label["point"]["y"].as_f64().unwrap_or(0.0);
        self.drag(
            (valve_x, valve_y),
            (valve_x + 64.0, valve_y + 12.0),
            12,
            None,
        )?;
        self.wait_text(
            "selection-id",
            "node.3d.valve_chilled",
            Duration::from_secs(5),
        )?;
        let x_after = self.input_value("node-position-x")?;
        let y_after = self.input_value("node-position-y")?;
        ensure!(
            (x_after.as_str(), y_after.as_str()) != (x_before.as_str(), y_before.as_str()),
            "从场景树选中的冷冻水阀没有移动"
        );
        self.click("undo-button")?;
        self.wait_value("node-position-x", "0", Duration::from_secs(5))?;
        self.wait_value("node-position-y", "1.9", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_tag_simulation(&self) -> Result<(), String> {
        self.click("run-button")?;
        self.wait_visible("run-shell", Duration::from_secs(5))?;
        let before = (
            self.text("runtime-tag-bas-ahu-supply-temp")?,
            self.text("runtime-tag-bas-supply-fan-freq")?,
        );
        self.wait_until(
            "模拟 Tag 数值发生变化",
            Duration::from_secs(6),
            || {
                let after = (
                    self.text("runtime-tag-bas-ahu-supply-temp")?,
                    self.text("runtime-tag-bas-supply-fan-freq")?,
                );
                Ok(before.0 != after.0 || before.1 != after.1)
            },
        )?;
        self.click("run-exit")?;
        self.wait_visible("inspector", Duration::from_secs(5))?;
        Ok(())
    }

    pub(super) fn flow_runtime_write_isolation(&self) -> Result<(), String> {
        self.wait_text("save-status", "已保存", Duration::from_secs(10))?;
        let before = self.eval_string("localStorage.getItem('mox-hmi.project.v1')")?;
        ensure!(!before.is_empty(), "保存项目为空");
        self.click("screen-tab-screen-bas-2d")?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;
        self.click("run-button")?;
        self.wait_visible("run-shell", Duration::from_secs(5))?;
        self.wait_absent("inspector", Duration::from_secs(5))?;
        self.click("run-screen-2d")?;
        self.wait_visible("reset-view-button", Duration::from_secs(5))?;
        self.click("reset-view-button")?;
        let fan_before = self.text("supply-fan-state")?;
        // 顶栏没有镜像按钮了：直接点击画布上的「启动/停止送风机」节点，
        // 即设计坐标 (840,720,260,72) 的中心。
        let (fan_x, fan_y) = self.design_to_page(970.0, 756.0)?;
        self.click_at(fan_x, fan_y)?;
        self.wait_text_ne("supply-fan-state", &fan_before, Duration::from_secs(5))?;
        self.click("run-exit")?;
        self.wait_visible("inspector", Duration::from_secs(5))?;
        let after = self.eval_string("localStorage.getItem('mox-hmi.project.v1')")?;
        ensure!(after == before, "运行态交互修改了持久化项目");
        Ok(())
    }

    pub(super) fn flow_invalid_import(&self) -> Result<(), String> {
        let project_name = self.text("project-name")?;
        self.upload_invalid_import()?;
        self.wait_until("导入错误提示可见", Duration::from_secs(10), || {
            self.eval_bool(
                "!!document.querySelector('[data-testid=\"notice\"][data-level=\"error\"]')",
            )
        })?;
        ensure!(
            self.text("project-name")? == project_name,
            "非法导入改变了项目名称"
        );
        self.wait_text("webgpu-status", "WebGPU ready", Duration::from_secs(5))?;
        Ok(())
    }
}
