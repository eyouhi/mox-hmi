use super::*;

impl Harness {
    pub(super) fn set_viewport(&self, width: u32, height: u32) -> Result<(), String> {
        self.tab()?
            .call_method(Emulation::SetDeviceMetricsOverride {
                width,
                height,
                device_scale_factor: 1.0,
                mobile: false,
                scale: None,
                screen_width: None,
                screen_height: None,
                position_x: None,
                position_y: None,
                dont_set_visible_size: None,
                screen_orientation: None,
                viewport: None,
                display_feature: None,
                device_posture: None,
            })
            .map_err(|error| format!("无法调整浏览器视口: {error}"))?;
        self.tab()?
            .activate()
            .map_err(|error| format!("无法聚焦浏览器标签页: {error}"))?;
        let _ = self.eval_bool(
            "(() => { window.focus(); return document.visibilityState === 'visible'; })()",
        )?;
        Ok(())
    }

    pub(super) fn upload_invalid_import(&self) -> Result<(), String> {
        let changed = self.eval_bool(&format!(
            "(() => {{ const input = {}; if (!input) return false; const transfer = new DataTransfer(); transfer.items.add(new File([{content}], 'invalid.moxhmi.json', {{ type: 'application/json' }})); input.files = transfer.files; input.dispatchEvent(new Event('change', {{ bubbles: true }})); return true; }})()",
            testid_expr("import-input"),
            content = json_string("{not json")
        ))?;
        ensure!(changed, "无法向导入控件写入文件");
        Ok(())
    }

    pub(super) fn no_overflow(&self) -> Result<bool, String> {
        self.eval_bool("document.documentElement.scrollWidth <= window.innerWidth")
    }

    pub(crate) fn screenshot(&self, path: impl AsRef<Path>) -> Result<(), String> {
        let path = path.as_ref();
        let bytes = self
            .tab()?
            .capture_screenshot(Page::CaptureScreenshotFormatOption::Png, None, None, true)
            .map_err(|error| format!("截图失败: {error}"))?;
        fs::write(path, bytes)
            .map_err(|error| format!("无法写入截图 {}: {error}", path.display()))?;
        println!("  screenshot: {}", path.display());
        Ok(())
    }

    pub(super) fn logs(&self) -> Result<Vec<String>, String> {
        let value = self.eval("(() => { try { return JSON.parse(sessionStorage.getItem('__moxE2eLogs') || '[]'); } catch (_) { return []; } })()")?;
        Ok(value
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default())
    }

    pub(crate) fn console_errors(&self) -> Result<Vec<String>, String> {
        Ok(self
            .logs()?
            .into_iter()
            .filter(|line| line.starts_with("[pageerror]") || line.starts_with("[error]"))
            .collect())
    }

    pub(super) fn flow(
        &mut self,
        number: usize,
        title: &str,
        action: fn(&Self) -> Result<(), String>,
    ) -> Result<(), String> {
        self.current_flow = number;
        if self.only_flow.is_some_and(|only| only != number)
            || self.from_flow.is_some_and(|from| number < from)
        {
            return Ok(());
        }
        println!("[{number}/{TOTAL_FLOWS}] {title}");
        action(self)
    }
}
