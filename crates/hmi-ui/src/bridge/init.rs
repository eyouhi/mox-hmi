use super::*;

use super::selection::set_selection_signals;

pub fn initialize() -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    ensure_native_runtime();
    #[cfg(target_arch = "wasm32")]
    ensure_web_runtime();
    restore_panel_layout();
    if SESSION.with(|slot| slot.borrow().is_some()) {
        publish_session_state();
        return Ok(());
    }
    SESSION.with(|slot| {
        let (project, warning, needs_save) = match storage::load_raw() {
            Ok(Some(raw)) => match from_json(&raw) {
                Ok(project) => {
                    let (project, upgraded) = upgrade_legacy_station_project(project);
                    (project, None, upgraded)
                }
                Err(error) => (
                    station_demo(),
                    Some(format!("自动保存工程无效，已加载内置专业画面集：{error}")),
                    true,
                ),
            },
            Ok(None) => (station_demo(), None, true),
            Err(error) => (
                station_demo(),
                Some(format!("localStorage 不可用，工程只保存在内存中：{error}")),
                true,
            ),
        };
        SESSION_NEEDS_SAVE.with(|flag| flag.set(needs_save));
        let session = EditorSession::new(project).map_err(|errors| {
            errors
                .into_iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
                .join("; ")
        })?;
        let startup = session.project().startup_screen.clone();
        *slot.borrow_mut() = Some(Rc::new(RefCell::new(session)));
        *DOCUMENT_REVISION.write() = 1;
        *TAG_REVISION.write() = 1;
        *ACTIVE_SCREEN.write() = Some(startup);
        let runtime_only = runtime_mode_requested();
        *RUNTIME_ONLY.write() = runtime_only;
        if runtime_only {
            *WORKSPACE_MODE.write() = WorkspaceMode::Run;
        }
        *SAVE_STATUS.write() = if needs_save {
            SaveStatus::Pending
        } else {
            SaveStatus::Saved
        };
        if let Some(message) = warning {
            set_notice(NoticeLevel::Warning, message);
        }
        Ok(())
    })
}

pub(super) fn upgrade_legacy_station_project(
    mut project: ProjectDocument,
) -> (ProjectDocument, bool) {
    if !matches!(
        project.id.as_str(),
        "project.bas_demo" | "project.station_demo"
    ) {
        return (project, false);
    }
    let has_station_pages = project
        .screens
        .iter()
        .any(|screen| STATION_PAGE_IDS.contains(&screen.id()));
    let has_legacy_demo_screens =
        project.screen("screen.bas_2d").is_some() && project.screen("screen.bas_3d").is_some();
    if !has_station_pages && !has_legacy_demo_screens {
        return (project, false);
    }

    let mut changed = false;
    for tag in station_tags() {
        if project.tags.len() >= MAX_TAGS {
            break;
        }
        if project.tag(&tag.id).is_none() {
            project.tags.push(tag);
            changed = true;
        }
    }
    for screen in station_screen_pairs(&project) {
        if project.screen(screen.id()).is_none() {
            project.screens.push(screen);
            changed = true;
        }
    }
    if project.startup_screen == "screen.bas_2d" || project.startup_screen.is_empty() {
        project.startup_screen = FIRST_STATION_PAGE_ID.into();
        changed = true;
    }
    (project, changed)
}

pub fn initialize_remote(
    project: ProjectDocument,
    initial_values: BTreeMap<String, TagValue>,
    initial_revision: u64,
) -> Result<(), String> {
    SESSION.with(|slot| {
        if slot.borrow().is_some() {
            publish_session_state();
            return Ok(());
        }
        let session = EditorSession::new(project).map_err(|errors| {
            errors
                .into_iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
                .join("; ")
        })?;
        let startup = session.project().startup_screen.clone();
        *slot.borrow_mut() = Some(Rc::new(RefCell::new(session)));
        *DOCUMENT_REVISION.write() = 1;
        *TAG_REVISION.write() = 1;
        *ACTIVE_SCREEN.write() = Some(startup);
        *RUNTIME_ONLY.write() = true;
        *WORKSPACE_MODE.write() = WorkspaceMode::Run;
        *SAVE_STATUS.write() = SaveStatus::Saved;
        *REMOTE_RUNNER_ACTIVE.write() = true;
        *REMOTE_RUNNER_CONNECTED.write() = true;
        let _ =
            with_session(|session| session.replace_tag_snapshot(initial_values, initial_revision));
        set_selection_signals(Vec::new());
        Ok(())
    })
}

pub fn remote_runner_active() -> bool {
    REMOTE_RUNNER_ACTIVE()
}

pub fn remote_runner_connected() -> bool {
    REMOTE_RUNNER_CONNECTED()
}

pub fn set_remote_runner_connected(connected: bool) {
    if *REMOTE_RUNNER_CONNECTED.read() != connected {
        *REMOTE_RUNNER_CONNECTED.write() = connected;
    }
}

pub fn install_remote_tag_writer(writer: fn(String, TagValue)) {
    let _ = REMOTE_TAG_WRITER.set(writer);
}

pub fn apply_remote_tag_snapshot(
    values: BTreeMap<String, TagValue>,
    revision: u64,
) -> Result<(), String> {
    with_session(|session| session.replace_tag_snapshot(values, revision))?;
    *TAG_REVISION.write() += 1;
    set_remote_runner_connected(true);
    Ok(())
}

/// Pin the runtime of the live UI so Bevy callbacks resolve the same global
/// signals that the components read. Call this from the root component.
pub fn pin_ui_runtime() {
    UI_RUNTIME_PINNED.with(|pinned| {
        if pinned.get() {
            return;
        }
        pinned.set(true);
        let guard = dioxus::core::RuntimeGuard::new(dioxus::core::Runtime::current());
        std::mem::forget(guard);
    });
}

fn publish_session_state() {
    let Ok((revision, startup_screen)) = with_session(|session| {
        (
            session.document_revision(),
            session.project().startup_screen.clone(),
        )
    }) else {
        return;
    };
    *DOCUMENT_REVISION.write() = revision;
    *TAG_REVISION.write() = 1;
    *ACTIVE_SCREEN.write() = Some(startup_screen);
    set_selection_signals(Vec::new());
    *RUNTIME_ONLY.write() = runtime_mode_requested();
    *WORKSPACE_MODE.write() = if runtime_mode_requested() {
        WorkspaceMode::Run
    } else {
        WorkspaceMode::Edit
    };
    *SAVE_STATUS.write() = if SESSION_NEEDS_SAVE.with(Cell::get) {
        SaveStatus::Pending
    } else {
        SaveStatus::Saved
    };
}

#[cfg(not(target_arch = "wasm32"))]
fn ensure_native_runtime() {
    use std::sync::Once;

    static INIT: Once = Once::new();
    INIT.call_once(pin_runtime_on_current_thread);
}

/// 在当前线程固定一个 Dioxus 运行时，让全局信号可以在组件之外读写。
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn pin_runtime_on_current_thread() {
    fn root() -> Element {
        rsx! {}
    }

    let mut dom = dioxus::core::VirtualDom::new(root);
    dom.rebuild_in_place();
    let runtime = dom.runtime();
    let guard = dioxus::core::RuntimeGuard::new(runtime);
    std::mem::forget(dom);
    std::mem::forget(guard);
}

/// Keep the Web UI runtime on the thread stack for the Bevy render loop.
#[cfg(target_arch = "wasm32")]
fn ensure_web_runtime() {
    pin_ui_runtime();
}

fn runtime_mode_requested() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("MOX_HMI_RUNTIME_ONLY")
            .is_ok_and(|value| matches!(value.as_str(), "1" | "true" | "on" | "yes"))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let Some(window) = web_sys::window() else {
            return false;
        };
        let runtime_marker = js_sys::Reflect::get(
            window.as_ref(),
            &wasm_bindgen::JsValue::from_str("__MOX_HMI_RUNTIME_ONLY__"),
        )
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
        if runtime_marker {
            return true;
        }
        let search = window.location().search().unwrap_or_default();
        search
            .trim_start_matches('?')
            .split('&')
            .any(|part| matches!(part, "runtime=1" | "runtime=true" | "mode=run"))
    }
}
