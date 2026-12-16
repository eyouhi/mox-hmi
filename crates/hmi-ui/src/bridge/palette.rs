use super::*;

pub fn add_palette_node(kind: &str) -> Result<String, String> {
    let project = project();
    let Some(screen) = active_screen_snapshot() else {
        return Err("请先选择画面".to_string());
    };
    match screen {
        Screen::TwoD { id, nodes, .. } => add_2d_palette_node(&project, &id, &nodes, kind),
        Screen::ThreeD { id, nodes, .. } => add_3d_palette_node(&project, &id, &nodes, kind),
    }
}

fn add_2d_palette_node(
    project: &ProjectDocument,
    screen_id: &str,
    nodes: &[UiNode],
    kind: &str,
) -> Result<String, String> {
    let (width, height, display_name) = match kind {
        "panel" => (420.0, 260.0, "新面板"),
        "label" => (260.0, 48.0, "新文本"),
        "value-card" => (240.0, 112.0, "新数值卡"),
        "status-lamp" => (230.0, 72.0, "新状态灯"),
        "bar-gauge" => (260.0, 96.0, "新仪表条"),
        "button" => (240.0, 72.0, "新按钮"),
        "page-link" => (220.0, 56.0, "页面跳转"),
        "pipe" => (260.0, 24.0, "新管线"),
        "pump" => (160.0, 120.0, "水泵"),
        "ahu" => (260.0, 180.0, "AHU"),
        "chiller" => (250.0, 160.0, "冷水机组"),
        "cooling-tower" => (170.0, 210.0, "冷却塔"),
        "heat-exchanger" => (220.0, 140.0, "板式换热器"),
        "control-cabinet" => (120.0, 190.0, "控制柜"),
        "smoke-detector" => (96.0, 80.0, "烟感探测器"),
        "manual-call-point" => (88.0, 88.0, "手动报警按钮"),
        "fire-hydrant" => (100.0, 130.0, "消火栓"),
        "valve" => (90.0, 80.0, "阀门"),
        "turnstile" => (150.0, 96.0, "闸机"),
        "air-curtain" => (280.0, 126.0, "风幕机"),
        "precision-ac" => (186.0, 244.0, "精密空调"),
        "water-tank" => (260.0, 178.0, "不锈钢水箱"),
        "transformer" => (230.0, 212.0, "干式变压器"),
        _ => (180.0, 120.0, "新设备"),
    };
    let placement = next_2d_placement(nodes, view_center_2d(), width, height);

    let widget = match kind {
        "panel" => Widget2D::Panel {
            fill: HexColor("#101e27".to_string()),
            stroke: HexColor("#2a4b58".to_string()),
            stroke_width: 1.0,
        },
        "label" => Widget2D::Label {
            text: "新文本".to_string(),
            font_size: 24.0,
            color: HexColor("#e8f2f4".to_string()),
            align: TextAlign::Left,
        },
        "value-card" => Widget2D::ValueCard {
            label: "新数值卡".to_string(),
        },
        "status-lamp" => Widget2D::StatusLamp {
            label: "新状态灯".to_string(),
        },
        "bar-gauge" => Widget2D::BarGauge {
            min: 0.0,
            max: 100.0,
            direction: BarDirection::Horizontal,
        },
        "button" => {
            let Some(tag) = project
                .tags
                .iter()
                .find(|tag| tag.writable && tag.value_type == TagValueType::Bool)
            else {
                return Err("请先创建一个可写 Bool Tag 再添加按钮".to_string());
            };
            Widget2D::Button {
                label: "新按钮".to_string(),
                action: ButtonAction::ToggleTag {
                    tag_id: tag.id.clone(),
                },
            }
        }
        "page-link" => {
            let Some(target) = project
                .screens
                .iter()
                .find(|screen| screen.id() != screen_id)
            else {
                return Err("请先新建另一个画面，再添加页面跳转".to_string());
            };
            Widget2D::Button {
                label: format!("打开 · {}", target.name()),
                action: ButtonAction::Navigate {
                    screen_id: target.id().to_string(),
                },
            }
        }
        "pipe" => Widget2D::Pipe {
            points: vec![[0.0, height * 0.5], [width, height * 0.5]],
            thickness: 8.0,
            color: HexColor("#2d6d77".to_string()),
        },
        "pump" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::Pump,
            label: "P-01".to_string(),
        },
        "ahu" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::Ahu,
            label: "AHU-01".to_string(),
        },
        "chiller" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::Chiller,
            label: "CH-01".to_string(),
        },
        "cooling-tower" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::CoolingTower,
            label: "CT-01".to_string(),
        },
        "heat-exchanger" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::HeatExchanger,
            label: "HX-01".to_string(),
        },
        "control-cabinet" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::ControlCabinet,
            label: "CP-01".to_string(),
        },
        "smoke-detector" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::SmokeDetector,
            label: "SD-01".to_string(),
        },
        "manual-call-point" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::ManualCallPoint,
            label: "MCP-01".to_string(),
        },
        "fire-hydrant" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::FireHydrant,
            label: "FH-01".to_string(),
        },
        "valve" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::Valve,
            label: "V-01".to_string(),
        },
        "turnstile" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::Turnstile,
            label: "AGM-01".to_string(),
        },
        "air-curtain" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::AirCurtain,
            label: "AC-01".to_string(),
        },
        "precision-ac" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::PrecisionAc,
            label: "PAC-01".to_string(),
        },
        "water-tank" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::WaterTank,
            label: "WT-01".to_string(),
        },
        "transformer" => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::Transformer,
            label: "TR-01".to_string(),
        },
        _ => Widget2D::EquipmentSymbol {
            equipment: EquipmentKind::Fan,
            label: "新设备".to_string(),
        },
    };
    let id = next_palette_node_id(project, kind);
    let z = nodes.iter().map(|node| node.z).max().unwrap_or(0) + 1;
    let node = UiNode {
        id: id.clone(),
        name: display_name.into(),
        rect: placement,
        rotation_deg: 0.0,
        z,
        visible: true,
        locked: false,
        widget,
        bindings: Vec::new(),
    };
    execute(EditorCommand::Add2dNode {
        screen_id: screen_id.to_string(),
        node,
    })
    .map_err(|error| error.to_string())?;
    select_node(Some(id.clone()));
    Ok(id)
}

fn add_3d_palette_node(
    project: &ProjectDocument,
    screen_id: &str,
    nodes: &[DeviceNode],
    kind: &str,
) -> Result<String, String> {
    let (display_name, y, model) = match kind {
        "ahu" => (
            "AHU-新增",
            1.4,
            DeviceModel::Ahu {
                size: [4.0, 2.8, 2.2],
                color: HexColor("#2c6077".to_string()),
            },
        ),
        "fan" => (
            "风机-新增",
            1.0,
            DeviceModel::Fan {
                size: [1.8, 1.8, 1.8],
                color: HexColor("#3e7080".to_string()),
            },
        ),
        "pump" => (
            "水泵-新增",
            0.55,
            DeviceModel::Pump {
                size: [1.4, 1.1, 1.4],
                color: HexColor("#376c7d".to_string()),
            },
        ),
        "duct" => (
            "风管-新增",
            2.0,
            DeviceModel::Duct {
                length: 3.0,
                diameter: 0.55,
                color: HexColor("#315c70".to_string()),
            },
        ),
        "pipe-3d" => (
            "水管-新增",
            0.5,
            DeviceModel::Pipe {
                length: 3.0,
                diameter: 0.18,
                color: HexColor("#367785".to_string()),
            },
        ),
        "chiller" => (
            "冷水机组-新增",
            1.0,
            DeviceModel::Chiller {
                size: [3.2, 2.0, 2.2],
                color: HexColor("#315d7a".to_string()),
            },
        ),
        "cooling-tower" => (
            "冷却塔-新增",
            1.6,
            DeviceModel::CoolingTower {
                size: [2.2, 3.2, 2.2],
                color: HexColor("#356977".to_string()),
            },
        ),
        "heat-exchanger" => (
            "板式换热器-新增",
            0.8,
            DeviceModel::HeatExchanger {
                size: [2.4, 1.6, 1.2],
                color: HexColor("#3c6a7c".to_string()),
            },
        ),
        "control-cabinet" => (
            "控制柜-新增",
            1.0,
            DeviceModel::ControlCabinet {
                size: [1.4, 2.0, 0.9],
                color: HexColor("#3b5f73".to_string()),
            },
        ),
        "smoke-detector" => (
            "烟感-新增",
            3.0,
            DeviceModel::SmokeDetector {
                size: 0.34,
                color: HexColor("#c8d2d4".to_string()),
            },
        ),
        "manual-call-point" => (
            "手报-新增",
            1.4,
            DeviceModel::ManualCallPoint {
                size: 0.28,
                color: HexColor("#b8322c".to_string()),
            },
        ),
        "fire-hydrant" => (
            "消火栓-新增",
            0.8,
            DeviceModel::FireHydrant {
                size: [0.8, 1.6, 0.26],
                color: HexColor("#a8322c".to_string()),
            },
        ),
        "turnstile" => (
            "闸机-新增",
            0.5,
            DeviceModel::Turnstile {
                size: [1.6, 1.0, 1.0],
                color: HexColor("#486a7a".to_string()),
            },
        ),
        "air-curtain" => (
            "风幕机-新增",
            2.8,
            DeviceModel::AirCurtain {
                size: [3.2, 0.42, 0.48],
                color: HexColor("#356e82".to_string()),
            },
        ),
        "precision-ac" => (
            "精密空调-新增",
            1.25,
            DeviceModel::PrecisionAc {
                size: [1.4, 2.4, 0.85],
                color: HexColor("#3d6f86".to_string()),
            },
        ),
        "water-tank" => (
            "水箱-新增",
            1.0,
            DeviceModel::WaterTank {
                size: [3.0, 1.8, 1.5],
                color: HexColor("#8da6b4".to_string()),
            },
        ),
        "transformer" => (
            "变压器-新增",
            1.15,
            DeviceModel::Transformer {
                size: [2.6, 2.2, 1.6],
                color: HexColor("#4a6480".to_string()),
            },
        ),
        _ => (
            "阀门-新增",
            1.0,
            DeviceModel::Valve {
                size: 0.7,
                color: HexColor("#48788a".to_string()),
            },
        ),
    };
    let id = next_palette_node_id(project, kind);
    let focus = view_focus_3d();
    let radius = device_footprint_radius(&model, [1.0, 1.0, 1.0]);
    let node = DeviceNode {
        id: id.clone(),
        name: display_name.into(),
        position: next_3d_position(nodes, focus, y, radius),
        rotation_deg: [0.0, 0.0, 0.0],
        scale: [1.0, 1.0, 1.0],
        visible: true,
        locked: false,
        label: Some(display_name.into()),
        model,
        bindings: Vec::new(),
    };
    execute(EditorCommand::Add3dNode {
        screen_id: screen_id.to_string(),
        node,
    })
    .map_err(|error| error.to_string())?;
    select_node(Some(id.clone()));
    Ok(id)
}

const CANVAS_WIDTH: f32 = 1600.0;
const CANVAS_HEIGHT: f32 = 900.0;
const CANVAS_GAP: f32 = 8.0;

pub(super) fn next_2d_placement(
    nodes: &[UiNode],
    center: [f32; 2],
    width: f32,
    height: f32,
) -> Rect {
    let max_x = (CANVAS_WIDTH - width).max(0.0);
    let max_y = (CANVAS_HEIGHT - height).max(0.0);
    let start_x = (center[0] - width * 0.5).clamp(0.0, max_x);
    let start_y = (center[1] - height * 0.5).clamp(0.0, max_y);
    // 半径按 28·√step 增长：1200 步约 970 px，足以覆盖整张画布（对角线一半约 918 px）。
    // 只搜中心附近时，节点密集的页面找不到空位，会把新图元放回中心并压住已有节点。
    for step in 0..=1_200 {
        let angle = step as f32 * 2.399_963_2;
        let radius = if step == 0 {
            0.0
        } else {
            28.0 * (step as f32).sqrt()
        };
        let candidate = Rect {
            x: (start_x + radius * angle.cos()).clamp(0.0, max_x),
            y: (start_y + radius * angle.sin()).clamp(0.0, max_y),
            width,
            height,
        };
        if !overlaps_nodes_2d(candidate, nodes) {
            return candidate;
        }
    }
    Rect {
        x: start_x,
        y: start_y,
        width,
        height,
    }
}

/// 铺满画布的背景节点不算障碍物：画布内的任何候选位置都会与它重叠，
/// 摆放算法会因此找不到空位，把每个新图元都放回画面中心。
fn covers_canvas(node: &UiNode) -> bool {
    node.rect.x <= 0.0
        && node.rect.y <= 0.0
        && node.rect.right() >= CANVAS_WIDTH
        && node.rect.bottom() >= CANVAS_HEIGHT
}

pub(super) fn overlaps_nodes_2d(candidate: Rect, nodes: &[UiNode]) -> bool {
    nodes.iter().any(|node| {
        if !node.visible || covers_canvas(node) {
            return false;
        }
        let other = node.rect;
        candidate.x < other.right() + CANVAS_GAP
            && candidate.right() + CANVAS_GAP > other.x
            && candidate.y < other.bottom() + CANVAS_GAP
            && candidate.bottom() + CANVAS_GAP > other.y
    })
}

const ROOM_HALF_EXTENT: f32 = 14.0;
pub(super) const PLACEMENT_GAP: f32 = 0.45;

pub(super) fn next_3d_position(
    nodes: &[DeviceNode],
    focus: [f32; 3],
    y: f32,
    new_radius: f32,
) -> [f32; 3] {
    let step_size = (new_radius + PLACEMENT_GAP).max(0.6);
    for step in 0..=160 {
        let angle = step as f32 * 2.399_963_2;
        let radius = if step == 0 {
            0.0
        } else {
            step_size * (step as f32).sqrt()
        };
        let candidate = [
            (focus[0] + radius * angle.cos()).clamp(-ROOM_HALF_EXTENT, ROOM_HALF_EXTENT),
            y,
            (focus[2] + radius * angle.sin()).clamp(-ROOM_HALF_EXTENT, ROOM_HALF_EXTENT),
        ];
        let occupied = nodes.iter().any(|node| {
            if !node.visible {
                return false;
            }
            let dx = node.position[0] - candidate[0];
            let dz = node.position[2] - candidate[2];
            let clearance =
                new_radius + device_footprint_radius(&node.model, node.scale) + PLACEMENT_GAP;
            dx * dx + dz * dz < clearance * clearance
        });
        if !occupied {
            return candidate;
        }
    }
    [focus[0], y, focus[2]]
}

pub(super) fn device_footprint_radius(model: &DeviceModel, scale: [f32; 3]) -> f32 {
    let sx = scale[0].abs().max(0.01);
    let sy = scale[1].abs().max(0.01);
    let sz = scale[2].abs().max(0.01);
    let (width, depth) = match model {
        DeviceModel::Ahu { size, .. }
        | DeviceModel::Fan { size, .. }
        | DeviceModel::Pump { size, .. }
        | DeviceModel::Chiller { size, .. }
        | DeviceModel::CoolingTower { size, .. }
        | DeviceModel::HeatExchanger { size, .. }
        | DeviceModel::ControlCabinet { size, .. }
        | DeviceModel::FireHydrant { size, .. }
        | DeviceModel::Turnstile { size, .. }
        | DeviceModel::AirCurtain { size, .. }
        | DeviceModel::PrecisionAc { size, .. }
        | DeviceModel::WaterTank { size, .. }
        | DeviceModel::Transformer { size, .. } => (size[0].abs() * sx, size[2].abs() * sz),
        DeviceModel::Duct {
            length, diameter, ..
        }
        | DeviceModel::Pipe {
            length, diameter, ..
        } => (length.abs() * sx, diameter.abs() * sy.max(sz)),
        DeviceModel::Valve { size, .. }
        | DeviceModel::SmokeDetector { size, .. }
        | DeviceModel::ManualCallPoint { size, .. } => (size.abs() * sx, size.abs() * sz),
        DeviceModel::Glb { .. } => (2.4 * sx, 2.4 * sz),
    };
    0.5 * (width * width + depth * depth).sqrt().max(0.15)
}

pub(super) fn next_palette_node_id(project: &ProjectDocument, prefix: &str) -> String {
    let used = all_node_ids(project);
    for index in 1..=10_000 {
        let candidate = format!("node.{prefix}.{index}");
        if !used.contains(&candidate) {
            return candidate;
        }
    }
    format!("node.{prefix}.{}", now_ms() as u64)
}
