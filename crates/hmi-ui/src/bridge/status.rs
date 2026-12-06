use super::*;

pub fn mark_engine_ready() {
    *ENGINE_STATUS.write() = EngineStatus::Ready;
    #[cfg(target_arch = "wasm32")]
    web_sys::console::log_1(&wasm_bindgen::JsValue::from_str("MOX HMI runtime ready"));
}

pub fn mark_engine_failed(message: impl Into<String>) {
    *ENGINE_STATUS.write() = EngineStatus::Failed(message.into());
}

pub fn set_notice(level: NoticeLevel, message: impl Into<String>) {
    NOTICE.with(|slot| {
        *slot.borrow_mut() = Some(Notice {
            level,
            message: message.into(),
        });
    });
    *NOTICE_REVISION.write() += 1;
}

pub fn notice() -> Option<Notice> {
    let _ = NOTICE_REVISION();
    NOTICE.with(|slot| slot.borrow().clone())
}

pub fn clear_notice() {
    NOTICE.with(|slot| {
        *slot.borrow_mut() = None;
    });
    *NOTICE_REVISION.write() += 1;
}

pub fn announce_field_error() {
    *FIELD_ERROR_ANNOUNCEMENT.write() = Some("请输入有效数值".to_string());
}

pub fn clear_field_error_announcement() {
    *FIELD_ERROR_ANNOUNCEMENT.write() = None;
}
