use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceMode {
    Edit,
    Run,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPreset3D {
    Overview,
    Top,
    Front,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraCommand {
    View2d { center: [f32; 2], zoom: f32 },
    Focus2d,
    View3d { focus: [f32; 3] },
    Focus3d,
    Preset3d(CameraPreset3D),
    Orbit3d { yaw_delta: f32, pitch_delta: f32 },
    Pan3d { right: f32, forward: f32 },
    Zoom3d { factor: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasTool {
    #[default]
    Select,
    Pen,
    Rectangle,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveStatus {
    Saved,
    Pending,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeLevel {
    Info,
    Warning,
    Error,
}

impl NoticeLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            NoticeLevel::Info => "info",
            NoticeLevel::Warning => "warning",
            NoticeLevel::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub level: NoticeLevel,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GamepadStatus {
    pub connected: bool,
    pub id: String,
}

impl GamepadStatus {
    pub fn is_dualsense(&self) -> bool {
        let id = self.id.to_ascii_lowercase();
        id.contains("dualsense") || id.contains("ps5 controller") || id.contains("playstation 5")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ControllerTuningHud {
    pub label: String,
    pub value: f32,
    pub step: f32,
    pub index: usize,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamepadMenuHud {
    pub title: String,
    pub items: Vec<GamepadMenuItemHud>,
    pub index: usize,
    pub hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamepadMenuItemHud {
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GuideSection {
    #[default]
    Start,
    TwoD,
    ThreeD,
    Gamepad,
}

impl GuideSection {
    pub fn next(self, direction: isize) -> Self {
        match (self, direction.is_negative()) {
            (GuideSection::Start, true) => GuideSection::Gamepad,
            (GuideSection::Start, false) => GuideSection::TwoD,
            (GuideSection::TwoD, true) => GuideSection::Start,
            (GuideSection::TwoD, false) => GuideSection::ThreeD,
            (GuideSection::ThreeD, true) => GuideSection::TwoD,
            (GuideSection::ThreeD, false) => GuideSection::Gamepad,
            (GuideSection::Gamepad, true) => GuideSection::ThreeD,
            (GuideSection::Gamepad, false) => GuideSection::Start,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GuideScrollRequest {
    pub revision: u64,
    pub delta: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteEntry {
    pub kind: &'static str,
    pub label: &'static str,
}

pub const PALETTE_2D: &[PaletteEntry] = &[
    PaletteEntry {
        kind: "panel",
        label: "面板",
    },
    PaletteEntry {
        kind: "label",
        label: "文本",
    },
    PaletteEntry {
        kind: "value-card",
        label: "数值卡",
    },
    PaletteEntry {
        kind: "status-lamp",
        label: "状态灯",
    },
    PaletteEntry {
        kind: "bar-gauge",
        label: "仪表条",
    },
    PaletteEntry {
        kind: "button",
        label: "按钮",
    },
    PaletteEntry {
        kind: "page-link",
        label: "页面跳转",
    },
    PaletteEntry {
        kind: "pipe",
        label: "管线",
    },
    PaletteEntry {
        kind: "equipment",
        label: "风机",
    },
    PaletteEntry {
        kind: "pump",
        label: "水泵",
    },
    PaletteEntry {
        kind: "ahu",
        label: "AHU",
    },
    PaletteEntry {
        kind: "chiller",
        label: "冷水机组",
    },
    PaletteEntry {
        kind: "cooling-tower",
        label: "冷却塔",
    },
    PaletteEntry {
        kind: "heat-exchanger",
        label: "板式换热器",
    },
    PaletteEntry {
        kind: "control-cabinet",
        label: "控制柜",
    },
    PaletteEntry {
        kind: "smoke-detector",
        label: "烟感探测器",
    },
    PaletteEntry {
        kind: "manual-call-point",
        label: "手动报警按钮",
    },
    PaletteEntry {
        kind: "fire-hydrant",
        label: "消火栓",
    },
    PaletteEntry {
        kind: "valve",
        label: "阀门",
    },
    PaletteEntry {
        kind: "turnstile",
        label: "闸机",
    },
    PaletteEntry {
        kind: "air-curtain",
        label: "风幕机",
    },
    PaletteEntry {
        kind: "precision-ac",
        label: "精密空调",
    },
    PaletteEntry {
        kind: "water-tank",
        label: "不锈钢水箱",
    },
    PaletteEntry {
        kind: "transformer",
        label: "干式变压器",
    },
];

pub const PALETTE_3D: &[PaletteEntry] = &[
    PaletteEntry {
        kind: "ahu",
        label: "AHU",
    },
    PaletteEntry {
        kind: "fan",
        label: "风机",
    },
    PaletteEntry {
        kind: "pump",
        label: "水泵",
    },
    PaletteEntry {
        kind: "duct",
        label: "风管",
    },
    PaletteEntry {
        kind: "pipe-3d",
        label: "水管",
    },
    PaletteEntry {
        kind: "valve",
        label: "阀门",
    },
    PaletteEntry {
        kind: "chiller",
        label: "冷水机组",
    },
    PaletteEntry {
        kind: "cooling-tower",
        label: "冷却塔",
    },
    PaletteEntry {
        kind: "heat-exchanger",
        label: "板式换热器",
    },
    PaletteEntry {
        kind: "control-cabinet",
        label: "控制柜",
    },
    PaletteEntry {
        kind: "smoke-detector",
        label: "烟感探测器",
    },
    PaletteEntry {
        kind: "manual-call-point",
        label: "手动报警按钮",
    },
    PaletteEntry {
        kind: "fire-hydrant",
        label: "消火栓",
    },
    PaletteEntry {
        kind: "turnstile",
        label: "闸机",
    },
    PaletteEntry {
        kind: "air-curtain",
        label: "风幕机",
    },
    PaletteEntry {
        kind: "precision-ac",
        label: "精密空调",
    },
    PaletteEntry {
        kind: "water-tank",
        label: "不锈钢水箱",
    },
    PaletteEntry {
        kind: "transformer",
        label: "干式变压器",
    },
];

pub fn palette_entries_for_screen(screen: &Screen) -> &'static [PaletteEntry] {
    match screen {
        Screen::TwoD { .. } => PALETTE_2D,
        Screen::ThreeD { .. } => PALETTE_3D,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineStatus {
    Starting,
    Ready,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneLabel3D {
    pub node_id: String,
    pub title: String,
    pub value: String,
    pub left_pct: f32,
    pub top_pct: f32,
    pub point_left_pct: f32,
    pub point_top_pct: f32,
    pub visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AxisGizmo3D {
    pub x: [f32; 2],
    pub y: [f32; 2],
    pub z: [f32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeleteFxTarget {
    TwoD { node: UiNode },
    ThreeD { node: DeviceNode },
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeleteFxEffect {
    pub screen_id: String,
    pub document_revision: u64,
    pub targets: Vec<DeleteFxTarget>,
}

impl DeleteFxEffect {
    pub fn is_three_d(&self) -> bool {
        matches!(self.targets.first(), Some(DeleteFxTarget::ThreeD { .. }))
    }
}
