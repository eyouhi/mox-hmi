use dioxus::prelude::*;
use hmi_core::{
    BackdropStyle, BarDirection, BatchCommandResult, ButtonAction, CommandResult, DeviceModel,
    DeviceNode, EditorCommand, EditorSession, EquipmentKind, FIRST_STATION_PAGE_ID, HexColor,
    HmiError, MAX_TAGS, ProjectDocument, Rect, STATION_PAGE_COUNT, STATION_PAGE_IDS, Screen,
    TagSnapshot, TagValue, TagValueType, TextAlign, UiNode, Widget2D, display_axis_to_scene,
    export_filename, from_json, station_demo, station_screen_pairs, station_tags, to_json,
    to_storage_json, unique_node_id,
};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicBool, Ordering};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashSet},
    rc::Rc,
    sync::OnceLock,
};

#[cfg(not(target_arch = "wasm32"))]
static NATIVE_TEXT_ENTRY_FOCUSED: AtomicBool = AtomicBool::new(false);
#[cfg(not(target_arch = "wasm32"))]
static NATIVE_UI_CAPTURES_POINTER: AtomicBool = AtomicBool::new(false);
#[cfg(not(target_arch = "wasm32"))]
static NATIVE_POINTER_ON_CANVAS: AtomicBool = AtomicBool::new(false);
#[cfg(not(target_arch = "wasm32"))]
static NATIVE_HAPTIC_HANDLER: OnceLock<fn()> = OnceLock::new();
static REMOTE_TAG_WRITER: OnceLock<fn(String, TagValue)> = OnceLock::new();

pub mod storage;

mod camera;
mod drawing;
mod init;
mod input;
mod palette;
mod persistence;
mod screens;
mod selection;
mod signals;
mod status;
mod tags;
mod types;
mod ui_state;

pub use camera::{
    align_selected_3d, axis_gizmo_3d, camera_command, camera_command_revision,
    camera_reset_revision, clear_scene_labels_3d, request_camera_focus_2d, request_camera_focus_3d,
    request_camera_orbit_3d, request_camera_pan_3d, request_camera_preset_3d,
    request_camera_view_2d, request_camera_view_3d, request_camera_zoom_3d, reset_camera_3d,
    reset_camera_view, set_axis_gizmo_3d, set_scene_labels_3d, set_view_center_2d,
    set_view_focus_3d, set_zoom_2d, view_center_2d, view_focus_3d, zoom_2d,
};
pub use drawing::{apply_backdrop_style, draw_freehand_stroke, draw_panel_rect, draw_text_at};
pub use init::{
    apply_remote_tag_snapshot, initialize, initialize_remote, install_remote_tag_writer,
    pin_ui_runtime, remote_runner_active, remote_runner_connected, set_remote_runner_connected,
};
pub use input::{
    controller_tuning_active, controller_tuning_hud, gamepad_menu_hud, gamepad_menu_open,
    gamepad_status, install_native_haptic, native_haptic, pointer_on_native_canvas,
    set_controller_tuning_hud, set_gamepad_menu_hud, set_gamepad_status,
    set_pointer_on_native_canvas, set_text_entry_focused, set_ui_captures_pointer,
    text_entry_focused, ui_captures_pointer,
};
pub use palette::add_palette_node;
pub use persistence::{
    export_download_name, export_json, flush_pending_save, import_json, persist_now,
};
pub use screens::{create_screen, ensure_station_pages, open_station_pages};
pub use selection::{
    add_nodes_to_selection, copy_selection, cut_selection, delete_selection, duplicate_selection,
    is_node_selected, paste_clipboard, select_all_nodes, select_node, selected_node,
    selected_nodes, set_selected_nodes, toggle_node_selection,
};
pub use signals::{
    ACTIVE_SCREEN, AXIS_GIZMO_3D, CAMERA_COMMAND, CAMERA_COMMAND_REVISION, CAMERA_RESET_REVISION,
    CANVAS_TOOL, CONTROLLER_TUNING_HUD, DELETE_FX, DELETE_FX_REVISION, DOCUMENT_REVISION,
    ENGINE_STATUS, FIELD_ERROR_ANNOUNCEMENT, GAMEPAD_MENU_HUD, GAMEPAD_STATUS, GUIDE_OPEN,
    GUIDE_SCROLL_REQUEST, GUIDE_SECTION, LEFT_PANEL_COLLAPSED, NOTICE_REVISION,
    REMOTE_RUNNER_ACTIVE, REMOTE_RUNNER_CONNECTED, RIGHT_PANEL_COLLAPSED, RUNTIME_ONLY,
    SAVE_STATUS, SELECTED_NODE, SELECTED_NODES, SELECTED_TAG, SELECTION_REVISION, TAG_REVISION,
    VIEW_LABELS_3D, WEBGPU_READY, WORKSPACE_MODE, ZOOM_2D_REVISION,
};
pub use status::{
    announce_field_error, clear_field_error_announcement, clear_notice, mark_engine_failed,
    mark_engine_ready, notice, set_notice,
};
pub use tags::{invoke_button_action, resume_tag, tick_tags, write_tag};
pub use types::{
    AxisGizmo3D, CameraCommand, CameraPreset3D, CanvasTool, ControllerTuningHud, DeleteFxEffect,
    DeleteFxTarget, EngineStatus, GamepadMenuHud, GamepadMenuItemHud, GamepadStatus,
    GuideScrollRequest, GuideSection, Notice, NoticeLevel, PALETTE_2D, PALETTE_3D, PaletteEntry,
    SaveStatus, SceneLabel3D, WorkspaceMode, palette_entries_for_screen,
};
pub use ui_state::{
    PanelLayout, active_screen, canvas_tool, cycle_guide_section, focus_mode, guide_open,
    guide_scroll_request, guide_section, left_panel_collapsed, panel_layout, request_guide_scroll,
    restore_panel_layout, right_panel_collapsed, runtime_only, select_screen, set_canvas_tool,
    set_guide_open, set_guide_section, set_left_panel_collapsed, set_right_panel_collapsed,
    set_workspace_mode, toggle_focus_mode, toggle_guide, toggle_left_panel, toggle_right_panel,
    workspace_mode,
};

use selection::{CanvasClipboard, prune_selection};

thread_local! {
    static SESSION: RefCell<Option<Rc<RefCell<EditorSession>>>> = const { RefCell::new(None) };
    static NOTICE: RefCell<Option<Notice>> = const { RefCell::new(None) };
    static CLIPBOARD: RefCell<Option<CanvasClipboard>> = const { RefCell::new(None) };
    static PASTE_SERIAL: Cell<u32> = const { Cell::new(0) };
    static VIEW_CENTER_2D: Cell<[f32; 2]> = const { Cell::new([800.0, 450.0]) };
    static VIEW_FOCUS_3D: Cell<[f32; 3]> = const { Cell::new([0.0, 1.4, 0.0]) };
    static ZOOM_2D: Cell<f32> = const { Cell::new(1.0) };
    static SCENE_SHORTCUTS_SUPPRESSED_UNTIL_MS: Cell<f64> = const { Cell::new(0.0) };
    static UI_RUNTIME_PINNED: Cell<bool> = const { Cell::new(false) };
    static SESSION_NEEDS_SAVE: Cell<bool> = const { Cell::new(false) };
}

pub fn suppress_scene_shortcuts_for(duration_ms: f64) {
    let deadline = now_ms() + duration_ms.max(0.0);
    SCENE_SHORTCUTS_SUPPRESSED_UNTIL_MS.with(|until| {
        if deadline > until.get() {
            until.set(deadline);
        }
    });
}

pub fn scene_shortcuts_suppressed() -> bool {
    SCENE_SHORTCUTS_SUPPRESSED_UNTIL_MS.with(|until| now_ms() < until.get())
}

pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs_f64() * 1_000.0)
            .unwrap_or(0.0)
    }
}

fn with_session<T>(f: impl FnOnce(&mut EditorSession) -> T) -> Result<T, String> {
    SESSION.with(|slot| {
        let session = slot
            .borrow()
            .as_ref()
            .cloned()
            .ok_or_else(|| "EditorSession 未初始化".to_string())?;
        let mut session = session.borrow_mut();
        Ok(f(&mut session))
    })
}

pub fn project() -> ProjectDocument {
    with_session(|session| session.project().clone()).unwrap_or_else(|_| station_demo())
}

/// 只读借用当前工程，避免在 4 Hz Tag 刷新路径上深拷贝整个 `ProjectDocument`。
///
/// 返回 `None` 表示会话尚未初始化。`f` 内不要再调用会修改会话的桥接函数
/// （`execute`、`execute_batch`、`undo`、`redo`、`import_json` 等），否则会触发
/// `RefCell` 重入 panic。
pub fn with_project<T>(f: impl FnOnce(&ProjectDocument) -> T) -> Option<T> {
    let session = SESSION.with(|slot| slot.borrow().as_ref().cloned())?;
    let session = session.borrow();
    Some(f(session.project()))
}

/// 只克隆 Tag 定义，不触碰任何画面节点。
pub fn tag_definitions() -> Vec<hmi_core::TagDefinition> {
    with_project(|project| project.tags.clone()).unwrap_or_default()
}

pub fn tag_snapshot() -> TagSnapshot {
    with_session(|session| session.tag_snapshot().clone()).unwrap_or_default()
}

/// 只读借用当前 Tag 快照，用于渲染循环等高频路径，避免克隆整张取值表。
///
/// 与 [`with_project`] 一样，`f` 内不要调用会修改会话的桥接函数。
pub fn with_tag_snapshot<T>(f: impl FnOnce(&TagSnapshot) -> T) -> Option<T> {
    let session = SESSION.with(|slot| slot.borrow().as_ref().cloned())?;
    let session = session.borrow();
    Some(f(session.tag_snapshot()))
}

pub fn document_revision() -> u64 {
    *DOCUMENT_REVISION.read()
}

pub fn tag_revision() -> u64 {
    *TAG_REVISION.read()
}

pub fn delete_fx_revision() -> u64 {
    *DELETE_FX_REVISION.read()
}

pub fn delete_fx() -> Option<DeleteFxEffect> {
    DELETE_FX()
}

fn collect_delete_fx(commands: &[EditorCommand]) -> Option<DeleteFxEffect> {
    let screen_id = active_screen()?;
    let project = project();
    let screen = project.screen(&screen_id)?;
    let mut seen = HashSet::new();
    let mut targets = Vec::new();
    for command in commands {
        let EditorCommand::DeleteNode {
            screen_id: command_screen,
            node_id,
        } = command
        else {
            continue;
        };
        if command_screen != &screen_id || !seen.insert(node_id.clone()) {
            continue;
        }
        match screen {
            Screen::TwoD { nodes, .. } => {
                if let Some(node) = nodes.iter().find(|node| &node.id == node_id) {
                    targets.push(DeleteFxTarget::TwoD { node: node.clone() });
                }
            }
            Screen::ThreeD { nodes, .. } => {
                if let Some(node) = nodes.iter().find(|node| &node.id == node_id) {
                    targets.push(DeleteFxTarget::ThreeD { node: node.clone() });
                }
            }
        }
    }
    if targets.is_empty() {
        None
    } else {
        Some(DeleteFxEffect {
            screen_id,
            document_revision: 0,
            targets,
        })
    }
}

fn publish_delete_fx(mut effect: Option<DeleteFxEffect>) {
    let Some(effect) = effect.as_mut() else {
        return;
    };
    effect.document_revision = document_revision();
    *DELETE_FX.write() = Some(effect.clone());
    *DELETE_FX_REVISION.write() += 1;
}

pub fn execute(command: EditorCommand) -> Result<CommandResult, HmiError> {
    let delete_fx = collect_delete_fx(std::slice::from_ref(&command));
    let result =
        with_session(|session| session.execute(command)).map_err(HmiError::InvalidCommand)??;
    after_document_change(result.document_revision);
    publish_delete_fx(delete_fx);
    Ok(result)
}

pub fn execute_batch(commands: Vec<EditorCommand>) -> Result<BatchCommandResult, HmiError> {
    let delete_fx = collect_delete_fx(&commands);
    let result = with_session(|session| session.execute_batch(commands))
        .map_err(HmiError::InvalidCommand)??;
    after_document_change(result.document_revision);
    publish_delete_fx(delete_fx);
    Ok(result)
}

pub fn undo() -> bool {
    let changed = with_session(EditorSession::undo).unwrap_or(false);
    if changed {
        after_history_change();
    }
    changed
}

pub fn redo() -> bool {
    let changed = with_session(EditorSession::redo).unwrap_or(false);
    if changed {
        after_history_change();
    }
    changed
}

pub fn can_undo() -> bool {
    with_session(|session| session.can_undo()).unwrap_or(false)
}

pub fn can_redo() -> bool {
    with_session(|session| session.can_redo()).unwrap_or(false)
}

fn after_history_change() {
    let revision = with_session(|session| session.document_revision()).unwrap_or(1);
    after_document_change(revision);
}

fn after_document_change(revision: u64) {
    *DOCUMENT_REVISION.write() = revision;
    *TAG_REVISION.write() += 1;
    *SAVE_STATUS.write() = SaveStatus::Pending;
    prune_selection();
}

pub fn project_contains_node(project: &ProjectDocument, node_id: &str) -> bool {
    project.screens.iter().any(|screen| match screen {
        Screen::TwoD { nodes, .. } => nodes.iter().any(|node| node.id == node_id),
        Screen::ThreeD { nodes, .. } => nodes.iter().any(|node| node.id == node_id),
    })
}

pub fn all_node_ids(project: &ProjectDocument) -> HashSet<String> {
    let mut ids = HashSet::new();
    for screen in &project.screens {
        match screen {
            Screen::TwoD { nodes, .. } => ids.extend(nodes.iter().map(|node| node.id.clone())),
            Screen::ThreeD { nodes, .. } => ids.extend(nodes.iter().map(|node| node.id.clone())),
        }
    }
    ids
}

pub fn active_screen_snapshot() -> Option<Screen> {
    let project = project();
    let active = active_screen().or_else(|| Some(project.startup_screen.clone()))?;
    project.screen(&active).cloned()
}

pub fn shutdown_for_tests() {
    SESSION.with(|slot| {
        *slot.borrow_mut() = None;
    });
}

#[cfg(test)]
mod tests {
    use super::init::upgrade_legacy_station_project;
    use super::palette::{
        PLACEMENT_GAP, device_footprint_radius, next_2d_placement, next_3d_position,
        overlaps_nodes_2d,
    };
    use super::{
        GamepadStatus, PALETTE_2D, PALETTE_3D, active_screen, initialize, project,
        shutdown_for_tests,
    };
    use hmi_core::{
        BackdropStyle, DeviceModel, DeviceNode, FIRST_STATION_PAGE_ID, HexColor, Rect,
        STATION_PAGE_COUNT, UiNode, Widget2D, bas_demo,
    };

    #[test]
    fn initializes_outside_browser_runtime() {
        shutdown_for_tests();
        initialize().expect("native bridge should initialize");
        assert!(!project().screens.is_empty());
        assert!(active_screen().is_some());
        shutdown_for_tests();
    }

    #[test]
    fn legacy_demo_is_upgraded_without_dropping_existing_screens() {
        let (project, changed) = upgrade_legacy_station_project(bas_demo());
        assert!(changed);
        assert_eq!(project.startup_screen, FIRST_STATION_PAGE_ID);
        assert!(project.screen("screen.bas_2d").is_some());
        assert!(project.screen("screen.bas_3d").is_some());
        assert!(
            project
                .screens
                .iter()
                .any(|screen| screen.id() == "screen.station.hvac_major.3d")
        );
        // 两张旧演示画面 + 每个专业页面的 2D/3D 两张。
        assert_eq!(project.screens.len(), 2 + STATION_PAGE_COUNT * 2);

        let (_, changed_again) = upgrade_legacy_station_project(project);
        assert!(!changed_again);
    }

    #[test]
    fn recognizes_dualsense_across_platform_names() {
        for id in [
            "DualSense Wireless Controller",
            "PS5 Controller",
            "PlayStation 5 Controller",
        ] {
            assert!(
                GamepadStatus {
                    connected: true,
                    id: id.to_string(),
                }
                .is_dualsense(),
                "{id}"
            );
        }
        assert!(
            !GamepadStatus {
                connected: true,
                id: "Xbox Controller".to_string(),
            }
            .is_dualsense()
        );
    }

    fn panel(id: &str, x: f32, y: f32) -> UiNode {
        UiNode {
            id: id.to_string(),
            name: id.to_string(),
            rect: Rect {
                x,
                y,
                width: 420.0,
                height: 260.0,
            },
            rotation_deg: 0.0,
            z: 1,
            visible: true,
            locked: false,
            widget: Widget2D::Panel {
                fill: HexColor("#101e27".to_string()),
                stroke: HexColor("#2a4b58".to_string()),
                stroke_width: 1.0,
            },
            bindings: Vec::new(),
        }
    }

    fn backdrop(id: &str) -> UiNode {
        UiNode {
            id: id.to_string(),
            name: "画面背景".to_string(),
            rect: Rect {
                x: 0.0,
                y: 0.0,
                width: 1600.0,
                height: 900.0,
            },
            rotation_deg: 0.0,
            z: 0,
            visible: true,
            locked: true,
            widget: Widget2D::Backdrop {
                style: BackdropStyle::TechnicalGrid,
            },
            bindings: Vec::new(),
        }
    }

    fn ahu(id: &str, x: f32, z: f32) -> DeviceNode {
        DeviceNode {
            id: id.to_string(),
            name: id.to_string(),
            position: [x, 1.4, z],
            rotation_deg: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
            visible: true,
            locked: false,
            label: None,
            model: DeviceModel::Ahu {
                size: [4.0, 2.8, 2.2],
                color: HexColor("#23434d".to_string()),
            },
            bindings: Vec::new(),
        }
    }

    #[test]
    fn new_2d_nodes_are_staggered_instead_of_overlapping() {
        let mut nodes = vec![panel("node.panel.0", 500.0, 300.0)];
        for index in 1..6 {
            let placement = next_2d_placement(&nodes, [800.0, 450.0], 420.0, 260.0);
            assert!(
                !overlaps_nodes_2d(placement, &nodes),
                "new panel {index} overlaps: {placement:?}"
            );
            assert!(placement.right() <= 1600.0);
            assert!(placement.bottom() <= 900.0);
            nodes.push(panel(
                &format!("node.panel.{index}"),
                placement.x,
                placement.y,
            ));
        }
    }

    #[test]
    fn new_2d_nodes_stagger_around_full_canvas_backgrounds() {
        let full_canvas_panel = UiNode {
            rect: Rect {
                x: 0.0,
                y: 0.0,
                width: 1600.0,
                height: 900.0,
            },
            ..panel("node.bg", 0.0, 0.0)
        };
        for background in [backdrop("node.screen.backdrop.1"), full_canvas_panel] {
            let mut nodes = vec![background];
            for index in 1..6 {
                let placement = next_2d_placement(&nodes, [800.0, 450.0], 160.0, 120.0);
                assert!(
                    !overlaps_nodes_2d(placement, &nodes),
                    "new symbol {index} overlaps: {placement:?}"
                );
                assert!(placement.right() <= 1600.0);
                assert!(placement.bottom() <= 900.0);
                nodes.push(UiNode {
                    rect: placement,
                    ..panel(&format!("node.pump.{index}"), 0.0, 0.0)
                });
            }
        }
    }

    #[test]
    fn new_3d_devices_clear_existing_footprints() {
        let model = DeviceModel::Ahu {
            size: [4.0, 2.8, 2.2],
            color: HexColor("#23434d".to_string()),
        };
        let radius = device_footprint_radius(&model, [1.0, 1.0, 1.0]);
        let mut nodes = vec![ahu("node.3d.ahu.0", 0.0, 0.0)];
        for index in 1..5 {
            let position = next_3d_position(&nodes, [0.0, 1.4, 0.0], 1.4, radius);
            for existing in &nodes {
                let dx = existing.position[0] - position[0];
                let dz = existing.position[2] - position[2];
                let clearance = radius
                    + device_footprint_radius(&existing.model, existing.scale)
                    + PLACEMENT_GAP;
                assert!(
                    dx * dx + dz * dz >= clearance * clearance - 1e-4,
                    "new AHU {index} overlaps {}: {position:?}",
                    existing.id
                );
            }
            nodes.push(ahu(
                &format!("node.3d.ahu.{index}"),
                position[0],
                position[2],
            ));
        }
    }

    #[test]
    fn palettes_include_complex_equipment() {
        for kind in [
            "ahu",
            "pump",
            "valve",
            "chiller",
            "cooling-tower",
            "heat-exchanger",
            "control-cabinet",
        ] {
            assert!(PALETTE_2D.iter().any(|entry| entry.kind == kind), "{kind}");
            assert!(PALETTE_3D.iter().any(|entry| entry.kind == kind), "{kind}");
        }
    }

    #[test]
    fn three_d_palette_includes_extended_equipment() {
        for kind in ["air-curtain", "precision-ac", "water-tank", "transformer"] {
            assert!(PALETTE_3D.iter().any(|entry| entry.kind == kind), "{kind}");
        }
        assert!(
            PALETTE_3D.len() >= 18,
            "3D equipment library should expose at least 18 models"
        );
    }

    #[test]
    fn two_d_palette_includes_extended_equipment() {
        for kind in ["air-curtain", "precision-ac", "water-tank", "transformer"] {
            assert!(PALETTE_2D.iter().any(|entry| entry.kind == kind), "{kind}");
        }
        assert!(
            PALETTE_2D.len() >= 24,
            "2D widget library should expose at least 24 items"
        );
    }
}
