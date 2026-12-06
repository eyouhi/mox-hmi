use super::*;

impl Harness {
    pub(super) fn selection_count(&self) -> Result<usize, String> {
        let text = self.text("selection-id")?;
        if text == "未选择" {
            return Ok(0);
        }
        if let Some(number) = text.strip_suffix("个节点") {
            return Ok(number.trim().parse().unwrap_or(0));
        }
        Ok(1)
    }

    pub(super) fn set_gamepad_axis(&self, index: usize, value: f64) -> Result<(), String> {
        self.eval(&format!(
            "(() => {{ window.__moxPadMock.axes[{index}] = {value}; return true; }})()"
        ))?;
        self.flush_frames(3)?;
        Ok(())
    }

    pub(super) fn set_gamepad_button(&self, index: usize, pressed: bool) -> Result<(), String> {
        self.eval(&format!(
            "(() => {{ window.__moxPadMock.buttons[{index}].pressed = {pressed}; return true; }})()"
        ))?;
        thread::sleep(Duration::from_millis(180));
        self.flush_frame()
    }

    pub(super) fn press_gamepad_button(&self, index: usize) -> Result<(), String> {
        self.set_gamepad_button(index, true)?;
        thread::sleep(Duration::from_millis(160));
        self.set_gamepad_button(index, false)?;
        thread::sleep(Duration::from_millis(160));
        Ok(())
    }

    pub(super) fn open_gamepad_menu(&self) -> Result<(), String> {
        self.press_gamepad_button(9)?;
        self.wait_visible("gamepad-menu", Duration::from_secs(5))
    }

    pub(super) fn gamepad_menu_down(&self, count: usize) -> Result<(), String> {
        for _ in 0..count {
            self.press_gamepad_button(13)?;
        }
        Ok(())
    }

    pub(super) fn gamepad_menu_confirm(&self) -> Result<(), String> {
        self.press_gamepad_button(0)
    }

    pub(super) fn dispatch_wheel(&self, delta_y: f64, times: usize) -> Result<(), String> {
        let rect = self.canvas_rect()?;
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MouseMoved,
            rect.x + rect.width / 2.0,
            rect.y + rect.height / 2.0,
            None,
            None,
            None,
        )?;
        self.flush_frame()?;
        let prevented = self.eval_bool(&format!(
            "(() => {{ const canvas = document.querySelector('#bevy-canvas'); let prevented = true; for (let i = 0; i < {times}; i += 1) {{ const event = new WheelEvent('wheel', {{ deltaY: {delta_y}, deltaMode: WheelEvent.DOM_DELTA_PIXEL, ctrlKey: true, bubbles: true, cancelable: true }}); canvas.dispatchEvent(event); prevented = prevented && event.defaultPrevented; }} return prevented; }})()"
        ))?;
        ensure!(prevented, "画布滚轮事件未阻止浏览器默认缩放/滚动");
        self.flush_frame()
    }

    pub(super) fn dispatch_safari_pinch(&self, scale: f64, times: usize) -> Result<(), String> {
        let rect = self.canvas_rect()?;
        self.mouse_event(
            Input::DispatchMouseEventTypeOption::MouseMoved,
            rect.x + rect.width / 2.0,
            rect.y + rect.height / 2.0,
            None,
            None,
            None,
        )?;
        let prevented = self.eval_bool(&format!(
            "(() => {{ const canvas = document.querySelector('#bevy-canvas'); const start = new Event('gesturestart', {{ bubbles: true, cancelable: true }}); Object.defineProperty(start, 'scale', {{ value: 1 }}); canvas.dispatchEvent(start); let prevented = start.defaultPrevented; for (let i = 1; i <= {times}; i += 1) {{ const event = new Event('gesturechange', {{ bubbles: true, cancelable: true }}); Object.defineProperty(event, 'scale', {{ value: Math.pow({scale}, i) }}); canvas.dispatchEvent(event); prevented = prevented && event.defaultPrevented; }} const end = new Event('gestureend', {{ bubbles: true, cancelable: true }}); canvas.dispatchEvent(end); prevented = prevented && end.defaultPrevented; return prevented; }})()"
        ))?;
        ensure!(prevented, "Safari 捏合手势未阻止浏览器默认页面缩放");
        Ok(())
    }
}
