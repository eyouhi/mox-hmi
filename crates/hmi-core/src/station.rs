use crate::{
    BackdropStyle, BarDirection, Binding, BindingMapping, BindingTarget, ButtonAction, DeviceModel,
    DeviceNode, EquipmentKind, HexColor, ProjectDocument, Rect, Screen, TagValueType, TextAlign,
    UiNode, Widget2D,
};

pub const STATION_PAGE_COUNT: usize = 18;
pub const FIRST_STATION_PAGE_ID: &str = "screen.station.hvac_major";
const STATION_3D_ID_SUFFIX: &str = ".3d";

pub const STATION_PAGE_IDS: [&str; STATION_PAGE_COUNT] = [
    "screen.station.hvac_major",
    "screen.station.hvac_minor",
    "screen.station.tunnel_vent",
    "screen.station.mode_control",
    "screen.station.escalator",
    "screen.station.sensors",
    "screen.station.lighting",
    "screen.station.water",
    "screen.station.fire_shutter",
    "screen.station.water_meter",
    "screen.station.electric_meter",
    "screen.station.fire_power",
    "screen.station.evacuation",
    "screen.station.vrv",
    "screen.station.dual_power",
    "screen.station.electric_fire",
    "screen.station.cross_passage",
    "screen.station.communication",
];

const BG: &str = "#06131e";
const ROOM: &str = "#081c2a";
const ROOM_ALT: &str = "#0a1e2d";
const CARD: &str = "#071927";
const FRAME: &str = "#1d5d7c";
const FRAME_SOFT: &str = "#174662";
const CYAN: &str = "#43d8ff";
const CYAN_SOFT: &str = "#2a91b3";
const GREEN: &str = "#58f7c4";
const AMBER: &str = "#ffc857";
const RED: &str = "#ff6478";
const BLUE: &str = "#73a8ff";
const VIOLET: &str = "#b79cff";
const TEXT: &str = "#d9f6ff";
const MUTED: &str = "#74a8bf";

#[derive(Clone, Copy)]
struct CardSpec {
    label: &'static str,
    tag_id: &'static str,
}

#[derive(Clone, Copy)]
struct PageSpec {
    id: &'static str,
    key: &'static str,
    short: &'static str,
    name: &'static str,
    english: &'static str,
    backdrop: BackdropStyle,
    accent: &'static str,
    cards: [CardSpec; 4],
}

#[derive(Clone, Copy)]
enum SceneKind {
    Ahu,
    Fan,
    Pump,
    Duct,
    Pipe,
    Valve,
    Chiller,
    CoolingTower,
    HeatExchanger,
    ControlCabinet,
}

#[derive(Clone, Copy)]
struct SceneDeviceSpec {
    suffix: &'static str,
    name: &'static str,
    kind: SceneKind,
    position: [f32; 3],
    rotation_y: f32,
}

const fn card(label: &'static str, tag_id: &'static str) -> CardSpec {
    CardSpec { label, tag_id }
}

const fn scene(
    suffix: &'static str,
    name: &'static str,
    kind: SceneKind,
    position: [f32; 3],
    rotation_y: f32,
) -> SceneDeviceSpec {
    SceneDeviceSpec {
        suffix,
        name,
        kind,
        position,
        rotation_y,
    }
}

const PAGES: [PageSpec; STATION_PAGE_COUNT] = [
    PageSpec {
        id: STATION_PAGE_IDS[0],
        key: "hvac_major",
        short: "大系统",
        name: "环控大系统",
        english: "HVAC MAJOR SYSTEM",
        backdrop: BackdropStyle::HvacSchematic,
        accent: CYAN,
        cards: [
            card("送风温度", "bas.ahu.supply_temp"),
            card("送风频率", "bas.supply_fan.freq"),
            card("阀开度", "bas.ahu.valve.opening"),
            card("CO₂ 浓度", "bas.station.co2"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[1],
        key: "hvac_minor",
        short: "小系统",
        name: "环控小系统",
        english: "HVAC MINOR SYSTEM",
        backdrop: BackdropStyle::HvacSchematic,
        accent: GREEN,
        cards: [
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("阀开度", "bas.ahu.valve.opening"),
            card("送风频率", "bas.supply_fan.freq"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[2],
        key: "tunnel_vent",
        short: "隧道风",
        name: "隧道通风",
        english: "TUNNEL VENTILATION",
        backdrop: BackdropStyle::StationSection,
        accent: AMBER,
        cards: [
            card("送风频率", "bas.supply_fan.freq"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("送风温度", "bas.ahu.supply_temp"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[3],
        key: "mode_control",
        short: "模式",
        name: "模式控制",
        english: "OPERATION MODES",
        backdrop: BackdropStyle::TechnicalGrid,
        accent: BLUE,
        cards: [
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("阀开度", "bas.ahu.valve.opening"),
            card("CO₂ 浓度", "bas.station.co2"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[4],
        key: "escalator",
        short: "电扶梯",
        name: "电扶梯",
        english: "ESCALATORS",
        backdrop: BackdropStyle::StationSection,
        accent: CYAN,
        cards: [
            card("车站湿度", "bas.station.humidity"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("送风频率", "bas.supply_fan.freq"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[5],
        key: "sensors",
        short: "传感器",
        name: "环境传感器",
        english: "ENVIRONMENT SENSORS",
        backdrop: BackdropStyle::EquipmentPlan,
        accent: GREEN,
        cards: [
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("送风频率", "bas.supply_fan.freq"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[6],
        key: "lighting",
        short: "照明",
        name: "照明系统",
        english: "LIGHTING SYSTEM",
        backdrop: BackdropStyle::EquipmentPlan,
        accent: AMBER,
        cards: [
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("送风频率", "bas.supply_fan.freq"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[7],
        key: "water",
        short: "给排水",
        name: "给排水系统",
        english: "WATER SUPPLY & DRAINAGE",
        backdrop: BackdropStyle::HvacSchematic,
        accent: "#4fc3ff",
        cards: [
            card("阀开度", "bas.ahu.valve.opening"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[8],
        key: "fire_shutter",
        short: "卷帘",
        name: "防火卷帘门",
        english: "FIRE SHUTTERS",
        backdrop: BackdropStyle::EquipmentPlan,
        accent: "#ffb070",
        cards: [
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("阀开度", "bas.ahu.valve.opening"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[9],
        key: "water_meter",
        short: "水表",
        name: "远传水表",
        english: "REMOTE WATER METERS",
        backdrop: BackdropStyle::TechnicalGrid,
        accent: GREEN,
        cards: [
            card("阀开度", "bas.ahu.valve.opening"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[10],
        key: "electric_meter",
        short: "电表",
        name: "智能电表",
        english: "SMART ELECTRIC METERS",
        backdrop: BackdropStyle::TechnicalGrid,
        accent: BLUE,
        cards: [
            card("送风频率", "bas.supply_fan.freq"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[11],
        key: "fire_power",
        short: "消防电",
        name: "消防电源",
        english: "FIRE POWER SUPPLY",
        backdrop: BackdropStyle::EquipmentPlan,
        accent: "#ff9d66",
        cards: [
            card("送风频率", "bas.supply_fan.freq"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[12],
        key: "evacuation",
        short: "疏散",
        name: "应急疏散",
        english: "EMERGENCY EVACUATION",
        backdrop: BackdropStyle::StationSection,
        accent: GREEN,
        cards: [
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("送风频率", "bas.supply_fan.freq"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[13],
        key: "vrv",
        short: "VRV",
        name: "VRV 空调",
        english: "VRV AIR CONDITIONING",
        backdrop: BackdropStyle::HvacSchematic,
        accent: "#5dd8ff",
        cards: [
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("阀开度", "bas.ahu.valve.opening"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[14],
        key: "dual_power",
        short: "双切箱",
        name: "双切电源箱",
        english: "DUAL POWER TRANSFER",
        backdrop: BackdropStyle::EquipmentPlan,
        accent: VIOLET,
        cards: [
            card("送风频率", "bas.supply_fan.freq"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[15],
        key: "electric_fire",
        short: "电气火",
        name: "电气火灾监控",
        english: "ELECTRICAL FIRE MONITORING",
        backdrop: BackdropStyle::TechnicalGrid,
        accent: RED,
        cards: [
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("送风频率", "bas.supply_fan.freq"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[16],
        key: "cross_passage",
        short: "旁通道",
        name: "区间旁通道门",
        english: "CROSS-PASSAGE DOORS",
        backdrop: BackdropStyle::StationSection,
        accent: AMBER,
        cards: [
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
            card("阀开度", "bas.ahu.valve.opening"),
        ],
    },
    PageSpec {
        id: STATION_PAGE_IDS[17],
        key: "communication",
        short: "通信",
        name: "通信信号",
        english: "COMMUNICATION & SIGNALING",
        backdrop: BackdropStyle::TechnicalGrid,
        accent: "#78e0ff",
        cards: [
            card("送风频率", "bas.supply_fan.freq"),
            card("送风温度", "bas.ahu.supply_temp"),
            card("车站湿度", "bas.station.humidity"),
            card("CO₂ 浓度", "bas.station.co2"),
        ],
    },
];

const SCENE_LAYOUTS: [&[SceneDeviceSpec]; STATION_PAGE_COUNT] = [
    &[
        scene(
            "ahu",
            "AHU-01 组合空调",
            SceneKind::Ahu,
            [-3.4, 1.1, -3.0],
            0.0,
        ),
        scene(
            "fan.supply",
            "SF-01 送风机",
            SceneKind::Fan,
            [2.6, 0.75, -3.2],
            0.0,
        ),
        scene(
            "fan.return",
            "EF-01 回风机",
            SceneKind::Fan,
            [4.8, 0.75, -2.2],
            0.0,
        ),
        scene(
            "chiller",
            "CH-01 冷水机组",
            SceneKind::Chiller,
            [-3.0, 1.0, 2.7],
            0.0,
        ),
        scene(
            "valve",
            "CHW-V 冷冻水阀",
            SceneKind::Valve,
            [0.8, 1.2, 2.6],
            0.0,
        ),
        scene(
            "cooling_tower",
            "CT-01 冷却塔",
            SceneKind::CoolingTower,
            [3.2, 1.6, 2.8],
            0.0,
        ),
        scene("duct", "送风主管", SceneKind::Duct, [1.0, 2.7, 0.0], 0.0),
        scene(
            "cabinet",
            "CP-01 环控控制柜",
            SceneKind::ControlCabinet,
            [5.2, 1.0, 1.9],
            0.0,
        ),
    ],
    &[
        scene(
            "ahu",
            "AHU-02 小系统空调",
            SceneKind::Ahu,
            [0.0, 1.1, -3.0],
            0.0,
        ),
        scene(
            "fan",
            "SF-02 小系统送风机",
            SceneKind::Fan,
            [4.2, 0.75, -2.8],
            0.0,
        ),
        scene(
            "valve",
            "CHW-V 冷冻水阀",
            SceneKind::Valve,
            [-4.0, 1.2, 2.4],
            0.0,
        ),
        scene(
            "cabinet",
            "CP-02 小系统控制柜",
            SceneKind::ControlCabinet,
            [4.6, 1.0, 2.2],
            0.0,
        ),
        scene(
            "duct",
            "小系统送风管",
            SceneKind::Duct,
            [-1.0, 2.6, 1.5],
            0.0,
        ),
    ],
    &[
        scene(
            "fan.west",
            "TVF-W 隧道西送风机",
            SceneKind::Fan,
            [-5.5, 0.8, -3.0],
            0.0,
        ),
        scene(
            "fan.center",
            "TVF-C 隧道中心风机",
            SceneKind::Fan,
            [0.0, 0.8, -3.5],
            0.0,
        ),
        scene(
            "fan.east",
            "TVF-E 隧道东送风机",
            SceneKind::Fan,
            [5.5, 0.8, -3.0],
            0.0,
        ),
        scene(
            "valve",
            "TV-V 隧道风阀",
            SceneKind::Valve,
            [3.7, 1.2, 2.6],
            0.0,
        ),
        scene(
            "duct",
            "隧道通风主管",
            SceneKind::Duct,
            [0.0, 2.6, 0.8],
            0.0,
        ),
        scene(
            "cabinet",
            "TV-CP 隧道通风控制柜",
            SceneKind::ControlCabinet,
            [-4.2, 1.0, 2.5],
            0.0,
        ),
    ],
    &[
        scene(
            "ahu",
            "AHU-01 组合空调",
            SceneKind::Ahu,
            [-3.6, 1.1, -2.8],
            0.0,
        ),
        scene(
            "fan.supply",
            "SF-01 送风机",
            SceneKind::Fan,
            [2.8, 0.8, -3.2],
            0.0,
        ),
        scene(
            "fan.return",
            "EF-01 回风机",
            SceneKind::Fan,
            [5.0, 0.8, -1.1],
            0.0,
        ),
        scene(
            "valve.fresh",
            "F-V 新风阀",
            SceneKind::Valve,
            [-3.2, 1.2, 2.2],
            0.0,
        ),
        scene(
            "valve.return",
            "R-V 回风阀",
            SceneKind::Valve,
            [0.2, 1.2, 2.3],
            0.0,
        ),
        scene(
            "cabinet",
            "MC-CP 模式控制柜",
            SceneKind::ControlCabinet,
            [4.8, 1.0, 2.2],
            0.0,
        ),
    ],
    &[
        scene(
            "esc.1",
            "ESC-01 站厅扶梯控制柜",
            SceneKind::ControlCabinet,
            [-5.2, 1.0, -2.5],
            0.0,
        ),
        scene(
            "esc.2",
            "ESC-02 站台扶梯控制柜",
            SceneKind::ControlCabinet,
            [-1.8, 1.0, -2.5],
            0.0,
        ),
        scene(
            "eps",
            "EPS-01 应急电源柜",
            SceneKind::ControlCabinet,
            [1.8, 1.0, -2.5],
            0.0,
        ),
        scene(
            "cabinet",
            "CP-01 扶梯环控柜",
            SceneKind::ControlCabinet,
            [5.2, 1.0, -2.5],
            0.0,
        ),
        scene(
            "fan",
            "ES-F 扶梯区排风机",
            SceneKind::Fan,
            [0.0, 0.8, 2.4],
            0.0,
        ),
        scene(
            "valve",
            "ES-V 防火阀",
            SceneKind::Valve,
            [4.2, 1.2, 2.6],
            0.0,
        ),
    ],
    &[
        scene(
            "env",
            "ENV-01 环境采集柜",
            SceneKind::ControlCabinet,
            [-5.0, 1.0, -2.5],
            0.0,
        ),
        scene(
            "sensor",
            "SNS-01 传感器机柜",
            SceneKind::ControlCabinet,
            [5.0, 1.0, -2.5],
            0.0,
        ),
        scene(
            "ahu",
            "AHU-01 环境空调",
            SceneKind::Ahu,
            [0.0, 1.1, -2.6],
            0.0,
        ),
        scene(
            "fan",
            "SNS-F 采样风机",
            SceneKind::Fan,
            [0.0, 0.8, 2.4],
            0.0,
        ),
        scene(
            "valve",
            "SNS-V 采样风阀",
            SceneKind::Valve,
            [4.0, 1.2, 2.5],
            0.0,
        ),
    ],
    &[
        scene(
            "light.a",
            "LT-01 站厅照明柜",
            SceneKind::ControlCabinet,
            [-5.2, 1.0, -2.4],
            0.0,
        ),
        scene(
            "light.b",
            "LT-02 站台照明柜",
            SceneKind::ControlCabinet,
            [-1.8, 1.0, -2.4],
            0.0,
        ),
        scene(
            "light.c",
            "LT-03 设备区照明柜",
            SceneKind::ControlCabinet,
            [1.8, 1.0, -2.4],
            0.0,
        ),
        scene(
            "emergency",
            "LT-E 应急照明柜",
            SceneKind::ControlCabinet,
            [5.2, 1.0, -2.4],
            0.0,
        ),
        scene(
            "cabinet",
            "LT-CP 智能照明控制柜",
            SceneKind::ControlCabinet,
            [0.0, 1.0, 2.5],
            0.0,
        ),
    ],
    &[
        scene(
            "pump.chw.1",
            "CHWP-01 冷冻水泵",
            SceneKind::Pump,
            [-4.8, 0.55, -2.4],
            0.0,
        ),
        scene(
            "pump.chw.2",
            "CHWP-02 冷冻水泵",
            SceneKind::Pump,
            [-1.8, 0.55, -2.4],
            0.0,
        ),
        scene(
            "heat_exchanger",
            "HX-01 板式换热器",
            SceneKind::HeatExchanger,
            [3.4, 0.85, -2.0],
            0.0,
        ),
        scene(
            "chiller",
            "CH-01 冷水机组",
            SceneKind::Chiller,
            [-3.8, 1.0, 2.6],
            0.0,
        ),
        scene(
            "valve",
            "CHW-V 冷冻水阀",
            SceneKind::Valve,
            [2.5, 1.2, 2.4],
            0.0,
        ),
        scene("pipe", "冷冻水主管", SceneKind::Pipe, [0.0, 1.2, 2.9], 0.0),
    ],
    &[
        scene(
            "fan.exhaust",
            "SEF-01 排烟风机",
            SceneKind::Fan,
            [-4.0, 0.8, -2.6],
            0.0,
        ),
        scene(
            "fan.supply",
            "SFF-01 补风机",
            SceneKind::Fan,
            [3.8, 0.8, -2.6],
            0.0,
        ),
        scene(
            "valve.a",
            "FSD-01 防火阀",
            SceneKind::Valve,
            [-1.4, 1.2, 0.2],
            0.0,
        ),
        scene(
            "valve.b",
            "FSD-02 排烟阀",
            SceneKind::Valve,
            [1.6, 1.2, 0.2],
            0.0,
        ),
        scene("duct", "消防风管", SceneKind::Duct, [0.0, 2.7, 2.2], 0.0),
        scene(
            "cabinet",
            "FS-CP 防火阀控制柜",
            SceneKind::ControlCabinet,
            [5.4, 1.0, 2.4],
            0.0,
        ),
    ],
    &[
        scene(
            "pipe",
            "远传水表主管",
            SceneKind::Pipe,
            [-4.2, 1.3, 0.0],
            0.0,
        ),
        scene(
            "valve.in",
            "WM-V 进水阀",
            SceneKind::Valve,
            [-1.8, 1.3, 0.0],
            0.0,
        ),
        scene(
            "valve.out",
            "WM-V 出水阀",
            SceneKind::Valve,
            [1.6, 1.3, 0.0],
            0.0,
        ),
        scene(
            "cabinet",
            "WM-01 远传水表柜",
            SceneKind::ControlCabinet,
            [4.8, 1.0, -1.7],
            0.0,
        ),
        scene(
            "pump",
            "WM-P 水表间排水泵",
            SceneKind::Pump,
            [-4.0, 0.55, 3.0],
            0.0,
        ),
    ],
    &[
        scene(
            "meter.hv",
            "EM-01 高压计量柜",
            SceneKind::ControlCabinet,
            [-5.2, 1.0, -2.4],
            0.0,
        ),
        scene(
            "meter.lv",
            "EM-02 低压计量柜",
            SceneKind::ControlCabinet,
            [-1.8, 1.0, -2.4],
            0.0,
        ),
        scene(
            "meter.remote",
            "EM-03 远传电表柜",
            SceneKind::ControlCabinet,
            [1.8, 1.0, -2.4],
            0.0,
        ),
        scene(
            "meter.harmonic",
            "EM-04 谐波监测柜",
            SceneKind::ControlCabinet,
            [5.2, 1.0, -2.4],
            0.0,
        ),
        scene(
            "cabinet",
            "EM-CP 配电控制柜",
            SceneKind::ControlCabinet,
            [0.0, 1.0, 2.5],
            0.0,
        ),
    ],
    &[
        scene(
            "fire.power",
            "FPS-01 消防电源柜",
            SceneKind::ControlCabinet,
            [-4.8, 1.0, -2.3],
            0.0,
        ),
        scene(
            "fire.ats",
            "ATS-01 双切电源箱",
            SceneKind::ControlCabinet,
            [0.0, 1.0, -2.6],
            0.0,
        ),
        scene(
            "fire.pump",
            "FPC-01 消防泵控制柜",
            SceneKind::ControlCabinet,
            [4.8, 1.0, -2.3],
            0.0,
        ),
        scene(
            "pump",
            "FIRE-P 消防泵",
            SceneKind::Pump,
            [0.0, 0.55, 2.5],
            0.0,
        ),
        scene(
            "valve",
            "FIRE-V 消防阀",
            SceneKind::Valve,
            [4.2, 1.2, 2.4],
            0.0,
        ),
    ],
    &[
        scene(
            "eva.a",
            "EVA-01 站厅疏散柜",
            SceneKind::ControlCabinet,
            [-5.2, 1.0, -2.4],
            0.0,
        ),
        scene(
            "eva.b",
            "EVA-02 站台疏散柜",
            SceneKind::ControlCabinet,
            [-1.8, 1.0, -2.4],
            0.0,
        ),
        scene(
            "eva.c",
            "EVA-03 区间疏散柜",
            SceneKind::ControlCabinet,
            [1.8, 1.0, -2.4],
            0.0,
        ),
        scene(
            "pa",
            "PA-01 应急广播柜",
            SceneKind::ControlCabinet,
            [5.2, 1.0, -2.4],
            0.0,
        ),
        scene(
            "fan",
            "EVA-F 疏散区排风机",
            SceneKind::Fan,
            [0.0, 0.8, 2.5],
            0.0,
        ),
    ],
    &[
        scene(
            "ahu",
            "VRV-01 新风机组",
            SceneKind::Ahu,
            [-3.2, 1.1, -2.8],
            0.0,
        ),
        scene(
            "fan.a",
            "VRV-F01 室内风机",
            SceneKind::Fan,
            [2.8, 0.8, -3.0],
            0.0,
        ),
        scene(
            "fan.b",
            "VRV-F02 室内风机",
            SceneKind::Fan,
            [5.0, 0.8, -0.8],
            0.0,
        ),
        scene(
            "valve.a",
            "VRV-V01 冷媒阀",
            SceneKind::Valve,
            [-3.5, 1.2, 2.3],
            0.0,
        ),
        scene(
            "valve.b",
            "VRV-V02 冷媒阀",
            SceneKind::Valve,
            [0.2, 1.2, 2.4],
            0.0,
        ),
        scene(
            "cabinet",
            "VRV-CP 多联机控制柜",
            SceneKind::ControlCabinet,
            [4.8, 1.0, 2.2],
            0.0,
        ),
    ],
    &[
        scene(
            "ats.a",
            "ATS-01 站厅双切箱",
            SceneKind::ControlCabinet,
            [-5.2, 1.0, -2.4],
            0.0,
        ),
        scene(
            "ats.b",
            "ATS-02 站台双切箱",
            SceneKind::ControlCabinet,
            [-1.8, 1.0, -2.4],
            0.0,
        ),
        scene(
            "mains",
            "DP-01 市电进线柜",
            SceneKind::ControlCabinet,
            [1.8, 1.0, -2.4],
            0.0,
        ),
        scene(
            "backup",
            "DP-02 备电进线柜",
            SceneKind::ControlCabinet,
            [5.2, 1.0, -2.4],
            0.0,
        ),
        scene(
            "cabinet",
            "ATS-CP 双电源控制柜",
            SceneKind::ControlCabinet,
            [0.0, 1.0, 2.5],
            0.0,
        ),
    ],
    &[
        scene(
            "efm",
            "EFM-01 电气火灾监控柜",
            SceneKind::ControlCabinet,
            [-4.8, 1.0, -2.2],
            0.0,
        ),
        scene(
            "leak",
            "LKR-01 漏电火灾监控柜",
            SceneKind::ControlCabinet,
            [0.0, 1.0, -2.5],
            0.0,
        ),
        scene(
            "linkage",
            "FAS-01 消防联动控制柜",
            SceneKind::ControlCabinet,
            [4.8, 1.0, -2.2],
            0.0,
        ),
        scene(
            "valve",
            "EFM-V 消防切断阀",
            SceneKind::Valve,
            [0.0, 1.2, 2.3],
            0.0,
        ),
        scene("pipe", "消防水管", SceneKind::Pipe, [0.0, 1.3, 2.8], 0.0),
    ],
    &[
        scene(
            "fan.west",
            "CPF-W 西端旁通风机",
            SceneKind::Fan,
            [-4.2, 0.8, -2.5],
            0.0,
        ),
        scene(
            "fan.east",
            "CPF-E 东端旁通风机",
            SceneKind::Fan,
            [4.2, 0.8, -2.5],
            0.0,
        ),
        scene(
            "valve",
            "CP-V 旁通道风阀",
            SceneKind::Valve,
            [0.0, 1.2, 0.0],
            0.0,
        ),
        scene("pipe", "旁通道水管", SceneKind::Pipe, [0.0, 1.2, 2.8], 0.0),
        scene(
            "cabinet",
            "CP-CP 旁通道控制柜",
            SceneKind::ControlCabinet,
            [5.0, 1.0, 2.4],
            0.0,
        ),
    ],
    &[
        scene(
            "rack.a",
            "COM-01 核心通信柜",
            SceneKind::ControlCabinet,
            [-5.2, 1.0, -2.7],
            0.0,
        ),
        scene(
            "rack.b",
            "COM-02 无线通信柜",
            SceneKind::ControlCabinet,
            [-1.8, 1.0, -2.7],
            0.0,
        ),
        scene(
            "rack.c",
            "COM-03 视频监控柜",
            SceneKind::ControlCabinet,
            [1.8, 1.0, -2.7],
            0.0,
        ),
        scene(
            "rack.d",
            "COM-04 信号 ATS 柜",
            SceneKind::ControlCabinet,
            [5.2, 1.0, -2.7],
            0.0,
        ),
        scene(
            "core",
            "COM-05 核心交换柜",
            SceneKind::ControlCabinet,
            [0.0, 1.0, 2.3],
            0.0,
        ),
        scene(
            "fan",
            "COM-F 通信机房风机",
            SceneKind::Fan,
            [4.2, 0.8, 2.4],
            0.0,
        ),
    ],
];

fn hx(value: &str) -> HexColor {
    HexColor(value.into())
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn text_bindings(project: &ProjectDocument, tag_id: &str) -> Vec<Binding> {
    if tag_id.is_empty() || project.tag(tag_id).is_none() {
        return Vec::new();
    }
    vec![Binding {
        tag_id: tag_id.into(),
        target: BindingTarget::Text,
        mapping: BindingMapping::Format {
            precision: None,
            unit: None,
        },
    }]
}

fn bool_color_bindings(
    project: &ProjectDocument,
    tag_id: &str,
    on: &str,
    off: &str,
) -> Vec<Binding> {
    if tag_id.is_empty() || project.tag(tag_id).is_none() {
        return Vec::new();
    }
    vec![Binding {
        tag_id: tag_id.into(),
        target: BindingTarget::Color,
        mapping: BindingMapping::BoolColor {
            true_color: hx(on),
            false_color: hx(off),
        },
    }]
}

fn progress_bindings(project: &ProjectDocument, tag_id: &str) -> Vec<Binding> {
    if tag_id.is_empty() {
        return Vec::new();
    }
    let Some(tag) = project.tag(tag_id) else {
        return Vec::new();
    };
    vec![Binding {
        tag_id: tag_id.into(),
        target: BindingTarget::Progress,
        mapping: BindingMapping::Range {
            input_min: tag.min.unwrap_or(0.0),
            input_max: tag.max.unwrap_or(100.0),
            output_min: 0.0,
            output_max: 1.0,
            clamp: true,
        },
    }]
}

fn fan_action(project: &ProjectDocument) -> Option<ButtonAction> {
    project
        .tag("bas.supply_fan.run")
        .filter(|tag| tag.writable && tag.value_type == TagValueType::Bool)
        .map(|tag| ButtonAction::ToggleTag {
            tag_id: tag.id.clone(),
        })
}

struct PageBuilder<'a> {
    spec: &'a PageSpec,
    nodes: Vec<UiNode>,
}

impl<'a> PageBuilder<'a> {
    fn new(spec: &'a PageSpec) -> Self {
        Self {
            spec,
            nodes: Vec::new(),
        }
    }

    fn id(&self, suffix: &str) -> String {
        format!("station.{}.{}", self.spec.key, suffix)
    }

    fn push(
        &mut self,
        suffix: &str,
        name: &str,
        rect: Rect,
        z: i32,
        widget: Widget2D,
        bindings: Vec<Binding>,
    ) {
        self.nodes.push(UiNode {
            id: self.id(suffix),
            name: name.into(),
            rect,
            rotation_deg: 0.0,
            z,
            visible: true,
            locked: false,
            widget,
            bindings,
        });
    }

    fn panel(&mut self, suffix: &str, name: &str, rect: Rect, fill: &str, stroke: &str, z: i32) {
        self.push(
            suffix,
            name,
            rect,
            z,
            Widget2D::Panel {
                fill: hx(fill),
                stroke: hx(stroke),
                stroke_width: 1.0,
            },
            Vec::new(),
        );
    }

    fn text(
        &mut self,
        suffix: &str,
        name: &str,
        rect: Rect,
        value: &str,
        size: f32,
        color: &str,
        align: TextAlign,
    ) {
        self.push(
            suffix,
            name,
            rect,
            30,
            Widget2D::Label {
                text: value.into(),
                font_size: size,
                color: hx(color),
                align,
            },
            Vec::new(),
        );
    }

    fn room(&mut self, suffix: &str, value: &str, bounds: Rect, fill: &str) {
        self.panel(suffix, value, bounds, fill, FRAME_SOFT, 3);
        self.text(
            &format!("{suffix}.label"),
            &format!("{value}标签"),
            rect(bounds.x + 12.0, bounds.y + 8.0, bounds.width - 24.0, 18.0),
            value,
            9.5,
            MUTED,
            TextAlign::Left,
        );
    }

    fn card(&mut self, project: &ProjectDocument, suffix: &str, spec: CardSpec, bounds: Rect) {
        self.push(
            suffix,
            spec.label,
            bounds,
            18,
            Widget2D::ValueCard {
                label: spec.label.into(),
            },
            text_bindings(project, spec.tag_id),
        );
    }

    fn lamp(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        label: &str,
        tag_id: &str,
        bounds: Rect,
    ) {
        self.push(
            suffix,
            label,
            bounds,
            18,
            Widget2D::StatusLamp {
                label: label.into(),
            },
            bool_color_bindings(project, tag_id, GREEN, "#31424b"),
        );
    }

    fn gauge(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        name: &str,
        tag_id: &str,
        min: f32,
        max: f32,
        bounds: Rect,
    ) {
        self.push(
            suffix,
            name,
            bounds,
            18,
            Widget2D::BarGauge {
                min,
                max,
                direction: BarDirection::Horizontal,
            },
            progress_bindings(project, tag_id),
        );
    }

    fn button(&mut self, suffix: &str, label: &str, action: ButtonAction, bounds: Rect) {
        self.push(
            suffix,
            label,
            bounds,
            20,
            Widget2D::Button {
                label: label.into(),
                action,
            },
            Vec::new(),
        );
    }

    fn equipment(
        &mut self,
        suffix: &str,
        name: &str,
        bounds: Rect,
        equipment: EquipmentKind,
        label: &str,
        bindings: Vec<Binding>,
    ) {
        self.push(
            suffix,
            name,
            bounds,
            12,
            Widget2D::EquipmentSymbol {
                equipment,
                label: label.into(),
            },
            bindings,
        );
    }

    fn polyline(
        &mut self,
        suffix: &str,
        name: &str,
        points: &[[f32; 2]],
        thickness: f32,
        color: &str,
    ) {
        if points.len() < 2 {
            return;
        }
        let min_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::INFINITY, f32::min);
        let max_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let min_y = points
            .iter()
            .map(|point| point[1])
            .fold(f32::INFINITY, f32::min);
        let max_y = points
            .iter()
            .map(|point| point[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let pad = (thickness * 0.8).max(3.0);
        let bounds = rect(
            min_x - pad,
            min_y - pad,
            (max_x - min_x + pad * 2.0).max(2.0),
            (max_y - min_y + pad * 2.0).max(2.0),
        );
        let local_points = points
            .iter()
            .map(|point| [point[0] - bounds.x, point[1] - bounds.y])
            .collect();
        self.push(
            suffix,
            name,
            bounds,
            9,
            Widget2D::Pipe {
                points: local_points,
                thickness,
                color: hx(color),
            },
            Vec::new(),
        );
    }

    fn sensor_tile(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        location: &str,
        tag_id: &str,
        bounds: Rect,
        accent: &str,
    ) {
        self.panel(suffix, location, bounds, CARD, FRAME_SOFT, 5);
        self.panel(
            &format!("{suffix}.dot"),
            "传感器状态点",
            rect(bounds.x + 14.0, bounds.y + 22.0, 10.0, 10.0),
            accent,
            accent,
            6,
        );
        self.text(
            &format!("{suffix}.name"),
            "传感器位置",
            rect(bounds.x + 34.0, bounds.y + 8.0, bounds.width - 46.0, 18.0),
            location,
            9.5,
            MUTED,
            TextAlign::Left,
        );
        self.push(
            &format!("{suffix}.value"),
            "传感器实时值",
            rect(bounds.x + 34.0, bounds.y + 30.0, bounds.width - 46.0, 24.0),
            30,
            Widget2D::Label {
                text: "--".into(),
                font_size: 14.0,
                color: hx(accent),
                align: TextAlign::Left,
            },
            text_bindings(project, tag_id),
        );
    }

    fn rail_header(&mut self, title: &str, subtitle: &str) {
        self.text(
            "rail.title",
            "状态区标题",
            rect(1080.0, 166.0, 438.0, 22.0),
            title,
            11.0,
            TEXT,
            TextAlign::Left,
        );
        self.text(
            "rail.subtitle",
            "状态区副标题",
            rect(1080.0, 190.0, 438.0, 18.0),
            subtitle,
            8.5,
            MUTED,
            TextAlign::Left,
        );
        self.panel(
            "rail.rule",
            "状态区分隔线",
            rect(1080.0, 216.0, 438.0, 1.0),
            FRAME_SOFT,
            FRAME_SOFT,
            6,
        );
    }

    fn rail_status(&mut self, suffix: &str, label: &str, state: &str, color: &str, y: f32) {
        self.panel(
            &format!("rail.{suffix}"),
            label,
            rect(1080.0, y, 438.0, 48.0),
            CARD,
            FRAME_SOFT,
            5,
        );
        self.panel(
            &format!("rail.{suffix}.dot"),
            "状态点",
            rect(1096.0, y + 18.0, 10.0, 10.0),
            color,
            color,
            6,
        );
        self.text(
            &format!("rail.{suffix}.label"),
            "状态名称",
            rect(1118.0, y + 7.0, 204.0, 18.0),
            label,
            9.5,
            TEXT,
            TextAlign::Left,
        );
        self.text(
            &format!("rail.{suffix}.state"),
            "状态值",
            rect(1118.0, y + 25.0, 360.0, 16.0),
            state,
            8.0,
            color,
            TextAlign::Left,
        );
    }

    fn rail_lamp(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        label: &str,
        tag_id: &str,
        y: f32,
    ) {
        self.lamp(
            project,
            &format!("rail.{suffix}"),
            label,
            tag_id,
            rect(1080.0, y, 438.0, 48.0),
        );
    }

    fn rail_gauge(
        &mut self,
        project: &ProjectDocument,
        suffix: &str,
        name: &str,
        tag_id: &str,
        min: f32,
        max: f32,
    ) {
        self.gauge(
            project,
            &format!("rail.{suffix}"),
            name,
            tag_id,
            min,
            max,
            rect(1080.0, 462.0, 438.0, 84.0),
        );
    }

    fn rail_summary(&mut self, value: &str) {
        self.text(
            "rail.summary",
            "页面摘要",
            rect(1080.0, 558.0, 438.0, 54.0),
            value,
            9.5,
            MUTED,
            TextAlign::Left,
        );
    }

    fn rail_action(&mut self, label: &str, action: Option<ButtonAction>) {
        if let Some(action) = action {
            self.button(
                "rail.action",
                label,
                action,
                rect(1080.0, 620.0, 438.0, 46.0),
            );
        }
    }

    fn rail_hint(&mut self) {
        self.panel(
            "rail.hint.bg",
            "绑定提示背景",
            rect(1080.0, 692.0, 438.0, 44.0),
            "#071827",
            FRAME_SOFT,
            5,
        );
        self.text(
            "rail.hint",
            "点位绑定提示",
            rect(1092.0, 700.0, 414.0, 30.0),
            "选择设备后，在 Inspector 添加并选择 Tag；运行模式点击底部画面索引跳转。",
            8.0,
            MUTED,
            TextAlign::Left,
        );
    }
}

fn rotation_range_bindings(
    project: &ProjectDocument,
    tag_id: &str,
    input_min: f32,
    input_max: f32,
    output_max: f32,
) -> Vec<Binding> {
    if project.tag(tag_id).is_none() {
        return Vec::new();
    }
    vec![Binding {
        tag_id: tag_id.into(),
        target: BindingTarget::RotationSpeed,
        mapping: BindingMapping::Range {
            input_min,
            input_max,
            output_min: 0.0,
            output_max,
            clamp: true,
        },
    }]
}

fn scene_bindings(project: &ProjectDocument, kind: SceneKind) -> Vec<Binding> {
    match kind {
        SceneKind::Ahu => bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
        SceneKind::Fan => {
            let mut bindings =
                bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b");
            bindings.extend(rotation_range_bindings(
                project,
                "bas.supply_fan.freq",
                0.0,
                50.0,
                12.0,
            ));
            bindings
        }
        SceneKind::Pump => {
            bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d")
        }
        SceneKind::Valve => {
            rotation_range_bindings(project, "bas.ahu.valve.opening", 0.0, 100.0, 90.0)
        }
        SceneKind::Chiller => {
            bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d")
        }
        SceneKind::CoolingTower => {
            rotation_range_bindings(project, "bas.supply_fan.freq", 0.0, 50.0, 15.0)
        }
        SceneKind::HeatExchanger => {
            bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d")
        }
        SceneKind::Duct | SceneKind::Pipe | SceneKind::ControlCabinet => Vec::new(),
    }
}

fn scene_model(kind: SceneKind) -> DeviceModel {
    match kind {
        SceneKind::Ahu => DeviceModel::Ahu {
            size: [3.6, 2.2, 2.0],
            color: hx("#23434d"),
        },
        SceneKind::Fan => DeviceModel::Fan {
            size: [1.5, 1.5, 1.5],
            color: hx("#264850"),
        },
        SceneKind::Pump => DeviceModel::Pump {
            size: [1.2, 1.0, 1.0],
            color: hx("#31505a"),
        },
        SceneKind::Duct => DeviceModel::Duct {
            length: 7.0,
            diameter: 0.75,
            color: hx("#2d6d77"),
        },
        SceneKind::Pipe => DeviceModel::Pipe {
            length: 7.0,
            diameter: 0.28,
            color: hx("#2d6d77"),
        },
        SceneKind::Valve => DeviceModel::Valve {
            size: 0.7,
            color: hx("#3b7683"),
        },
        SceneKind::Chiller => DeviceModel::Chiller {
            size: [3.2, 2.0, 2.2],
            color: hx("#23434d"),
        },
        SceneKind::CoolingTower => DeviceModel::CoolingTower {
            size: [2.2, 3.2, 2.2],
            color: hx("#264850"),
        },
        SceneKind::HeatExchanger => DeviceModel::HeatExchanger {
            size: [2.4, 1.6, 1.2],
            color: hx("#31505a"),
        },
        SceneKind::ControlCabinet => DeviceModel::ControlCabinet {
            size: [1.4, 2.0, 0.9],
            color: hx("#2b4a54"),
        },
    }
}

fn station_3d_page(project: &ProjectDocument, index: usize, spec: &PageSpec) -> Screen {
    let nodes = SCENE_LAYOUTS[index]
        .iter()
        .map(|device_spec| DeviceNode {
            id: format!("station3d.{}.{}", spec.key, device_spec.suffix),
            name: device_spec.name.into(),
            position: device_spec.position,
            rotation_deg: [0.0, device_spec.rotation_y, 0.0],
            scale: [1.0, 1.0, 1.0],
            visible: true,
            locked: false,
            label: Some(device_spec.name.into()),
            model: scene_model(device_spec.kind),
            bindings: scene_bindings(project, device_spec.kind),
        })
        .collect();

    Screen::ThreeD {
        id: station_3d_page_id(spec.id).expect("station page IDs are always paired"),
        name: format!("{} · 3D", spec.name),
        background: hx(BG),
        nodes,
    }
}

pub fn station_screens(project: &ProjectDocument) -> Vec<Screen> {
    PAGES
        .iter()
        .enumerate()
        .map(|(index, spec)| station_page(project, index, spec))
        .collect()
}

pub fn station_3d_screens(project: &ProjectDocument) -> Vec<Screen> {
    PAGES
        .iter()
        .enumerate()
        .map(|(index, spec)| station_3d_page(project, index, spec))
        .collect()
}

pub fn station_screen_pairs(project: &ProjectDocument) -> Vec<Screen> {
    station_screens(project)
        .into_iter()
        .zip(station_3d_screens(project))
        .flat_map(|(two_d, three_d)| [two_d, three_d])
        .collect()
}

pub fn station_3d_page_id(screen_id: &str) -> Option<String> {
    STATION_PAGE_IDS
        .contains(&screen_id)
        .then(|| format!("{screen_id}{STATION_3D_ID_SUFFIX}"))
}

pub fn station_2d_page_id(screen_id: &str) -> Option<&str> {
    let page_id = screen_id.strip_suffix(STATION_3D_ID_SUFFIX)?;
    STATION_PAGE_IDS.contains(&page_id).then_some(page_id)
}

pub fn station_demo() -> ProjectDocument {
    let mut project = crate::demo::bas_demo();
    let mut screens = station_screen_pairs(&project);
    screens.extend(project.screens);
    project.id = "project.station_demo".into();
    project.name = "裕安站 BAS 专业画面集".into();
    project.startup_screen = FIRST_STATION_PAGE_ID.into();
    project.screens = screens;
    project
}

fn station_page(project: &ProjectDocument, index: usize, spec: &PageSpec) -> Screen {
    let mut page = PageBuilder::new(spec);
    page.push(
        "backdrop",
        "专业页面背景层",
        rect(0.0, 0.0, 1600.0, 900.0),
        -100,
        Widget2D::Backdrop {
            style: spec.backdrop,
        },
        Vec::new(),
    );
    page.text(
        "title",
        "页面标题",
        rect(42.0, 12.0, 680.0, 44.0),
        &format!("裕安站 · {}", spec.name),
        28.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "subtitle",
        "页面副标题",
        rect(44.0, 58.0, 680.0, 20.0),
        &format!(
            "YU'AN STATION / LINE 22 / {:02} / {:02}  ·  {}",
            index + 1,
            STATION_PAGE_COUNT,
            spec.english
        ),
        9.0,
        MUTED,
        TextAlign::Left,
    );
    page.polyline(
        "header.rule",
        "标题分隔线",
        &[[42.0, 86.0], [882.0, 86.0]],
        1.0,
        FRAME,
    );
    page.button(
        "open.3d",
        "3D 机房",
        ButtonAction::Navigate {
            screen_id: station_3d_page_id(spec.id).expect("station page IDs are always paired"),
        },
        rect(744.0, 20.0, 120.0, 36.0),
    );
    for (card_index, card_spec) in spec.cards.into_iter().enumerate() {
        page.card(
            project,
            &format!("card.{card_index}"),
            card_spec,
            rect(894.0 + card_index as f32 * 162.0, 18.0, 154.0, 66.0),
        );
    }

    page.panel(
        "frame",
        "专业页面框架",
        rect(38.0, 108.0, 1524.0, 670.0),
        "#05121d",
        FRAME,
        1,
    );
    page.panel(
        "workspace",
        "系统流程图区",
        rect(58.0, 152.0, 986.0, 600.0),
        "#061724",
        FRAME_SOFT,
        2,
    );
    page.panel(
        "status",
        "设备状态区",
        rect(1062.0, 152.0, 480.0, 600.0),
        "#061724",
        FRAME_SOFT,
        2,
    );
    page.text(
        "workspace.title",
        "流程区标题",
        rect(72.0, 124.0, 700.0, 20.0),
        "SYSTEM SCHEMATIC / 系统流程",
        9.0,
        spec.accent,
        TextAlign::Left,
    );
    page.text(
        "status.title",
        "状态区标题",
        rect(1076.0, 124.0, 420.0, 20.0),
        "LIVE STATUS / 设备状态",
        9.0,
        spec.accent,
        TextAlign::Left,
    );
    page.text(
        "footer",
        "页脚说明",
        rect(58.0, 756.0, 1400.0, 18.0),
        "每个图形均为可编辑 HMI 节点 · 选择设备后在 Inspector 绑定 Tag · 运行时点击底部索引跳转",
        8.0,
        MUTED,
        TextAlign::Left,
    );

    add_page_body(&mut page, project, index, spec);
    page.rail_hint();
    add_page_navigation(&mut page, index, spec);

    Screen::TwoD {
        id: spec.id.into(),
        name: spec.name.into(),
        background: hx(BG),
        nodes: page.nodes,
    }
}

fn add_page_navigation(page: &mut PageBuilder<'_>, index: usize, spec: &PageSpec) {
    page.panel(
        "nav",
        "专业画面索引",
        rect(38.0, 790.0, 1524.0, 72.0),
        "#071a27",
        FRAME_SOFT,
        6,
    );
    page.text(
        "nav.position",
        "当前页面序号",
        rect(52.0, 802.0, 104.0, 20.0),
        &format!("画面 {:02} / {:02}", index + 1, STATION_PAGE_COUNT),
        10.0,
        spec.accent,
        TextAlign::Left,
    );
    page.text(
        "nav.label",
        "专业索引标题",
        rect(52.0, 824.0, 104.0, 18.0),
        "18 专业直达",
        8.0,
        MUTED,
        TextAlign::Left,
    );
    let button_width = 72.0;
    let gap = 4.0;
    let start = 162.0;
    for (target_index, target) in PAGES.iter().enumerate() {
        page.button(
            &format!("nav.{target_index}"),
            target.short,
            ButtonAction::Navigate {
                screen_id: target.id.into(),
            },
            rect(
                start + target_index as f32 * (button_width + gap),
                808.0,
                button_width,
                36.0,
            ),
        );
    }
    page.panel(
        "nav.current",
        "当前画面标记",
        rect(
            start + index as f32 * (button_width + gap),
            846.0,
            button_width,
            2.0,
        ),
        spec.accent,
        spec.accent,
        7,
    );
}

fn add_page_body(
    page: &mut PageBuilder<'_>,
    project: &ProjectDocument,
    index: usize,
    spec: &PageSpec,
) {
    match index {
        0 => hvac_major_body(page, project),
        1 => hvac_minor_body(page, project),
        2 => tunnel_vent_body(page, project),
        3 => mode_control_body(page, project),
        4 => escalator_body(page, project),
        5 => sensors_body(page, project, spec),
        6 => lighting_body(page, project),
        7 => water_body(page, project),
        8 => fire_shutter_body(page, project),
        9 => water_meter_body(page, project),
        10 => electric_meter_body(page, project),
        11 => fire_power_body(page, project),
        12 => evacuation_body(page, project),
        13 => vrv_body(page, project),
        14 => dual_power_body(page, project),
        15 => electric_fire_body(page, project),
        16 => cross_passage_body(page, project),
        17 => communication_body(page, project),
        _ => {}
    }
}

fn hvac_major_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.ahu",
        "环控机房 / AHU ROOM",
        rect(78.0, 174.0, 340.0, 240.0),
        ROOM,
    );
    page.room(
        "room.plant",
        "冷冻水机房 / CHILLED WATER PLANT",
        rect(78.0, 432.0, 520.0, 300.0),
        ROOM_ALT,
    );
    page.room(
        "room.concourse",
        "站厅公共区 / CONCOURSE",
        rect(618.0, 174.0, 408.0, 558.0),
        ROOM,
    );
    page.equipment(
        "ahu",
        "AHU-01 组合空调",
        rect(110.0, 236.0, 160.0, 104.0),
        EquipmentKind::Ahu,
        "AHU-01",
        bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
    );
    page.equipment(
        "fan.supply",
        "SF-01 送风机",
        rect(296.0, 218.0, 82.0, 78.0),
        EquipmentKind::Fan,
        "SF-01",
        bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b"),
    );
    page.equipment(
        "fan.return",
        "EF-01 回风机",
        rect(296.0, 342.0, 82.0, 78.0),
        EquipmentKind::Fan,
        "EF-01",
        bool_color_bindings(project, "bas.supply_fan.run", "#2a768f", "#17333f"),
    );
    page.equipment(
        "valve.chw",
        "CHW-V 冷冻水阀",
        rect(126.0, 500.0, 64.0, 56.0),
        EquipmentKind::Valve,
        "CHW-V",
        progress_bindings(project, "bas.ahu.valve.opening"),
    );
    page.equipment(
        "chiller.1",
        "CH-01 冷水机组",
        rect(330.0, 474.0, 140.0, 92.0),
        EquipmentKind::Chiller,
        "CH-01",
        bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d"),
    );
    page.equipment(
        "chiller.2",
        "CH-02 冷水机组",
        rect(530.0, 474.0, 140.0, 92.0),
        EquipmentKind::Chiller,
        "CH-02",
        bool_color_bindings(project, "bas.chilled_pump.run", "#2b8f89", "#173b3d"),
    );
    page.equipment(
        "cabinet",
        "CP-01 环控控制柜",
        rect(830.0, 226.0, 102.0, 160.0),
        EquipmentKind::ControlCabinet,
        "CP-01",
        Vec::new(),
    );
    page.polyline(
        "duct.supply",
        "送风主管",
        &[
            [378.0, 252.0],
            [618.0, 252.0],
            [618.0, 332.0],
            [830.0, 332.0],
            [830.0, 402.0],
        ],
        12.0,
        "#217890",
    );
    page.polyline(
        "duct.return",
        "回风主管",
        &[[378.0, 376.0], [746.0, 376.0], [746.0, 492.0]],
        9.0,
        "#26596d",
    );
    page.polyline(
        "pipe.chw",
        "冷冻水供水",
        &[
            [196.0, 528.0],
            [196.0, 690.0],
            [330.0, 690.0],
            [330.0, 568.0],
        ],
        8.0,
        "#216b9c",
    );
    page.polyline(
        "pipe.chw.return",
        "冷冻水回水",
        &[
            [470.0, 520.0],
            [560.0, 520.0],
            [560.0, 610.0],
            [730.0, 610.0],
            [730.0, 404.0],
        ],
        8.0,
        "#2d6d9c",
    );
    page.text(
        "label.supply",
        "送风主管标签",
        rect(472.0, 226.0, 180.0, 18.0),
        "送风主管 / SUPPLY DUCT",
        8.5,
        CYAN,
        TextAlign::Left,
    );
    page.text(
        "label.return",
        "回风主管标签",
        rect(472.0, 400.0, 180.0, 18.0),
        "回风主管 / RETURN DUCT",
        8.5,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "label.chw",
        "冷冻水管标签",
        rect(210.0, 668.0, 200.0, 18.0),
        "CHW SUPPLY / RETURN",
        8.5,
        BLUE,
        TextAlign::Left,
    );
    page.text(
        "label.public",
        "公共区说明",
        rect(654.0, 520.0, 334.0, 96.0),
        "站厅送风、回风与冷冻水联调\nAHU 联锁 · 变频送风 · 阀位反馈\n选择任一设备可在右侧绑定点位",
        10.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("大系统运行状态", "AIR HANDLING / CHILLED WATER");
    page.rail_lamp(
        project,
        "fan.run",
        "SF-01 送风机运行",
        "bas.supply_fan.run",
        236.0,
    );
    page.rail_lamp(
        project,
        "fan.fault",
        "送风机故障",
        "bas.supply_fan.fault",
        292.0,
    );
    page.rail_status("ahu", "AHU-01 控制", "自动 / 联锁运行", GREEN, 348.0);
    page.rail_status("chw", "冷冻水系统", "2 台冷机 · 1 台运行", CYAN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "冷冻水阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("1 × AHU-01 组合空调\n2 × 风机 · 2 × 冷水机组\n设备、管线与点位均可单独编辑");
    page.rail_action("启动 / 停止送风机", fan_action(project));
}

fn hvac_minor_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.east",
        "站厅东端 / EAST HALL",
        rect(78.0, 174.0, 300.0, 250.0),
        ROOM,
    );
    page.room(
        "room.west",
        "站厅西端 / WEST HALL",
        rect(78.0, 436.0, 300.0, 296.0),
        ROOM_ALT,
    );
    page.room(
        "room.management",
        "设备管理用房 / PLANT ROOM",
        rect(398.0, 174.0, 300.0, 250.0),
        ROOM_ALT,
    );
    page.room(
        "room.public",
        "公共区 / PUBLIC AREA",
        rect(718.0, 174.0, 308.0, 558.0),
        ROOM,
    );
    for (suffix, label, bounds) in [
        ("ahu.east", "AHU-E01", rect(108.0, 236.0, 110.0, 72.0)),
        ("ahu.west", "AHU-W01", rect(108.0, 496.0, 110.0, 72.0)),
        ("ahu.management", "AHU-M01", rect(428.0, 236.0, 110.0, 72.0)),
    ] {
        page.equipment(
            suffix,
            label,
            bounds,
            EquipmentKind::Ahu,
            label,
            bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
        );
    }
    for (suffix, label, bounds) in [
        ("fan.east", "FCU-E", rect(232.0, 244.0, 56.0, 56.0)),
        ("fan.west", "FCU-W", rect(232.0, 504.0, 56.0, 56.0)),
        ("fan.management", "FCU-M", rect(552.0, 244.0, 56.0, 56.0)),
    ] {
        page.equipment(
            suffix,
            label,
            bounds,
            EquipmentKind::Fan,
            label,
            bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b"),
        );
    }
    page.equipment(
        "valve",
        "CHW-V02 区域水阀",
        rect(612.0, 330.0, 56.0, 50.0),
        EquipmentKind::Valve,
        "CHW-V02",
        progress_bindings(project, "bas.ahu.valve.opening"),
    );
    page.equipment(
        "cabinet",
        "CP-M 小系统控制柜",
        rect(840.0, 270.0, 92.0, 140.0),
        EquipmentKind::ControlCabinet,
        "CP-M",
        Vec::new(),
    );
    page.polyline(
        "duct.supply",
        "小系统送风管",
        &[
            [160.0, 310.0],
            [700.0, 310.0],
            [700.0, 430.0],
            [840.0, 430.0],
        ],
        9.0,
        "#217890",
    );
    page.polyline(
        "duct.return",
        "小系统回风管",
        &[[160.0, 360.0], [660.0, 360.0], [660.0, 270.0]],
        7.0,
        "#26596d",
    );
    page.polyline(
        "pipe.branch",
        "支路水管",
        &[
            [160.0, 568.0],
            [160.0, 640.0],
            [640.0, 640.0],
            [640.0, 380.0],
        ],
        6.0,
        "#216b9c",
    );
    page.text(
        "label.rooms",
        "小系统说明",
        rect(738.0, 500.0, 266.0, 110.0),
        "站厅东、西端与设备管理用房\n三套末端空调独立控制\n送风温度 / 湿度 / 阀位联动",
        10.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "label.return",
        "回风管标签",
        rect(454.0, 338.0, 160.0, 18.0),
        "RETURN / 回风",
        8.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("小系统运行状态", "TERMINAL UNITS / ROOM COMFORT");
    page.rail_lamp(
        project,
        "fan.run",
        "末端风机运行",
        "bas.supply_fan.run",
        236.0,
    );
    page.rail_lamp(
        project,
        "fan.fault",
        "末端风机故障",
        "bas.supply_fan.fault",
        292.0,
    );
    page.rail_status("east", "站厅东端", "24.1 °C / 52 %RH", GREEN, 348.0);
    page.rail_status("west", "站厅西端", "23.8 °C / 54 %RH", CYAN, 404.0);
    page.rail_gauge(
        project,
        "humidity",
        "车站湿度",
        "bas.station.humidity",
        30.0,
        80.0,
    );
    page.rail_summary("3 × 末端 AHU\n3 × 风机盘管 · 1 × 区域水阀\n就地控制与环控大系统联锁");
    page.rail_action("启动 / 停止末端送风机", fan_action(project));
}

fn tunnel_vent_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "shaft.left",
        "1 号风井 / SHAFT 1",
        rect(78.0, 174.0, 140.0, 558.0),
        ROOM_ALT,
    );
    page.room(
        "shaft.right",
        "2 号风井 / SHAFT 2",
        rect(886.0, 174.0, 140.0, 558.0),
        ROOM_ALT,
    );
    page.room(
        "tunnel.upper",
        "上行区间隧道 / UPPER TUNNEL",
        rect(238.0, 220.0, 628.0, 180.0),
        ROOM,
    );
    page.room(
        "platform",
        "站台层 / PLATFORM",
        rect(238.0, 420.0, 628.0, 90.0),
        "#071827",
    );
    page.room(
        "tunnel.lower",
        "下行区间隧道 / LOWER TUNNEL",
        rect(238.0, 530.0, 628.0, 180.0),
        ROOM,
    );
    for (suffix, label, bounds) in [
        ("fan.left.upper", "TVF-01", rect(96.0, 236.0, 100.0, 88.0)),
        ("fan.left.lower", "TVF-02", rect(96.0, 404.0, 100.0, 88.0)),
        ("fan.right.upper", "TVF-03", rect(906.0, 236.0, 100.0, 88.0)),
        ("fan.right.lower", "TVF-04", rect(906.0, 404.0, 100.0, 88.0)),
    ] {
        page.equipment(
            suffix,
            label,
            bounds,
            EquipmentKind::Fan,
            label,
            bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b"),
        );
    }
    for (suffix, label, bounds) in [
        ("damper.1", "DMP-01", rect(300.0, 248.0, 58.0, 50.0)),
        ("damper.2", "DMP-02", rect(300.0, 318.0, 58.0, 50.0)),
        ("damper.3", "DMP-03", rect(300.0, 560.0, 58.0, 50.0)),
        ("damper.4", "DMP-04", rect(748.0, 248.0, 58.0, 50.0)),
        ("damper.5", "DMP-05", rect(748.0, 560.0, 58.0, 50.0)),
    ] {
        page.equipment(
            suffix,
            label,
            bounds,
            EquipmentKind::Valve,
            label,
            progress_bindings(project, "bas.ahu.valve.opening"),
        );
    }
    page.polyline(
        "air.upper",
        "上行车隧通风路径",
        &[
            [196.0, 280.0],
            [238.0, 280.0],
            [238.0, 310.0],
            [866.0, 310.0],
            [866.0, 280.0],
        ],
        9.0,
        "#2a91b3",
    );
    page.polyline(
        "air.lower",
        "下行车隧通风路径",
        &[
            [196.0, 548.0],
            [238.0, 548.0],
            [238.0, 620.0],
            [866.0, 620.0],
            [866.0, 548.0],
        ],
        9.0,
        "#2a91b3",
    );
    page.polyline(
        "platform.link",
        "站台送风立管",
        &[[552.0, 400.0], [552.0, 530.0]],
        7.0,
        "#217890",
    );
    page.text(
        "label.air",
        "隧道气流标签",
        rect(454.0, 284.0, 280.0, 20.0),
        "TUNNEL AIR PATH →  TVF 联锁",
        9.0,
        AMBER,
        TextAlign::Center,
    );
    page.text(
        "label.mode",
        "隧道通风模式",
        rect(454.0, 444.0, 280.0, 40.0),
        "正常 / 阻塞 / 火灾工况\n风阀与隧道风机联锁",
        9.0,
        TEXT,
        TextAlign::Center,
    );

    page.rail_header("隧道通风状态", "TVF / SHAFT / DAMPER");
    page.rail_lamp(
        project,
        "tvf.run",
        "TVF-01 运行",
        "bas.supply_fan.run",
        236.0,
    );
    page.rail_lamp(
        project,
        "tvf.fault",
        "隧道风机故障",
        "bas.supply_fan.fault",
        292.0,
    );
    page.rail_status("shaft", "风井压差", "正常 / 12 Pa", GREEN, 348.0);
    page.rail_status("damper", "排烟风阀", "5 / 5 反馈正常", CYAN, 404.0);
    page.rail_gauge(
        project,
        "damper.position",
        "风阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("4 × 隧道风机 TVF\n5 × 电动风阀\n阻塞与火灾工况可联动");
    page.rail_action("启动 / 停止隧道风机", fan_action(project));
}

fn mode_control_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    mode_card(
        page,
        "normal",
        "正常工况",
        "NORMAL / AUTO",
        "按 CO₂ 与温湿度调节",
        rect(90.0, 210.0, 390.0, 170.0),
        GREEN,
        true,
    );
    mode_card(
        page,
        "fire",
        "火灾工况",
        "FIRE / SMOKE",
        "排烟风机全开，风阀联锁",
        rect(520.0, 210.0, 390.0, 170.0),
        AMBER,
        false,
    );
    mode_card(
        page,
        "blocked",
        "阻塞工况",
        "BLOCKED / TUNNEL",
        "区间温升控制，TVF 联动",
        rect(90.0, 410.0, 390.0, 170.0),
        RED,
        false,
    );
    mode_card(
        page,
        "night",
        "夜间工况",
        "NIGHT / LOW LOAD",
        "低频运行，照明降载",
        rect(520.0, 410.0, 390.0, 170.0),
        BLUE,
        false,
    );
    page.polyline(
        "link.horizontal",
        "模式横向联动",
        &[[280.0, 390.0], [720.0, 390.0]],
        4.0,
        FRAME_SOFT,
    );
    page.polyline(
        "link.vertical",
        "模式纵向联动",
        &[[505.0, 250.0], [505.0, 540.0]],
        4.0,
        FRAME_SOFT,
    );
    page.panel(
        "schedule",
        "模式联锁矩阵",
        rect(930.0, 210.0, 84.0, 370.0),
        ROOM_ALT,
        FRAME_SOFT,
        3,
    );
    page.text(
        "schedule.label",
        "模式矩阵标签",
        rect(940.0, 224.0, 64.0, 18.0),
        "联锁",
        9.0,
        MUTED,
        TextAlign::Center,
    );
    for (index, (label, color)) in [
        ("风机", GREEN),
        ("风阀", CYAN),
        ("照明", AMBER),
        ("广播", BLUE),
    ]
    .into_iter()
    .enumerate()
    {
        page.text(
            &format!("schedule.{index}"),
            "联锁项目",
            rect(936.0, 264.0 + index as f32 * 64.0, 72.0, 20.0),
            label,
            9.0,
            color,
            TextAlign::Center,
        );
    }
    page.text(
        "mode.footer",
        "模式说明",
        rect(90.0, 604.0, 600.0, 96.0),
        "模式切换由车站 BAS 与 FAS 共同确认\n当前保持「正常工况」，按钮和联锁点均可单独绑定\n运行模式下可从底部索引进入其他专业页面",
        10.0,
        TEXT,
        TextAlign::Left,
    );
    page.equipment(
        "control_cabinet",
        "MODE-CP 模式控制柜",
        rect(716.0, 608.0, 148.0, 88.0),
        EquipmentKind::ControlCabinet,
        "MODE-CP",
        bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
    );
    page.polyline(
        "control_bus",
        "模式控制总线",
        &[[790.0, 608.0], [790.0, 580.0]],
        4.0,
        BLUE,
    );

    page.rail_header("模式控制状态", "MODE / INTERLOCK / SCHEDULE");
    page.rail_status("mode", "当前模式", "正常工况 / AUTO", GREEN, 236.0);
    page.rail_status("interlock", "联锁条件", "全部满足", GREEN, 292.0);
    page.rail_lamp(project, "fan", "送风机运行", "bas.supply_fan.run", 348.0);
    page.rail_lamp(
        project,
        "fault",
        "送风机故障",
        "bas.supply_fan.fault",
        404.0,
    );
    page.rail_gauge(
        project,
        "valve",
        "模式执行阀位",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("4 套运行模式\n12 个联锁条件\n正常 / 阻塞 / 火灾 / 夜间");
    page.rail_action("启动 / 停止送风机", fan_action(project));
}

fn mode_card(
    page: &mut PageBuilder<'_>,
    suffix: &str,
    title: &str,
    english: &str,
    detail: &str,
    bounds: Rect,
    accent: &str,
    active: bool,
) {
    page.panel(
        &format!("mode.{suffix}"),
        title,
        bounds,
        if active { "#0a2733" } else { "#071825" },
        if active { accent } else { FRAME_SOFT },
        3,
    );
    page.panel(
        &format!("mode.{suffix}.mark"),
        "模式状态条",
        rect(bounds.x, bounds.y, 4.0, bounds.height),
        accent,
        accent,
        4,
    );
    page.text(
        &format!("mode.{suffix}.title"),
        "模式名称",
        rect(bounds.x + 18.0, bounds.y + 18.0, bounds.width - 36.0, 26.0),
        title,
        16.0,
        if active { TEXT } else { MUTED },
        TextAlign::Left,
    );
    page.text(
        &format!("mode.{suffix}.english"),
        "模式英文名",
        rect(bounds.x + 18.0, bounds.y + 48.0, bounds.width - 36.0, 18.0),
        english,
        8.5,
        accent,
        TextAlign::Left,
    );
    page.text(
        &format!("mode.{suffix}.detail"),
        "模式说明",
        rect(bounds.x + 18.0, bounds.y + 78.0, bounds.width - 36.0, 62.0),
        detail,
        9.5,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        &format!("mode.{suffix}.state"),
        "模式状态",
        rect(
            bounds.x + 18.0,
            bounds.y + bounds.height - 30.0,
            bounds.width - 36.0,
            18.0,
        ),
        if active {
            "● 当前运行"
        } else {
            "○ 待命"
        },
        9.0,
        if active { GREEN } else { MUTED },
        TextAlign::Left,
    );
}

fn escalator_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.panel(
        "floor.upper",
        "站厅层楼板",
        rect(78.0, 226.0, 900.0, 34.0),
        "#0c3045",
        CYAN_SOFT,
        3,
    );
    page.panel(
        "floor.lower",
        "站台层楼板",
        rect(78.0, 630.0, 900.0, 34.0),
        "#0c3045",
        CYAN_SOFT,
        3,
    );
    for (index, x) in [150.0_f32, 390.0, 630.0].into_iter().enumerate() {
        page.polyline(
            &format!("escalator.{index}"),
            "自动扶梯梯路",
            &[[x, 628.0], [x + 170.0, 262.0]],
            10.0,
            "#2fb3cc",
        );
        page.polyline(
            &format!("handrail.{index}"),
            "自动扶梯扶手带",
            &[[x - 8.0, 608.0], [x + 158.0, 246.0]],
            3.0,
            "#70e4ff",
        );
        page.text(
            &format!("label.{index}"),
            "自动扶梯编号",
            rect(x, 664.0, 170.0, 22.0),
            &format!("{}# 自动扶梯 · 站厅 ↔ 站台", index + 1),
            9.0,
            MUTED,
            TextAlign::Center,
        );
    }
    page.equipment(
        "cabinet.1",
        "ESC-CP01 扶梯控制柜",
        rect(860.0, 280.0, 96.0, 150.0),
        EquipmentKind::ControlCabinet,
        "ESC-CP01",
        Vec::new(),
    );
    page.equipment(
        "cabinet.2",
        "ESC-CP02 扶梯控制柜",
        rect(860.0, 464.0, 96.0, 110.0),
        EquipmentKind::ControlCabinet,
        "ESC-CP02",
        Vec::new(),
    );
    page.polyline(
        "evac.arrow",
        "疏散方向",
        &[[118.0, 706.0], [430.0, 706.0]],
        3.0,
        GREEN,
    );
    page.text(
        "evac.label",
        "疏散方向标签",
        rect(118.0, 712.0, 300.0, 18.0),
        "疏散方向 → 站厅出口",
        8.0,
        GREEN,
        TextAlign::Left,
    );
    page.text(
        "note",
        "扶梯运行说明",
        rect(78.0, 174.0, 900.0, 40.0),
        "3 台自动扶梯 · 2 台上行 / 1 台备用 · 变频节能运行",
        11.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("电扶梯运行状态", "ESCALATOR / DRIVE / SAFETY");
    page.rail_status("up", "1# 扶梯", "上行运行 / 0.50 m/s", GREEN, 236.0);
    page.rail_status("down", "2# 扶梯", "下行运行 / 0.50 m/s", CYAN, 292.0);
    page.rail_status("standby", "3# 扶梯", "备用 / 自动唤醒", AMBER, 348.0);
    page.rail_status("safety", "安全回路", "急停与梳齿保护正常", GREEN, 404.0);
    page.rail_summary("3 × 自动扶梯\n2 × 变频驱动柜\n运行方向、故障与急停均可绑定点位");
}

fn sensors_body(page: &mut PageBuilder<'_>, project: &ProjectDocument, spec: &PageSpec) {
    page.room(
        "room.east",
        "站厅东端 / EAST HALL",
        rect(78.0, 174.0, 300.0, 250.0),
        ROOM,
    );
    page.room(
        "room.west",
        "站厅西端 / WEST HALL",
        rect(78.0, 436.0, 300.0, 296.0),
        ROOM_ALT,
    );
    page.room(
        "room.plant",
        "设备管理用房 / PLANT ROOM",
        rect(398.0, 174.0, 300.0, 250.0),
        ROOM_ALT,
    );
    page.room(
        "room.platform",
        "站台层 / PLATFORM",
        rect(398.0, 436.0, 300.0, 296.0),
        ROOM,
    );
    page.room(
        "room.exit",
        "出入口 / ENTRANCE",
        rect(718.0, 174.0, 308.0, 250.0),
        ROOM,
    );
    page.room(
        "room.shaft",
        "风井 / SHAFT",
        rect(718.0, 436.0, 308.0, 296.0),
        ROOM_ALT,
    );
    for (suffix, location, tag_id, x, y, accent) in [
        (
            "east.co2",
            "站厅东端 · CO₂",
            "bas.station.co2",
            104.0,
            260.0,
            spec.accent,
        ),
        (
            "west.hum",
            "站厅西端 · 湿度",
            "bas.station.humidity",
            104.0,
            520.0,
            CYAN,
        ),
        (
            "plant.temp",
            "设备房 · 送风温度",
            "bas.ahu.supply_temp",
            424.0,
            260.0,
            spec.accent,
        ),
        (
            "platform.co2",
            "站台层 · CO₂",
            "bas.station.co2",
            424.0,
            520.0,
            CYAN,
        ),
        (
            "exit.hum",
            "出入口 · 湿度",
            "bas.station.humidity",
            744.0,
            260.0,
            spec.accent,
        ),
        (
            "shaft.temp",
            "风井 · 送风温度",
            "bas.ahu.supply_temp",
            744.0,
            520.0,
            CYAN,
        ),
    ] {
        page.sensor_tile(
            project,
            &format!("sensor.{suffix}"),
            location,
            tag_id,
            rect(x, y, 246.0, 64.0),
            accent,
        );
    }
    page.polyline(
        "bus",
        "传感器总线",
        &[[100.0, 380.0], [970.0, 380.0]],
        4.0,
        CYAN_SOFT,
    );
    page.polyline(
        "bus.platform",
        "站台传感器支线",
        &[[548.0, 380.0], [548.0, 436.0]],
        3.0,
        CYAN_SOFT,
    );
    page.text(
        "bus.label",
        "传感器总线标签",
        rect(620.0, 386.0, 260.0, 18.0),
        "BACnet / MODBUS SENSOR BUS",
        8.0,
        spec.accent,
        TextAlign::Left,
    );
    page.equipment(
        "gateway",
        "ENV-GW01 环境采集网关",
        rect(866.0, 610.0, 100.0, 70.0),
        EquipmentKind::ControlCabinet,
        "ENV-GW01",
        Vec::new(),
    );

    page.rail_header("环境传感器状态", "TEMPERATURE / HUMIDITY / CO₂");
    page.rail_status("online", "在线传感器", "48 / 48 在线", GREEN, 236.0);
    page.rail_status("bus", "采集总线", "MODBUS RTU / 正常", CYAN, 292.0);
    page.rail_status("calibration", "校准状态", "本月已校准", GREEN, 348.0);
    page.rail_status("alarm", "环境告警", "无越限", AMBER, 404.0);
    page.rail_gauge(
        project,
        "co2",
        "站厅 CO₂ 浓度",
        "bas.station.co2",
        400.0,
        1200.0,
    );
    page.rail_summary("6 类环境测点\n温度 / 湿度 / CO₂ / 压差\n全部节点可选择并重新绑定 Tag");
}

fn lighting_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.concourse",
        "站厅公共区 / CONCOURSE",
        rect(78.0, 174.0, 620.0, 250.0),
        ROOM,
    );
    page.room(
        "room.platform",
        "站台公共区 / PLATFORM",
        rect(78.0, 436.0, 620.0, 296.0),
        ROOM_ALT,
    );
    page.room(
        "room.equipment",
        "照明配电间 / LIGHTING PANEL",
        rect(718.0, 174.0, 308.0, 558.0),
        ROOM_ALT,
    );
    for row in 0..2 {
        for column in 0..7 {
            page.panel(
                &format!("light.concourse.{row}.{column}"),
                "站厅照明回路",
                rect(
                    108.0 + column as f32 * 78.0,
                    246.0 + row as f32 * 86.0,
                    46.0,
                    14.0,
                ),
                "#43d8ff",
                "#2a91b3",
                6,
            );
            page.panel(
                &format!("light.platform.{row}.{column}"),
                "站台照明回路",
                rect(
                    108.0 + column as f32 * 78.0,
                    516.0 + row as f32 * 86.0,
                    46.0,
                    14.0,
                ),
                "#ffc857",
                "#a8873c",
                6,
            );
        }
    }
    page.equipment(
        "panel.1",
        "LP-01 照明配电柜",
        rect(746.0, 226.0, 116.0, 180.0),
        EquipmentKind::ControlCabinet,
        "LP-01 / HALL",
        Vec::new(),
    );
    page.equipment(
        "panel.2",
        "LP-02 照明配电柜",
        rect(884.0, 226.0, 116.0, 180.0),
        EquipmentKind::ControlCabinet,
        "LP-02 / PLATFORM",
        Vec::new(),
    );
    page.polyline(
        "bus.concourse",
        "站厅照明母线",
        &[
            [746.0, 300.0],
            [712.0, 300.0],
            [712.0, 220.0],
            [108.0, 220.0],
            [108.0, 246.0],
        ],
        5.0,
        CYAN,
    );
    page.polyline(
        "bus.platform",
        "站台照明母线",
        &[
            [746.0, 360.0],
            [704.0, 360.0],
            [704.0, 490.0],
            [108.0, 490.0],
            [108.0, 516.0],
        ],
        5.0,
        AMBER,
    );
    page.panel(
        "emergency",
        "应急照明集中电源",
        rect(746.0, 470.0, 254.0, 120.0),
        "#0a2232",
        FRAME_SOFT,
        3,
    );
    page.text(
        "emergency.label",
        "应急照明标签",
        rect(760.0, 488.0, 226.0, 60.0),
        "EPS-01 集中电源\n蓄电池 92% · 应急回路 8 路\n切换时间 < 0.25 s",
        10.0,
        GREEN,
        TextAlign::Left,
    );
    page.text(
        "metric",
        "照明负载",
        rect(748.0, 626.0, 250.0, 60.0),
        "站厅调光 62%  /  站台 75%\n功率 18.4 kW · 节能模式",
        9.5,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "note",
        "照明说明",
        rect(96.0, 206.0, 580.0, 18.0),
        "公共区照明按客流与自然光自动调光",
        9.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("照明运行状态", "CONCOURSE / PLATFORM / EMERGENCY");
    page.rail_status("concourse", "站厅照明", "自动调光 / 62%", CYAN, 236.0);
    page.rail_status("platform", "站台照明", "自动调光 / 75%", AMBER, 292.0);
    page.rail_status("emergency", "应急照明", "EPS 正常 / 92%", GREEN, 348.0);
    page.rail_status("fault", "回路故障", "无", GREEN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "环境联动阀位",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("26 个照明回路\n2 × 配电柜 · 1 × EPS\n每个灯带和配电回路均可编辑");
}

fn water_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.tank",
        "生活水箱 / WATER TANK",
        rect(78.0, 174.0, 220.0, 370.0),
        ROOM,
    );
    page.room(
        "room.pump",
        "泵房 / PUMP ROOM",
        rect(320.0, 174.0, 340.0, 370.0),
        ROOM_ALT,
    );
    page.room(
        "room.platform",
        "站台给排水 / PLATFORM DRAIN",
        rect(78.0, 560.0, 582.0, 172.0),
        ROOM,
    );
    page.panel(
        "tank",
        "生活水箱",
        rect(104.0, 224.0, 168.0, 270.0),
        "#0b2638",
        CYAN_SOFT,
        4,
    );
    page.panel(
        "tank.level",
        "水箱液位",
        rect(116.0, 278.0, 144.0, 164.0),
        "#1f668f",
        "#4fc3ff",
        5,
    );
    page.text(
        "tank.label",
        "水箱标签",
        rect(118.0, 238.0, 140.0, 30.0),
        "WT-01\n75% · 18.6 m³",
        10.0,
        TEXT,
        TextAlign::Center,
    );
    page.equipment(
        "pump.1",
        "P-01 生活泵",
        rect(350.0, 250.0, 100.0, 84.0),
        EquipmentKind::Pump,
        "P-01",
        bool_color_bindings(project, "bas.chilled_pump.run", "#2ba78f", "#173c3b"),
    );
    page.equipment(
        "pump.2",
        "P-02 排水泵",
        rect(478.0, 250.0, 100.0, 84.0),
        EquipmentKind::Pump,
        "P-02",
        bool_color_bindings(project, "bas.chilled_pump.run", "#2ba78f", "#173c3b"),
    );
    page.equipment(
        "valve",
        "WV-01 给水阀",
        rect(350.0, 386.0, 64.0, 56.0),
        EquipmentKind::Valve,
        "WV-01",
        progress_bindings(project, "bas.ahu.valve.opening"),
    );
    page.equipment(
        "pressure",
        "PT-01 气压罐",
        rect(478.0, 386.0, 120.0, 84.0),
        EquipmentKind::HeatExchanger,
        "PT-01",
        Vec::new(),
    );
    page.equipment(
        "cabinet",
        "给排水控制柜",
        rect(852.0, 248.0, 106.0, 156.0),
        EquipmentKind::ControlCabinet,
        "WP-CP",
        Vec::new(),
    );
    page.polyline(
        "pipe.supply",
        "给水主管",
        &[[238.0, 306.0], [350.0, 306.0], [350.0, 292.0]],
        8.0,
        "#2a91b3",
    );
    page.polyline(
        "pipe.riser",
        "给水立管",
        &[
            [560.0, 306.0],
            [670.0, 306.0],
            [670.0, 700.0],
            [520.0, 700.0],
        ],
        8.0,
        "#2a91b3",
    );
    page.polyline(
        "pipe.drain",
        "排水管",
        &[[150.0, 700.0], [150.0, 760.0], [610.0, 760.0]],
        7.0,
        "#216b9c",
    );
    page.text(
        "label.pump",
        "泵组说明",
        rect(342.0, 448.0, 280.0, 64.0),
        "一用一备 · 自动轮换\n低液位启泵 / 高液位停泵",
        9.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "label.platform",
        "站台排水说明",
        rect(98.0, 580.0, 520.0, 40.0),
        "站台排水沟 · 集水坑 · 区间废水泵",
        9.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("给排水运行状态", "TANK / PUMP / DRAIN");
    page.rail_lamp(
        project,
        "pump.run",
        "生活泵运行",
        "bas.chilled_pump.run",
        236.0,
    );
    page.rail_status("tank", "生活水箱", "75% / 18.6 m³", CYAN, 292.0);
    page.rail_status("pressure", "给水压力", "0.32 MPa / 正常", GREEN, 348.0);
    page.rail_status("drain", "排水泵", "自动 / 集水坑低", GREEN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "给水阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("2 × 给排水泵\n1 × 生活水箱 · 1 × 气压罐\n液位、压力与泵组状态可绑点");
}

fn fire_shutter_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.polyline(
        "wall",
        "防火分区墙",
        &[[78.0, 220.0], [966.0, 220.0]],
        3.0,
        FRAME,
    );
    for (index, x) in [130.0_f32, 420.0, 710.0].into_iter().enumerate() {
        page.panel(
            &format!("shutter.{index}.frame"),
            "防火卷帘门框",
            rect(x, 220.0, 160.0, 300.0),
            "#081c2a",
            FRAME_SOFT,
            3,
        );
        for slat in 0..9 {
            page.panel(
                &format!("shutter.{index}.slat.{slat}"),
                "卷帘门帘片",
                rect(x + 10.0, 236.0 + slat as f32 * 30.0, 140.0, 20.0),
                if slat % 2 == 0 { "#17435a" } else { "#12384d" },
                "#2c9dbe",
                6,
            );
        }
        page.text(
            &format!("shutter.{index}.label"),
            "卷帘门标签",
            rect(x, 532.0, 160.0, 22.0),
            &format!("FS-{:02} · 防火分区", index + 1),
            9.0,
            MUTED,
            TextAlign::Center,
        );
    }
    page.equipment(
        "control",
        "FAS 联动控制柜",
        rect(890.0, 250.0, 96.0, 166.0),
        EquipmentKind::ControlCabinet,
        "FAS-CP",
        Vec::new(),
    );
    for (index, x) in [180.0_f32, 470.0, 760.0].into_iter().enumerate() {
        page.panel(
            &format!("detector.{index}"),
            "烟感探测器",
            rect(x, 182.0, 44.0, 18.0),
            "#ffc857",
            "#a8873c",
            6,
        );
    }
    page.polyline(
        "fas.bus",
        "消防联动总线",
        &[[920.0, 220.0], [920.0, 174.0], [180.0, 174.0]],
        3.0,
        AMBER,
    );
    page.text(
        "note",
        "卷帘门说明",
        rect(96.0, 586.0, 800.0, 100.0),
        "3 樘防火卷帘 · 2 步降落 · 烟感与温感联动\n卷帘控制柜、探测器与门体均可单独选择\n点击门体后在 Inspector 绑定开闭状态点位",
        10.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("防火卷帘状态", "SHUTTER / DETECTOR / FAS");
    page.rail_status("shutter", "3 樘卷帘", "全部待命 / 100% 开启", GREEN, 236.0);
    page.rail_status(
        "detector",
        "烟感探测器",
        "3 / 3 在线 · 无火警",
        GREEN,
        292.0,
    );
    page.rail_status("fas", "FAS 联动", "通信正常", CYAN, 348.0);
    page.rail_status("fault", "设备故障", "无", AMBER, 404.0);
    page.rail_gauge(_project, "valve", "卷帘下降比例", "", 0.0, 100.0);
    page.rail_summary("3 × 防火卷帘\n3 × 烟感探测器\nFAS / BAS 双向联锁");
}

fn water_meter_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.polyline(
        "pipe.main",
        "远传水表主管",
        &[[88.0, 318.0], [960.0, 318.0]],
        10.0,
        "#2a91b3",
    );
    for row in 0..2 {
        for column in 0..4 {
            let index = row * 4 + column;
            let x = 112.0 + column as f32 * 196.0;
            let y = 214.0 + row as f32 * 236.0;
            page.equipment(
                &format!("meter.{index}"),
                "远传水表",
                rect(x, y, 112.0, 116.0),
                EquipmentKind::ControlCabinet,
                &format!("WM-{:02}", index + 1),
                Vec::new(),
            );
            page.polyline(
                &format!("branch.{index}"),
                "水表支管",
                &[[x + 56.0, 318.0], [x + 56.0, y + 116.0]],
                4.0,
                "#2a91b3",
            );
            page.text(
                &format!("value.{index}"),
                "水表读数",
                rect(x + 6.0, y + 78.0, 100.0, 18.0),
                "0.0 m³/h",
                8.0,
                GREEN,
                TextAlign::Center,
            );
        }
    }
    page.panel(
        "gateway",
        "远传水表网关",
        rect(864.0, 536.0, 100.0, 86.0),
        ROOM_ALT,
        FRAME_SOFT,
        3,
    );
    page.text(
        "gateway.label",
        "水表网关标签",
        rect(872.0, 552.0, 84.0, 54.0),
        "WATER\nGW-01\nLORA",
        9.0,
        GREEN,
        TextAlign::Center,
    );
    page.text(
        "note",
        "水表说明",
        rect(96.0, 692.0, 700.0, 36.0),
        "8 只远传水表 · 4 个计量分区 · 每小时上传累计流量",
        9.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("远传水表状态", "FLOW / TOTAL / PRESSURE");
    page.rail_status("online", "水表在线", "8 / 8 在线", GREEN, 236.0);
    page.rail_status("flow", "瞬时流量", "2.84 m³/h", CYAN, 292.0);
    page.rail_status("today", "今日用水", "42.6 m³", BLUE, 348.0);
    page.rail_status("gateway", "采集网关", "LoRa / 信号良好", GREEN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "主管阀门开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("8 × 远传水表\n4 × 计量分区\n用量与阀门状态均可绑定点位");
}

fn electric_meter_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.polyline(
        "bus.upper",
        "低压母线",
        &[[88.0, 252.0], [960.0, 252.0]],
        8.0,
        "#5077a8",
    );
    page.polyline(
        "bus.lower",
        "备用母线",
        &[[88.0, 646.0], [960.0, 646.0]],
        6.0,
        "#5077a8",
    );
    for index in 0..6 {
        let x = 108.0 + index as f32 * 144.0;
        page.equipment(
            &format!("meter.{index}"),
            "智能电表",
            rect(x, 294.0, 108.0, 154.0),
            EquipmentKind::ControlCabinet,
            &format!("EM-{:02}", index + 1),
            Vec::new(),
        );
        page.polyline(
            &format!("branch.{index}"),
            "电表支路",
            &[[x + 54.0, 252.0], [x + 54.0, 294.0]],
            3.0,
            "#5077a8",
        );
        page.panel(
            &format!("ct.{index}"),
            "电流互感器",
            rect(x + 34.0, 456.0, 40.0, 26.0),
            "#1d3f5e",
            "#5f9ed1",
            6,
        );
        page.text(
            &format!("value.{index}"),
            "电表读数",
            rect(x + 4.0, 494.0, 100.0, 22.0),
            "32.6 kW",
            8.5,
            BLUE,
            TextAlign::Center,
        );
    }
    page.panel(
        "gateway",
        "电力采集网关",
        rect(100.0, 544.0, 260.0, 76.0),
        ROOM_ALT,
        FRAME_SOFT,
        3,
    );
    page.text(
        "gateway.label",
        "电力网关标签",
        rect(116.0, 558.0, 228.0, 46.0),
        "POWER GW-01 · MODBUS TCP\n24 路电表 · 15 min 冻结",
        9.0,
        BLUE,
        TextAlign::Left,
    );
    page.text(
        "note",
        "电表说明",
        rect(400.0, 554.0, 550.0, 60.0),
        "6 只智能电表 · 电压 / 电流 / 功率 / 累计电量\n每只电表均可单独选择并绑定计量点位",
        9.5,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("智能电表状态", "ENERGY / POWER / METER BUS");
    page.rail_status("online", "电表在线", "6 / 6 在线", GREEN, 236.0);
    page.rail_status("power", "总有功功率", "196.4 kW", BLUE, 292.0);
    page.rail_status("energy", "今日用电", "1,284 kWh", CYAN, 348.0);
    page.rail_status("bus", "采集总线", "MODBUS TCP / 正常", GREEN, 404.0);
    page.rail_gauge(project, "load", "变压器负载率", "", 0.0, 100.0);
    page.rail_summary("6 × 智能电表\n24 × 计量回路\n电压、电流与累计电量可绑点");
}

fn fire_power_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.battery",
        "消防电源室 / BATTERY ROOM",
        rect(78.0, 174.0, 500.0, 558.0),
        ROOM,
    );
    page.room(
        "room.distribution",
        "消防配电间 / FIRE POWER ROOM",
        rect(598.0, 174.0, 428.0, 558.0),
        ROOM_ALT,
    );
    for (index, x) in [108.0_f32, 230.0, 352.0].into_iter().enumerate() {
        page.panel(
            &format!("battery.{index}"),
            "蓄电池屏",
            rect(x, 236.0, 96.0, 260.0),
            "#0b2638",
            "#8b6a3c",
            4,
        );
        for cell in 0..4 {
            page.panel(
                &format!("battery.{index}.cell.{cell}"),
                "蓄电池组",
                rect(x + 12.0, 252.0 + cell as f32 * 56.0, 72.0, 40.0),
                "#18354a",
                "#b88b45",
                6,
            );
        }
        page.text(
            &format!("battery.{index}.label"),
            "电池屏标签",
            rect(x, 512.0, 96.0, 40.0),
            &format!("BAT-0{}\n110 V", index + 1),
            8.5,
            AMBER,
            TextAlign::Center,
        );
    }
    page.equipment(
        "ats",
        "ATS 双电源切换柜",
        rect(640.0, 250.0, 130.0, 180.0),
        EquipmentKind::ControlCabinet,
        "ATS-01",
        Vec::new(),
    );
    page.equipment(
        "distribution",
        "消防配电柜",
        rect(824.0, 250.0, 130.0, 180.0),
        EquipmentKind::ControlCabinet,
        "FIRE-DP",
        Vec::new(),
    );
    page.polyline(
        "feed.a",
        "市电 A 路",
        &[[468.0, 320.0], [640.0, 320.0]],
        7.0,
        "#d28f4d",
    );
    page.polyline(
        "feed.b",
        "市电 B 路",
        &[[468.0, 380.0], [640.0, 380.0]],
        7.0,
        "#5077a8",
    );
    page.polyline(
        "feed.load",
        "消防负载母线",
        &[[770.0, 330.0], [824.0, 330.0]],
        7.0,
        "#ff9d66",
    );
    page.text(
        "ats.label",
        "ATS 说明",
        rect(638.0, 446.0, 320.0, 76.0),
        "双电源自动切换 · 切换时间 < 0.5 s\n消防设备优先保障 · 蓄电池浮充",
        9.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "battery.summary",
        "电池摘要",
        rect(108.0, 566.0, 430.0, 86.0),
        "3 组 110 V 消防电源屏\n蓄电池容量 92% · 备电 180 min\n每块电池屏均可独立绑定点位",
        9.5,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "note",
        "消防电源说明",
        rect(640.0, 554.0, 340.0, 72.0),
        "市电 A / B 双路输入\nATS 状态与电池电压实时采集",
        9.0,
        AMBER,
        TextAlign::Left,
    );

    page.rail_header("消防电源状态", "BATTERY / ATS / DISTRIBUTION");
    page.rail_status("battery", "蓄电池组", "3 / 3 正常 · 92%", GREEN, 236.0);
    page.rail_status("ats", "ATS 切换", "市电 A 路供电", CYAN, 292.0);
    page.rail_lamp(project, "ready", "消防电源就绪", "", 348.0);
    page.rail_status("backup", "备电时长", "180 min", AMBER, 404.0);
    page.rail_gauge(project, "voltage", "蓄电池电压", "", 0.0, 100.0);
    page.rail_summary("3 × 消防电源屏\n1 × ATS 双切柜\n市电、电池与负载状态可绑点");
}

fn evacuation_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.panel(
        "floor.hall",
        "站厅层平面",
        rect(78.0, 190.0, 860.0, 200.0),
        ROOM,
        FRAME_SOFT,
        3,
    );
    page.panel(
        "floor.platform",
        "站台层平面",
        rect(78.0, 470.0, 860.0, 180.0),
        ROOM_ALT,
        FRAME_SOFT,
        3,
    );
    page.text(
        "floor.hall.label",
        "站厅层标签",
        rect(94.0, 202.0, 220.0, 18.0),
        "L1 · 站厅层",
        9.5,
        CYAN,
        TextAlign::Left,
    );
    page.text(
        "floor.platform.label",
        "站台层标签",
        rect(94.0, 482.0, 220.0, 18.0),
        "L2 · 站台层",
        9.5,
        CYAN,
        TextAlign::Left,
    );
    page.polyline(
        "route.platform",
        "站台疏散路径",
        &[
            [190.0, 560.0],
            [720.0, 560.0],
            [720.0, 350.0],
            [870.0, 350.0],
        ],
        7.0,
        GREEN,
    );
    page.polyline(
        "route.hall",
        "站厅疏散路径",
        &[[350.0, 300.0], [820.0, 300.0], [820.0, 250.0]],
        7.0,
        GREEN,
    );
    page.polyline(
        "stair.1",
        "疏散楼梯 1",
        &[[500.0, 470.0], [580.0, 390.0]],
        6.0,
        "#58f7c4",
    );
    page.polyline(
        "stair.2",
        "疏散楼梯 2",
        &[[650.0, 470.0], [730.0, 390.0]],
        6.0,
        "#58f7c4",
    );
    for (index, x) in [810.0_f32, 860.0].into_iter().enumerate() {
        page.panel(
            &format!("exit.{index}"),
            "疏散出口",
            rect(x, 248.0, 34.0, 72.0),
            "#0b3a35",
            GREEN,
            4,
        );
    }
    page.text(
        "exit.label",
        "出口标签",
        rect(736.0, 168.0, 172.0, 20.0),
        "EXIT → 1 号口 / 2 号口",
        8.5,
        GREEN,
        TextAlign::Right,
    );
    page.panel(
        "assembly",
        "应急集合点",
        rect(100.0, 682.0, 180.0, 48.0),
        "#0b3a35",
        GREEN,
        4,
    );
    page.text(
        "assembly.label",
        "集合点标签",
        rect(112.0, 694.0, 156.0, 20.0),
        "应急集合点 / A-01",
        9.0,
        GREEN,
        TextAlign::Center,
    );
    page.equipment(
        "eps",
        "EPS-CP 应急照明控制柜",
        rect(798.0, 488.0, 124.0, 130.0),
        EquipmentKind::ControlCabinet,
        "EPS-CP",
        Vec::new(),
    );
    page.polyline(
        "eps.feed",
        "应急照明供电",
        &[[798.0, 552.0], [720.0, 552.0], [720.0, 560.0]],
        4.0,
        AMBER,
    );
    page.text(
        "note",
        "疏散说明",
        rect(306.0, 682.0, 630.0, 50.0),
        "站台 → 疏散楼梯 → 站厅 → 地面出口\n绿色路径为当前推荐疏散方向，应急照明自动点亮",
        9.5,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("应急疏散状态", "ROUTE / EXIT / LIGHTING");
    page.rail_status(
        "route",
        "推荐疏散路径",
        "站台 → 站厅 → 2 号口",
        GREEN,
        236.0,
    );
    page.rail_status("exit", "疏散出口", "2 / 2 畅通", GREEN, 292.0);
    page.rail_status("lighting", "应急照明", "EPS 正常 / 92%", CYAN, 348.0);
    page.rail_status("broadcast", "应急广播", "待命 / 分区 4", AMBER, 404.0);
    page.rail_summary("2 条疏散楼梯\n2 个地面出口\n路径、出口与广播均可绑定点位");
}

fn vrv_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.outdoor",
        "室外机平台 / OUTDOOR UNITS",
        rect(78.0, 174.0, 430.0, 230.0),
        ROOM_ALT,
    );
    page.room(
        "room.indoor",
        "设备管理用房 / INDOOR UNITS",
        rect(528.0, 174.0, 498.0, 558.0),
        ROOM,
    );
    page.room(
        "room.public",
        "站厅公共区 / CONCOURSE",
        rect(78.0, 432.0, 430.0, 300.0),
        ROOM,
    );
    for index in 0..4 {
        page.equipment(
            &format!("outdoor.{index}"),
            "VRV 室外机",
            rect(104.0 + index as f32 * 94.0, 240.0, 78.0, 106.0),
            EquipmentKind::Fan,
            &format!("VRF-{:02}", index + 1),
            bool_color_bindings(project, "bas.supply_fan.run", "#2aa38f", "#173c3b"),
        );
    }
    for index in 0..4 {
        page.equipment(
            &format!("indoor.{index}"),
            "VRV 室内机",
            rect(
                570.0 + (index % 2) as f32 * 190.0,
                260.0 + (index / 2) as f32 * 180.0,
                150.0,
                92.0,
            ),
            EquipmentKind::Ahu,
            &format!("IDU-{:02}", index + 1),
            bool_color_bindings(project, "bas.supply_fan.run", "#2b8ba8", "#173744"),
        );
    }
    page.polyline(
        "refrigerant.loop",
        "冷媒回路",
        &[
            [182.0, 346.0],
            [182.0, 400.0],
            [500.0, 400.0],
            [500.0, 270.0],
            [570.0, 270.0],
        ],
        7.0,
        "#5dd8ff",
    );
    page.polyline(
        "refrigerant.return",
        "冷媒回气",
        &[
            [182.0, 380.0],
            [460.0, 380.0],
            [460.0, 520.0],
            [760.0, 520.0],
            [760.0, 440.0],
        ],
        5.0,
        "#2a91b3",
    );
    page.text(
        "note",
        "VRV 说明",
        rect(104.0, 468.0, 370.0, 100.0),
        "4 台室外机 · 4 台室内机\n冷媒管路与房间负荷联动\n设备与管路全部可编辑",
        10.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "loop.label",
        "冷媒回路标签",
        rect(292.0, 402.0, 240.0, 18.0),
        "REFRIGERANT LOOP / 冷媒环网",
        8.0,
        CYAN,
        TextAlign::Left,
    );

    page.rail_header("VRV 空调状态", "OUTDOOR / INDOOR / REFRIGERANT");
    page.rail_lamp(
        project,
        "vrv.run",
        "VRV 系统运行",
        "bas.supply_fan.run",
        236.0,
    );
    page.rail_status("outdoor", "室外机", "4 / 4 在线", GREEN, 292.0);
    page.rail_status("indoor", "室内机", "4 / 4 运行", CYAN, 348.0);
    page.rail_status("temp", "房间温度", "24.0 °C / 设定 23.5 °C", GREEN, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "电子膨胀阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("4 × VRV 室外机\n4 × 室内机\n冷媒回路与房间点位可绑点");
}

fn dual_power_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.room(
        "room.a",
        "A 路电源 / SOURCE A",
        rect(78.0, 174.0, 300.0, 558.0),
        ROOM,
    );
    page.room(
        "room.b",
        "B 路电源 / SOURCE B",
        rect(706.0, 174.0, 300.0, 558.0),
        ROOM_ALT,
    );
    page.panel(
        "source.a",
        "A 路进线柜",
        rect(116.0, 248.0, 130.0, 260.0),
        "#0b2638",
        "#8b6a3c",
        4,
    );
    page.panel(
        "source.b",
        "B 路进线柜",
        rect(838.0, 248.0, 130.0, 260.0),
        "#0b2638",
        "#5077a8",
        4,
    );
    page.text(
        "source.a.label",
        "A 路标签",
        rect(128.0, 270.0, 106.0, 90.0),
        "市电 A\n380 V\n50 Hz",
        11.0,
        AMBER,
        TextAlign::Center,
    );
    page.text(
        "source.b.label",
        "B 路标签",
        rect(850.0, 270.0, 106.0, 90.0),
        "市电 B\n380 V\n50 Hz",
        11.0,
        BLUE,
        TextAlign::Center,
    );
    page.equipment(
        "ats",
        "ATS 双切箱",
        rect(430.0, 282.0, 200.0, 190.0),
        EquipmentKind::ControlCabinet,
        "ATS-01",
        Vec::new(),
    );
    page.polyline(
        "line.a",
        "A 路输入",
        &[[246.0, 340.0], [430.0, 340.0]],
        8.0,
        AMBER,
    );
    page.polyline(
        "line.b",
        "B 路输入",
        &[[838.0, 410.0], [630.0, 410.0]],
        8.0,
        BLUE,
    );
    page.polyline(
        "line.load",
        "双切后负载",
        &[
            [630.0, 380.0],
            [746.0, 380.0],
            [746.0, 600.0],
            [500.0, 600.0],
            [500.0, 472.0],
        ],
        7.0,
        VIOLET,
    );
    page.text(
        "ats.label",
        "ATS 状态标签",
        rect(442.0, 320.0, 176.0, 80.0),
        "ATS\n主用 A / 备用 B\n切换 0.32 s",
        10.0,
        VIOLET,
        TextAlign::Center,
    );
    page.panel(
        "load",
        "重要负载母线",
        rect(360.0, 580.0, 280.0, 70.0),
        "#0a2232",
        FRAME_SOFT,
        3,
    );
    page.text(
        "load.label",
        "重要负载标签",
        rect(378.0, 594.0, 244.0, 42.0),
        "消防 / 通信 / 应急照明\n负载率 46% · 三相平衡",
        9.0,
        TEXT,
        TextAlign::Left,
    );
    page.text(
        "note",
        "双切箱说明",
        rect(112.0, 560.0, 240.0, 90.0),
        "双路电源自动切换\n每路电源与切换状态均可绑点",
        9.0,
        MUTED,
        TextAlign::Left,
    );

    page.rail_header("双切电源状态", "SOURCE A / SOURCE B / ATS");
    page.rail_status("a", "A 路电源", "正常 / 380 V", AMBER, 236.0);
    page.rail_status("b", "B 路电源", "备用 / 380 V", BLUE, 292.0);
    page.rail_status("ats", "ATS 状态", "主用 A / 备用 B", VIOLET, 348.0);
    page.rail_status("load", "重要负载", "46% / 三相平衡", GREEN, 404.0);
    page.rail_gauge(_project, "load.gauge", "ATS 负载率", "", 0.0, 100.0);
    page.rail_summary("2 路市电输入\n1 × ATS 双切箱\n电源、切换与负载状态可绑点");
}

fn electric_fire_body(page: &mut PageBuilder<'_>, _project: &ProjectDocument) {
    page.room(
        "room.distribution",
        "低压配电室 / DISTRIBUTION",
        rect(78.0, 174.0, 620.0, 340.0),
        ROOM,
    );
    page.room(
        "room.control",
        "消防控制室 / FIRE CONTROL",
        rect(718.0, 174.0, 308.0, 340.0),
        ROOM_ALT,
    );
    page.room(
        "room.cable",
        "电缆夹层 / CABLE TRENCH",
        rect(78.0, 526.0, 948.0, 206.0),
        ROOM_ALT,
    );
    for index in 0..4 {
        let x = 108.0 + index as f32 * 142.0;
        page.equipment(
            &format!("cabinet.{index}"),
            "低压配电柜",
            rect(x, 238.0, 108.0, 180.0),
            EquipmentKind::ControlCabinet,
            &format!("LV-{:02}", index + 1),
            Vec::new(),
        );
        page.panel(
            &format!("detector.{index}"),
            "剩余电流探测器",
            rect(x + 34.0, 448.0, 40.0, 28.0),
            "#ff6478",
            "#9f3c4b",
            6,
        );
    }
    page.equipment(
        "host",
        "电气火灾监控主机",
        rect(750.0, 248.0, 120.0, 190.0),
        EquipmentKind::ControlCabinet,
        "EF-01",
        Vec::new(),
    );
    page.polyline(
        "bus",
        "剩余电流采集总线",
        &[[128.0, 486.0], [810.0, 486.0], [810.0, 438.0]],
        4.0,
        RED,
    );
    page.polyline(
        "cable.1",
        "电缆桥架 1",
        &[[100.0, 606.0], [986.0, 606.0]],
        8.0,
        "#8b6a3c",
    );
    page.polyline(
        "cable.2",
        "电缆桥架 2",
        &[[100.0, 666.0], [986.0, 666.0]],
        6.0,
        "#5077a8",
    );
    page.text(
        "host.label",
        "监控主机标签",
        rect(760.0, 278.0, 100.0, 80.0),
        "EF-01\n32 回路\n无告警",
        9.5,
        RED,
        TextAlign::Center,
    );
    page.text(
        "cable.label",
        "电缆夹层标签",
        rect(100.0, 540.0, 300.0, 18.0),
        "温度 / 剩余电流 / 故障电弧监测",
        8.5,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "note",
        "电气火灾说明",
        rect(100.0, 690.0, 880.0, 28.0),
        "4 台低压柜 · 32 个探测回路 · 报警阈值 300 mA / 70 °C",
        9.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("电气火灾监控", "RESIDUAL CURRENT / TEMPERATURE / ALARM");
    page.rail_status("host", "监控主机", "在线 / 32 回路", GREEN, 236.0);
    page.rail_status("residual", "最大剩余电流", "42 mA / 正常", GREEN, 292.0);
    page.rail_status("temperature", "电缆最高温度", "38.6 °C / 正常", CYAN, 348.0);
    page.rail_status("alarm", "告警事件", "0 条", GREEN, 404.0);
    page.rail_gauge(_project, "risk", "电气火灾风险", "", 0.0, 100.0);
    page.rail_summary("4 × 低压配电柜\n32 × 剩余电流探测器\n探测回路与告警阈值可绑点");
}

fn cross_passage_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "tunnel.left",
        "上行区间 / UPPER TUNNEL",
        rect(78.0, 190.0, 260.0, 540.0),
        ROOM,
    );
    page.room(
        "tunnel.right",
        "下行区间 / LOWER TUNNEL",
        rect(786.0, 190.0, 240.0, 540.0),
        ROOM_ALT,
    );
    page.room(
        "passage",
        "旁通道 / CROSS PASSAGE",
        rect(338.0, 250.0, 448.0, 420.0),
        "#071827",
    );
    page.panel(
        "door.left",
        "旁通道门 A",
        rect(376.0, 320.0, 54.0, 260.0),
        "#0f4057",
        "#2c9dbe",
        4,
    );
    page.panel(
        "door.right",
        "旁通道门 B",
        rect(694.0, 320.0, 54.0, 260.0),
        "#0f4057",
        "#2c9dbe",
        4,
    );
    page.polyline(
        "passage.center",
        "旁通道中心线",
        &[[430.0, 620.0], [694.0, 620.0]],
        3.0,
        GREEN,
    );
    page.text(
        "passage.description",
        "旁通道标签",
        rect(430.0, 300.0, 264.0, 50.0),
        "CROSS PASSAGE\n防火门 · 双扇常闭 · 推杠开启",
        9.5,
        TEXT,
        TextAlign::Center,
    );
    page.panel(
        "phone",
        "区间电话",
        rect(552.0, 600.0, 80.0, 60.0),
        "#0a2232",
        FRAME_SOFT,
        4,
    );
    page.text(
        "phone.label",
        "区间电话标签",
        rect(558.0, 614.0, 68.0, 30.0),
        "PHONE\nT-01",
        8.5,
        CYAN,
        TextAlign::Center,
    );
    page.equipment(
        "door_cabinet",
        "旁通道门控制箱",
        rect(558.0, 440.0, 126.0, 120.0),
        EquipmentKind::ControlCabinet,
        "DOOR-CP",
        Vec::new(),
    );
    page.polyline(
        "door_control",
        "门磁控制总线",
        &[[558.0, 500.0], [430.0, 500.0]],
        3.0,
        CYAN,
    );
    page.polyline(
        "rail.upper",
        "上行轨道",
        &[[80.0, 616.0], [338.0, 616.0]],
        5.0,
        "#347fa2",
    );
    page.polyline(
        "rail.lower",
        "下行轨道",
        &[[786.0, 616.0], [1026.0, 616.0]],
        5.0,
        "#347fa2",
    );
    page.text(
        "left.label",
        "上行区间标签",
        rect(100.0, 240.0, 216.0, 40.0),
        "22 号线 · 上行\n往东滩方向",
        9.0,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "right.label",
        "下行区间标签",
        rect(806.0, 240.0, 200.0, 40.0),
        "22 号线 · 下行\n往裕安方向",
        9.0,
        MUTED,
        TextAlign::Left,
    );
    page.text(
        "note",
        "旁通道说明",
        rect(78.0, 700.0, 948.0, 32.0),
        "旁通道门常闭 · 区间火灾工况可远程释放 · 门磁、电话和应急照明均接入 BAS",
        9.0,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("旁通道门状态", "DOOR / PHONE / PRESSURE");
    page.rail_status("door.a", "A 侧防火门", "关闭 / 门磁正常", GREEN, 236.0);
    page.rail_status("door.b", "B 侧防火门", "关闭 / 门磁正常", GREEN, 292.0);
    page.rail_status("passage", "通道压差", "+28 Pa / 正常", CYAN, 348.0);
    page.rail_status("phone", "区间电话", "在线 / 音量正常", AMBER, 404.0);
    page.rail_gauge(
        project,
        "valve",
        "防烟阀开度",
        "bas.ahu.valve.opening",
        0.0,
        100.0,
    );
    page.rail_summary("2 樘旁通道防火门\n1 × 区间电话\n门磁、压差与电话状态可绑点");
}

fn communication_body(page: &mut PageBuilder<'_>, project: &ProjectDocument) {
    page.room(
        "room.control",
        "车站控制室 / STATION CONTROL",
        rect(78.0, 174.0, 430.0, 260.0),
        ROOM,
    );
    page.room(
        "room.rack",
        "通信设备室 / COMMUNICATION RACK",
        rect(528.0, 174.0, 498.0, 260.0),
        ROOM_ALT,
    );
    page.room(
        "room.platform",
        "站台通信 / PLATFORM COMMUNICATION",
        rect(78.0, 462.0, 620.0, 270.0),
        ROOM,
    );
    page.room(
        "room.antenna",
        "天线 / ANTENNA",
        rect(718.0, 462.0, 308.0, 270.0),
        ROOM_ALT,
    );
    for (index, label) in ["NET-01 / CORE", "NET-02 / RADIO", "NET-03 / CCTV"]
        .into_iter()
        .enumerate()
    {
        page.equipment(
            &format!("rack.{index}"),
            "核心通信机柜",
            rect(556.0 + index as f32 * 120.0, 238.0, 82.0, 150.0),
            EquipmentKind::ControlCabinet,
            label,
            Vec::new(),
        );
    }
    page.panel(
        "operator",
        "行车调度台",
        rect(116.0, 248.0, 300.0, 112.0),
        "#0a2232",
        FRAME_SOFT,
        4,
    );
    page.text(
        "operator.label",
        "调度台标签",
        rect(130.0, 266.0, 272.0, 76.0),
        "OCC 调度 / 车站 ATS\n列车运行图 · 通信状态\nLTE-M 集群 · CCTV",
        9.5,
        TEXT,
        TextAlign::Left,
    );
    page.polyline(
        "backbone",
        "通信骨干环网",
        &[
            [160.0, 432.0],
            [160.0, 420.0],
            [896.0, 420.0],
            [896.0, 238.0],
        ],
        6.0,
        "#78e0ff",
    );
    page.polyline(
        "fiber.platform",
        "站台光纤",
        &[[160.0, 420.0], [160.0, 560.0], [660.0, 560.0]],
        5.0,
        "#2a91b3",
    );
    page.polyline(
        "radio",
        "无线覆盖",
        &[
            [790.0, 500.0],
            [790.0, 590.0],
            [900.0, 590.0],
            [900.0, 500.0],
        ],
        4.0,
        "#78e0ff",
    );
    page.polyline(
        "antenna.line",
        "天线馈线",
        &[[876.0, 700.0], [876.0, 592.0]],
        4.0,
        "#78e0ff",
    );
    page.text(
        "antenna.label",
        "天线标签",
        rect(744.0, 654.0, 256.0, 54.0),
        "LTE-M 室内分布\n天线 12 副 · 覆盖 100%",
        9.0,
        CYAN,
        TextAlign::Center,
    );
    page.text(
        "note",
        "通信说明",
        rect(96.0, 590.0, 560.0, 84.0),
        "传输 / 无线 / 视频监控 / 广播 / 时钟\n通信骨干环网双路由，设备与链路均可编辑",
        9.5,
        TEXT,
        TextAlign::Left,
    );

    page.rail_header("通信信号状态", "BACKBONE / RADIO / SIGNAL");
    page.rail_status("backbone", "通信骨干", "双环网 / 正常", GREEN, 236.0);
    page.rail_status("radio", "LTE-M 无线", "24 / 24 基站在线", CYAN, 292.0);
    page.rail_status("cctv", "视频监控", "128 / 128 在线", GREEN, 348.0);
    page.rail_status("signal", "信号 ATS", "通信正常 / 自动", AMBER, 404.0);
    page.rail_gauge(project, "link", "骨干链路负载", "", 0.0, 100.0);
    page.rail_summary("3 × 核心通信机柜\n24 × 无线基站\n链路与设备状态可绑定点位");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bas_demo, validate_project};
    use std::collections::HashSet;

    #[test]
    fn station_page_set_has_eighteen_navigable_disciplines() {
        let project = bas_demo();
        let screens = station_screen_pairs(&project);
        assert_eq!(screens.len(), STATION_PAGE_COUNT * 2);

        let ids = screens
            .iter()
            .map(|screen| screen.id().to_string())
            .collect::<HashSet<_>>();
        assert_eq!(ids.len(), STATION_PAGE_COUNT * 2);
        assert!(!ids.contains("screen.station_overview"));

        for index in 0..STATION_PAGE_COUNT {
            let Screen::TwoD { id, nodes, .. } = &screens[index * 2] else {
                panic!("station page must be 2D");
            };
            assert_eq!(id, STATION_PAGE_IDS[index]);
            assert!(nodes.len() <= 200, "page {id} has too many nodes");
            assert!(
                nodes
                    .iter()
                    .any(|node| matches!(node.widget, Widget2D::Backdrop { .. }))
            );
            assert!(
                nodes
                    .iter()
                    .any(|node| matches!(node.widget, Widget2D::EquipmentSymbol { .. })),
                "page {id} must contain a selectable equipment symbol"
            );
            assert!(
                nodes
                    .iter()
                    .any(|node| matches!(node.widget, Widget2D::Pipe { .. })),
                "page {id} must contain an editable pipe"
            );

            let targets = nodes
                .iter()
                .filter_map(|node| match &node.widget {
                    Widget2D::Button {
                        action: ButtonAction::Navigate { screen_id },
                        ..
                    } => Some(screen_id.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(targets.len(), STATION_PAGE_COUNT + 1);
            assert!(targets.iter().all(|target| ids.contains(*target)));
            assert!(targets.contains(&station_3d_page_id(id).unwrap().as_str()));

            let Screen::ThreeD {
                id: three_d_id,
                nodes: three_d_nodes,
                ..
            } = &screens[index * 2 + 1]
            else {
                panic!("station page must have a paired 3D scene");
            };
            assert_eq!(three_d_id, &station_3d_page_id(id).unwrap());
            assert!(
                (4..=8).contains(&three_d_nodes.len()),
                "3D page {three_d_id} should contain 4-8 devices"
            );
            assert!(three_d_nodes.iter().all(|node| node.visible));
        }

        let mut project = project;
        project.screens.extend(screens);
        validate_project(&project).expect("generated station pages must validate");
    }

    #[test]
    fn station_pair_ids_round_trip() {
        for page_id in STATION_PAGE_IDS {
            let three_d_id = station_3d_page_id(page_id).expect("2D page has a 3D pair");
            assert_eq!(station_2d_page_id(&three_d_id), Some(page_id));
            assert!(station_3d_page_id(&three_d_id).is_none());
            assert!(station_2d_page_id(page_id).is_none());
        }
        assert!(station_3d_page_id("screen.bas_2d").is_none());
    }

    #[test]
    fn station_demo_is_the_station_default_with_legacy_screens_retained() {
        let project = station_demo();
        validate_project(&project).expect("station demo must validate");
        assert_eq!(project.startup_screen, FIRST_STATION_PAGE_ID);
        assert_eq!(project.screens.len(), STATION_PAGE_COUNT * 2 + 2);
        assert_eq!(
            project
                .screens
                .iter()
                .filter(|screen| screen.is_two_d() && STATION_PAGE_IDS.contains(&screen.id()))
                .count(),
            STATION_PAGE_COUNT
        );
        assert_eq!(
            project
                .screens
                .iter()
                .filter(|screen| !screen.is_two_d())
                .count(),
            STATION_PAGE_COUNT + 1
        );
        assert!(project.screen("screen.bas_2d").is_some());
        assert!(project.screen("screen.bas_3d").is_some());

        for page_id in STATION_PAGE_IDS {
            let Some(Screen::ThreeD { nodes, .. }) =
                project.screen(&station_3d_page_id(page_id).unwrap())
            else {
                panic!("missing 3D page for {page_id}");
            };
            assert!(nodes.len() >= 4);
        }
    }

    #[test]
    fn station_pages_use_multiple_vector_backdrop_styles() {
        let project = bas_demo();
        let mut styles = Vec::new();
        for screen in station_screens(&project) {
            let Screen::TwoD { nodes, .. } = screen else {
                continue;
            };
            for node in nodes {
                if let Widget2D::Backdrop { style } = node.widget {
                    if !styles.contains(&style) {
                        styles.push(style);
                    }
                }
            }
        }
        assert!(styles.len() >= 4);
    }
}
