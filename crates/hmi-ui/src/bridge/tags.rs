use super::*;

use super::selection::set_selection_signals;

pub fn tick_tags(dt_ms: u64) {
    if remote_runner_active() {
        return;
    }
    let changed = with_session(|session| session.tick_tags(dt_ms)).unwrap_or(false);
    if changed {
        *TAG_REVISION.write() += 1;
    }
}

pub fn write_tag(tag_id: &str, value: TagValue) -> Result<(), HmiError> {
    if remote_runner_active() {
        let writer = REMOTE_TAG_WRITER
            .get()
            .copied()
            .ok_or_else(|| HmiError::InvalidCommand("运行器实时连接尚未初始化".to_string()))?;
        writer(tag_id.to_string(), value);
        return Ok(());
    }
    let result = with_session(|session| session.write_tag(tag_id, value))
        .map_err(HmiError::InvalidCommand)?;
    if result.is_ok() {
        *TAG_REVISION.write() += 1;
    }
    result
}

pub fn resume_tag(tag_id: &str) -> Result<(), HmiError> {
    if remote_runner_active() {
        return Err(HmiError::InvalidCommand(
            "运行器实时连接不支持恢复 Tag 仿真".to_string(),
        ));
    }
    with_session(|session| session.resume_tag_simulation(tag_id))
        .map_err(HmiError::InvalidCommand)?
}

pub fn invoke_button_action(action: &ButtonAction) -> Result<(), HmiError> {
    match action {
        ButtonAction::ToggleTag { tag_id } => {
            let value = tag_snapshot()
                .get(tag_id)
                .cloned()
                .ok_or_else(|| HmiError::UnknownTag(tag_id.clone()))?;
            let next = match value {
                TagValue::Bool(value) => TagValue::Bool(!value),
                _ => {
                    return Err(HmiError::InvalidCommand(
                        "ToggleTag 只支持 Bool Tag".to_string(),
                    ));
                }
            };
            write_tag(tag_id, next)
        }
        ButtonAction::SetTag { tag_id, value } => write_tag(tag_id, value.clone()),
        ButtonAction::Navigate { screen_id } => {
            if project().screen(screen_id).is_none() {
                return Err(HmiError::InvalidCommand(format!(
                    "跳转目标画面 `{screen_id}` 不存在"
                )));
            }
            select_screen(screen_id);
            set_selection_signals(Vec::new());
            Ok(())
        }
    }
}
