use super::*;

pub static DOCUMENT_REVISION: GlobalSignal<u64> = Signal::global(|| 1);
pub static TAG_REVISION: GlobalSignal<u64> = Signal::global(|| 1);
pub static SELECTION_REVISION: GlobalSignal<u64> = Signal::global(|| 0);
pub static SELECTED_NODE: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static SELECTED_NODES: GlobalSignal<Vec<String>> = Signal::global(Vec::new);
pub static ACTIVE_SCREEN: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static WORKSPACE_MODE: GlobalSignal<WorkspaceMode> = Signal::global(|| WorkspaceMode::Edit);
pub static NOTICE_REVISION: GlobalSignal<u64> = Signal::global(|| 0);
pub static ENGINE_STATUS: GlobalSignal<EngineStatus> = Signal::global(|| EngineStatus::Starting);
pub static SAVE_STATUS: GlobalSignal<SaveStatus> = Signal::global(|| SaveStatus::Saved);
pub static VIEW_LABELS_3D: GlobalSignal<Vec<SceneLabel3D>> = Signal::global(Vec::new);
pub static AXIS_GIZMO_3D: GlobalSignal<Option<AxisGizmo3D>> = Signal::global(|| None);
pub static CAMERA_RESET_REVISION: GlobalSignal<u32> = Signal::global(|| 0);
pub static CAMERA_COMMAND: GlobalSignal<Option<CameraCommand>> = Signal::global(|| None);
pub static CAMERA_COMMAND_REVISION: GlobalSignal<u64> = Signal::global(|| 0);
pub static ZOOM_2D_REVISION: GlobalSignal<u64> = Signal::global(|| 0);
pub static WEBGPU_READY: GlobalSignal<Option<bool>> = Signal::global(|| None);
pub static FIELD_ERROR_ANNOUNCEMENT: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static RUNTIME_ONLY: GlobalSignal<bool> = Signal::global(|| false);
pub static LEFT_PANEL_COLLAPSED: GlobalSignal<bool> = Signal::global(|| false);
pub static RIGHT_PANEL_COLLAPSED: GlobalSignal<bool> = Signal::global(|| false);
pub static GUIDE_OPEN: GlobalSignal<bool> = Signal::global(|| false);
pub static CANVAS_TOOL: GlobalSignal<CanvasTool> = Signal::global(CanvasTool::default);
pub static GAMEPAD_STATUS: GlobalSignal<GamepadStatus> = Signal::global(GamepadStatus::default);
pub static SELECTED_TAG: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static DELETE_FX: GlobalSignal<Option<DeleteFxEffect>> = Signal::global(|| None);
pub static DELETE_FX_REVISION: GlobalSignal<u64> = Signal::global(|| 0);
pub static CONTROLLER_TUNING_HUD: GlobalSignal<Option<ControllerTuningHud>> =
    Signal::global(|| None);
pub static GAMEPAD_MENU_HUD: GlobalSignal<Option<GamepadMenuHud>> = Signal::global(|| None);
pub static GUIDE_SECTION: GlobalSignal<GuideSection> = Signal::global(GuideSection::default);
pub static GUIDE_SCROLL_REQUEST: GlobalSignal<GuideScrollRequest> =
    Signal::global(GuideScrollRequest::default);
pub static REMOTE_RUNNER_ACTIVE: GlobalSignal<bool> = Signal::global(|| false);
pub static REMOTE_RUNNER_CONNECTED: GlobalSignal<bool> = Signal::global(|| false);
