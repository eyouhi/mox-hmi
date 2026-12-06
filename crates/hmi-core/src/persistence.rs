use crate::{
    ProjectDocument, SCHEMA_VERSION,
    validation::{MAX_IMPORT_BYTES, ValidationIssue, validate_project},
};
use thiserror::Error;

pub const STORAGE_KEY: &str = "mox-hmi.project.v1";

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PersistenceError {
    #[error("工程文件超过 5 MB 限制")]
    TooLarge,
    #[error("JSON 解析失败：{0}")]
    Json(String),
    #[error("工程校验失败：{}", .0.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))]
    Validation(Vec<ValidationIssue>),
}

pub fn to_json(project: &ProjectDocument) -> Result<String, PersistenceError> {
    validate_project(project).map_err(PersistenceError::Validation)?;
    serde_json::to_string_pretty(project).map_err(|error| PersistenceError::Json(error.to_string()))
}

/// 自动保存与本地落盘使用的紧凑序列化。
///
/// 与 [`to_json`] 一样先做完整校验，只是不带缩进：默认工程的缩进 JSON 约 1 MB、
/// 序列化约 9 ms，紧凑格式约一半体积、三分之一耗时。导出给用户的文件仍然使用
/// [`to_json`]，便于人工比对。
pub fn to_storage_json(project: &ProjectDocument) -> Result<String, PersistenceError> {
    validate_project(project).map_err(PersistenceError::Validation)?;
    serde_json::to_string(project).map_err(|error| PersistenceError::Json(error.to_string()))
}

pub fn from_json(raw: &str) -> Result<ProjectDocument, PersistenceError> {
    if raw.len() > MAX_IMPORT_BYTES {
        return Err(PersistenceError::TooLarge);
    }
    let project: ProjectDocument =
        serde_json::from_str(raw).map_err(|error| PersistenceError::Json(error.to_string()))?;
    if project.schema_version != SCHEMA_VERSION {
        return Err(PersistenceError::Validation(vec![ValidationIssue {
            path: "schema_version".into(),
            message: format!("只支持 schema {SCHEMA_VERSION}"),
        }]));
    }
    validate_project(&project).map_err(PersistenceError::Validation)?;
    Ok(project)
}

pub fn export_filename(project: &ProjectDocument) -> String {
    let raw = project.id.strip_prefix("project.").unwrap_or(&project.id);
    let mut clean = String::new();
    let mut last_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            clean.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !clean.is_empty() {
            clean.push('-');
            last_dash = true;
        }
    }
    while clean.ends_with('-') {
        clean.pop();
    }
    if clean.is_empty() {
        clean.push_str("project");
    }
    format!("{clean}.moxhmi.json")
}
