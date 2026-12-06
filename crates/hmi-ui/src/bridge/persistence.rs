use super::*;

use super::selection::set_selection_signals;

pub fn persist_now() -> Result<(), String> {
    if remote_runner_active() {
        *SAVE_STATUS.write() = SaveStatus::Saved;
        return Ok(());
    }
    // 借用工程并使用紧凑 JSON：既省掉一次整份深拷贝，也把落盘体积与耗时减半。
    let json = with_project(to_storage_json)
        .ok_or_else(|| "EditorSession 未初始化".to_string())?
        .map_err(|error| error.to_string())?;
    match storage::save_raw(&json) {
        Ok(()) => {
            *SAVE_STATUS.write() = SaveStatus::Saved;
            Ok(())
        }
        Err(error) => {
            *SAVE_STATUS.write() = SaveStatus::Failed;
            set_notice(NoticeLevel::Error, error.clone());
            Err(error)
        }
    }
}

/// 页面隐藏或关闭前调用：只有在存在未落盘修改时才写入，避免无谓的序列化。
pub fn flush_pending_save() {
    if *SAVE_STATUS.read() == SaveStatus::Pending {
        let _ = persist_now();
    }
}

pub fn export_json() -> Result<String, String> {
    to_json(&project()).map_err(|error| error.to_string())
}

pub fn export_download_name() -> String {
    export_filename(&project())
}

pub fn import_json(raw: &str) -> Result<(), String> {
    let project = from_json(raw).map_err(|error| error.to_string())?;
    let startup = project.startup_screen.clone();
    let replacement = with_session(|session| session.replace_project(project))?;
    replacement.map_err(|errors| {
        errors
            .into_iter()
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    let revision = with_session(|session| session.document_revision()).unwrap_or(2);
    *DOCUMENT_REVISION.write() = revision;
    *TAG_REVISION.write() += 1;
    *ACTIVE_SCREEN.write() = Some(startup);
    set_selection_signals(Vec::new());
    *SAVE_STATUS.write() = SaveStatus::Pending;
    set_notice(NoticeLevel::Info, "工程导入成功");
    Ok(())
}
