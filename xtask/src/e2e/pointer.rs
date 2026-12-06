use super::*;

impl Harness {
    pub(super) fn canvas_rect(&self) -> Result<Rect, String> {
        let value = self.eval(
            "(() => { const el = document.querySelector('#bevy-canvas'); if (!el) return null; const r = el.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; })()",
        )?;
        ensure!(!value.is_null(), "Bevy 画布不存在");
        Ok(Rect {
            x: value["x"].as_f64().unwrap_or(0.0),
            y: value["y"].as_f64().unwrap_or(0.0),
            width: value["width"].as_f64().unwrap_or(0.0),
            height: value["height"].as_f64().unwrap_or(0.0),
        })
    }

    pub(super) fn design_to_page(&self, x: f64, y: f64) -> Result<(f64, f64), String> {
        let rect = self.canvas_rect()?;
        Ok(self.design_to_page_with(rect, x, y))
    }

    pub(super) fn design_to_page_with(&self, rect: Rect, x: f64, y: f64) -> (f64, f64) {
        let scale = (rect.width / 1600.0).min(rect.height / 900.0);
        let draw_width = 1600.0 * scale;
        let draw_height = 900.0 * scale;
        let offset_x = rect.x + (rect.width - draw_width) / 2.0;
        let offset_y = rect.y + (rect.height - draw_height) / 2.0;
        (offset_x + x * scale, offset_y + y * scale)
    }

    pub(super) fn mouse_event(
        &self,
        event_type: Input::DispatchMouseEventTypeOption,
        x: f64,
        y: f64,
        modifiers: Option<u32>,
        button: Option<Input::MouseButton>,
        buttons: Option<u32>,
    ) -> Result<(), String> {
        if std::env::var_os("MOX_E2E_DEBUG").is_some() {
            eprintln!(
                "mouse {event_type:?} x={x:.1} y={y:.1} modifiers={modifiers:?} button={button:?} buttons={buttons:?}"
            );
        }
        self.tab()?
            .call_method(Input::DispatchMouseEvent {
                Type: event_type.clone(),
                x,
                y,
                modifiers,
                timestamp: None,
                button,
                buttons,
                click_count: Some(1),
                force: None,
                tangential_pressure: None,
                tilt_x: None,
                tilt_y: None,
                twist: None,
                delta_x: None,
                delta_y: None,
                pointer_Type: None,
            })
            .map_err(|error| format!("鼠标事件失败: {error}"))?;
        if std::env::var_os("MOX_E2E_DEBUG").is_some() {
            eprintln!("mouse {event_type:?} ack");
        }
        Ok(())
    }

    pub(super) fn click_at(&self, x: f64, y: f64) -> Result<(), String> {
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MouseMoved,
            x,
            y,
            None,
            None,
            None,
        )?;
        self.flush_frame()?;
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MousePressed,
            x,
            y,
            None,
            Some(Input::MouseButton::Left),
            Some(1),
        )?;
        self.flush_frame()?;
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MouseReleased,
            x,
            y,
            None,
            Some(Input::MouseButton::Left),
            Some(0),
        )?;
        self.flush_frame()
    }

    pub(super) fn flush_frame(&self) -> Result<(), String> {
        if std::env::var_os("MOX_E2E_DEBUG").is_some() {
            eprintln!("flush frame start");
        }
        self.tab()?
            .evaluate(
                "new Promise((resolve) => { let done = false; const finish = () => { if (!done) { done = true; resolve(true); } }; requestAnimationFrame(() => requestAnimationFrame(finish)); setTimeout(finish, 100); })",
                true,
            )
            .map_err(|error| format!("等待浏览器动画帧失败: {error}"))?;
        if std::env::var_os("MOX_E2E_DEBUG").is_some() {
            eprintln!("flush frame done");
        }
        thread::sleep(Duration::from_millis(4));
        Ok(())
    }

    pub(super) fn flush_frames(&self, count: usize) -> Result<(), String> {
        for _ in 0..count {
            self.flush_frame()?;
            thread::sleep(Duration::from_millis(24));
        }
        Ok(())
    }

    pub(super) fn drag(
        &self,
        start: (f64, f64),
        end: (f64, f64),
        steps: usize,
        modifiers: Option<u32>,
    ) -> Result<(), String> {
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MouseMoved,
            start.0,
            start.1,
            modifiers,
            None,
            None,
        )?;
        self.flush_frame()?;
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MousePressed,
            start.0,
            start.1,
            modifiers,
            Some(Input::MouseButton::Left),
            Some(1),
        )?;
        self.flush_frame()?;
        for step in 1..=steps {
            let ratio = step as f64 / steps as f64;
            self.mouse_event(
                Input::DispatchMouseEventTypeOption::MouseMoved,
                start.0 + (end.0 - start.0) * ratio,
                start.1 + (end.1 - start.1) * ratio,
                modifiers,
                None,
                Some(1),
            )?;
            thread::sleep(Duration::from_millis(20));
        }
        self.flush_frame()?;
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MouseReleased,
            end.0,
            end.1,
            modifiers,
            Some(Input::MouseButton::Left),
            Some(0),
        )?;
        self.flush_frame()
    }

    pub(super) fn set_shift_held(&self, held: bool, alt_held: bool) -> Result<(), String> {
        let modifiers = 8 | if alt_held { 1 } else { 0 };
        self.press_modifier("Shift", "ShiftLeft", 16, modifiers, held)
    }

    pub(super) fn set_alt_held(&self, held: bool) -> Result<(), String> {
        self.press_modifier("Alt", "AltLeft", 18, 1, held)
    }

    pub(super) fn axis_gizmo_x_position(&self) -> Result<(f64, f64), String> {
        let value = self.eval(
            "(() => { const el = document.querySelector('.axis-gizmo-label.is-x'); if (!el) return null; const r = el.getBoundingClientRect(); return { x: r.x, y: r.y }; })()",
        )?;
        ensure!(!value.is_null(), "3D 坐标方位标识没有布局区域");
        Ok((
            value["x"].as_f64().unwrap_or(0.0),
            value["y"].as_f64().unwrap_or(0.0),
        ))
    }

    pub(super) fn press_modifier(
        &self,
        key: &str,
        code: &str,
        virtual_key: u32,
        modifiers: u32,
        down: bool,
    ) -> Result<(), String> {
        self.tab()?
            .call_method(Input::DispatchKeyEvent {
                Type: if down {
                    Input::DispatchKeyEventTypeOption::RawKeyDown
                } else {
                    Input::DispatchKeyEventTypeOption::KeyUp
                },
                modifiers: down.then_some(modifiers),
                timestamp: None,
                text: None,
                unmodified_text: None,
                key_identifier: None,
                code: Some(code.to_string()),
                key: Some(key.to_string()),
                windows_virtual_key_code: Some(virtual_key),
                native_virtual_key_code: Some(virtual_key),
                auto_repeat: None,
                is_keypad: None,
                is_system_key: None,
                location: None,
                commands: None,
            })
            .map_err(|error| format!("修饰键事件失败: {error}"))?;
        self.flush_frame()
    }
}
