use super::*;

pub fn text_entry_focused() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        NATIVE_TEXT_ENTRY_FOCUSED.load(Ordering::Relaxed)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let Some(active) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.active_element())
        else {
            return false;
        };
        let tag = active.tag_name().to_ascii_uppercase();
        if matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
            return true;
        }
        js_sys::Reflect::get(
            active.as_ref(),
            &wasm_bindgen::JsValue::from_str("isContentEditable"),
        )
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
    }
}

pub fn set_text_entry_focused(focused: bool) {
    #[cfg(not(target_arch = "wasm32"))]
    NATIVE_TEXT_ENTRY_FOCUSED.store(focused, Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    let _ = focused;
}

pub fn ui_captures_pointer() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        NATIVE_UI_CAPTURES_POINTER.load(Ordering::Relaxed)
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
}

pub fn set_ui_captures_pointer(captured: bool) {
    #[cfg(not(target_arch = "wasm32"))]
    NATIVE_UI_CAPTURES_POINTER.store(captured, Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    let _ = captured;
}

pub fn pointer_on_native_canvas() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        NATIVE_POINTER_ON_CANVAS.load(Ordering::Relaxed)
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
}

pub fn set_pointer_on_native_canvas(inside: bool) {
    #[cfg(not(target_arch = "wasm32"))]
    NATIVE_POINTER_ON_CANVAS.store(inside, Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    let _ = inside;
}

pub fn install_native_haptic(handler: fn()) {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = NATIVE_HAPTIC_HANDLER.set(handler);
    #[cfg(target_arch = "wasm32")]
    let _ = handler;
}

pub fn native_haptic() {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(handler) = NATIVE_HAPTIC_HANDLER.get() {
        handler();
    }
}

pub fn gamepad_status() -> GamepadStatus {
    GAMEPAD_STATUS()
}

pub fn set_gamepad_status(connected: bool, id: impl Into<String>) {
    let next = GamepadStatus {
        connected,
        id: id.into(),
    };
    if *GAMEPAD_STATUS.read() != next {
        *GAMEPAD_STATUS.write() = next;
    }
}

pub fn controller_tuning_hud() -> Option<ControllerTuningHud> {
    CONTROLLER_TUNING_HUD()
}

pub fn set_controller_tuning_hud(hud: Option<ControllerTuningHud>) {
    if *CONTROLLER_TUNING_HUD.read() != hud {
        *CONTROLLER_TUNING_HUD.write() = hud;
    }
}

pub fn controller_tuning_active() -> bool {
    controller_tuning_hud().is_some()
}

pub fn gamepad_menu_hud() -> Option<GamepadMenuHud> {
    GAMEPAD_MENU_HUD()
}

pub fn set_gamepad_menu_hud(hud: Option<GamepadMenuHud>) {
    if *GAMEPAD_MENU_HUD.read() != hud {
        *GAMEPAD_MENU_HUD.write() = hud;
    }
}

pub fn gamepad_menu_open() -> bool {
    gamepad_menu_hud().is_some()
}
