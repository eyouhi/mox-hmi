use super::*;

impl Harness {
    pub(super) fn flow_panel_layout_and_overlays(&self) -> Result<(), String> {
        self.click("screen-tab-screen-bas-2d")?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;

        // 组态笔收进顶栏下方的工具条，不再盖住画布。
        ensure!(
            self.eval_bool(
                "(() => { const strip = document.querySelector('.tools-slot'); const composer = document.querySelector('[data-testid=\"station-composer\"]'); const canvas = document.querySelector('#bevy-canvas'); if (!strip || !composer || !canvas) return false; const c = composer.getBoundingClientRect(); const k = canvas.getBoundingClientRect(); return strip.contains(composer) && c.bottom <= k.top + 0.5; })()"
            )?,
            "组态笔工具条没有收进顶栏下方的工具条"
        );

        // 操作提示默认收起，悬停问号按钮才浮出。
        ensure!(
            !self.visible_testid("canvas-hint-copy")?,
            "操作提示默认应收起"
        );
        let (help_x, help_y) = self.center_of("canvas-guide-button")?;
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MouseMoved,
            help_x,
            help_y,
            None,
            None,
            None,
        )?;
        self.wait_visible("canvas-hint-copy", Duration::from_secs(5))?;
        ensure!(
            self.eval_bool(
                "(() => { const hint = document.querySelector('[data-testid=\"canvas-hint-copy\"]'); if (!hint) return false; const r = hint.getBoundingClientRect(); return r.width >= 240 && r.height <= 96 && r.left >= 0 && r.right <= window.innerWidth; })()"
            )?,
            "操作提示气泡应横向展开并留在视口内"
        );
        self.screenshot("/tmp/mox-hmi-layout.png")?;
        let canvas = self.canvas_rect()?;
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MouseMoved,
            canvas.x + 2.0,
            canvas.y + 2.0,
            None,
            None,
            None,
        )?;
        self.wait_absent("canvas-hint-copy", Duration::from_secs(5))?;

        // 左栏收起后画布变宽，边缘留下导轨。
        let before = self.canvas_rect()?.width;
        self.click("left-panel-collapse")?;
        self.wait_absent("left-panel", Duration::from_secs(5))?;
        self.wait_visible("left-panel-expand", Duration::from_secs(5))?;
        self.wait_until(
            "左栏收起后画布变宽",
            Duration::from_secs(5),
            || Ok(self.canvas_rect()?.width > before + 100.0),
        )?;

        // 快捷键收起右栏，两侧都收起即进入专注模式。
        self.focus_selector("#bevy-canvas")?;
        self.press_meta("i")?;
        self.wait_absent("inspector", Duration::from_secs(5))?;
        self.wait_visible("right-panel-expand", Duration::from_secs(5))?;
        ensure!(
            self.attr("focus-mode-button", "aria-pressed")? == "true",
            "两侧收起后专注模式按钮未激活"
        );
        let _ = self.stable_canvas_rect()?;
        self.screenshot("/tmp/mox-hmi-focus.png")?;
        self.click("focus-mode-button")?;
        self.wait_visible("left-panel", Duration::from_secs(5))?;
        self.wait_visible("inspector", Duration::from_secs(5))?;
        ensure!(
            self.attr("focus-mode-button", "aria-pressed")? == "false",
            "恢复两侧后专注模式按钮仍为激活态"
        );

        // 折叠状态跨刷新保留。
        self.click("left-panel-collapse")?;
        self.wait_visible("left-panel-expand", Duration::from_secs(5))?;
        self.reload()?;
        self.wait_ready()?;
        self.wait_visible("left-panel-expand", Duration::from_secs(5))?;
        ensure!(
            !self.visible_testid("left-panel")?,
            "刷新后左栏没有保持收起"
        );

        // 快捷键：⌘B 展开左栏，⌘\ 收起两侧，再按一次恢复。
        self.focus_selector("#bevy-canvas")?;
        self.press_meta("b")?;
        self.wait_visible("left-panel", Duration::from_secs(5))?;
        self.press_meta("\\")?;
        self.wait_absent("left-panel", Duration::from_secs(5))?;
        self.wait_absent("inspector", Duration::from_secs(5))?;
        self.press_meta("\\")?;
        self.wait_visible("left-panel", Duration::from_secs(5))?;
        self.wait_visible("inspector", Duration::from_secs(5))?;

        // 通知条落在画布顶部，不压住右下角按钮。
        self.click_by_label("怎么绑点？")?;
        self.wait_visible("notice", Duration::from_secs(5))?;
        ensure!(
            self.eval_bool(
                "(() => { const n = document.querySelector('[data-testid=\"notice\"]'); const c = document.querySelector('#bevy-canvas'); const b = document.querySelector('[data-testid=\"canvas-hints\"]'); if (!n || !c || !b) return false; const nr = n.getBoundingClientRect(); const cr = c.getBoundingClientRect(); const br = b.getBoundingClientRect(); const overlaps = !(nr.right <= br.left || nr.left >= br.right || nr.bottom <= br.top || nr.top >= br.bottom); return nr.top >= cr.top - 0.5 && nr.bottom <= cr.bottom && !overlaps; })()"
            )?,
            "通知条没有落在画布内，或仍压住右下角按钮"
        );
        self.click_selector("[data-testid=\"notice\"] .notice-close")?;
        self.wait_absent("notice", Duration::from_secs(5))?;

        // 3D 画面不显示 2D 组态笔工具条。
        self.click("screen-tab-screen-bas-3d")?;
        self.wait_text("scene-mode", "3D", Duration::from_secs(5))?;
        ensure!(
            self.count("station-composer")? == 0,
            "3D 画面不应显示组态笔工具条"
        );
        self.click("screen-tab-screen-bas-2d")?;
        self.wait_text("scene-mode", "2D", Duration::from_secs(5))?;

        // 窄窗下导轨变成横向按钮，不产生横向溢出。
        self.set_viewport(720, 900)?;
        self.wait_until("切换到 720x900 视口", Duration::from_secs(5), || {
            self.eval_bool("window.innerWidth === 720 && window.innerHeight === 900")
        })?;
        self.click("left-panel-collapse")?;
        self.wait_visible("left-panel-expand", Duration::from_secs(5))?;
        ensure!(self.no_overflow()?, "720px 视口下折叠导轨出现横向溢出");
        self.click("left-panel-expand")?;
        self.wait_visible("left-panel", Duration::from_secs(5))?;
        self.set_viewport(1440, 900)?;
        self.wait_until("恢复到 1440x900 视口", Duration::from_secs(5), || {
            self.eval_bool("window.innerWidth === 1440 && window.innerHeight === 900")
        })?;
        let _ = self.stable_canvas_rect()?;
        Ok(())
    }
}
