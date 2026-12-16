use crate::{
    BackdropStyle, BarDirection, Binding, BindingMapping, BindingTarget, ButtonAction, DeviceModel,
    DeviceNode, EquipmentKind, HexColor, ProjectDocument, Rect, Screen, SimulatorKind,
    TagDefinition, TagValue, TagValueType, TextAlign, UiNode, Widget2D,
};

pub const STATION_PAGE_COUNT: usize = 21;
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
    "screen.station.fas",
    "screen.station.ibp",
    "screen.station.afc",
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
    SmokeDetector,
    ManualCallPoint,
    FireHydrant,
    Turnstile,
    AirCurtain,
    PrecisionAc,
    WaterTank,
    Transformer,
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

mod builder;
mod pages_hvac;
mod pages_power;
mod pages_safety;
mod pages_station;
mod specs;

use builder::*;
use pages_hvac::*;
use pages_power::*;
use pages_safety::*;
use pages_station::*;
use specs::*;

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

/// 站级画面集自带的点位：火灾自动报警、IBP 后备盘和 AFC 售检票。
///
/// 页面模板按这些 ID 绑定；工程里缺少某个点位时对应绑定留空，不会报错。
pub fn station_tags() -> Vec<TagDefinition> {
    #[allow(clippy::too_many_arguments)]
    fn tag(
        id: &str,
        name: &str,
        value_type: TagValueType,
        unit: &str,
        min: Option<f32>,
        max: Option<f32>,
        precision: u8,
        initial: TagValue,
        writable: bool,
        simulator: SimulatorKind,
    ) -> TagDefinition {
        TagDefinition {
            id: id.into(),
            name: name.into(),
            value_type,
            unit: unit.into(),
            min,
            max,
            precision,
            initial,
            writable,
            simulator,
        }
    }

    fn flag(id: &str, name: &str, initial: bool, writable: bool) -> TagDefinition {
        tag(
            id,
            name,
            TagValueType::Bool,
            "",
            None,
            None,
            0,
            TagValue::Bool(initial),
            writable,
            if writable {
                SimulatorKind::Manual
            } else {
                SimulatorKind::Constant
            },
        )
    }

    vec![
        // 火灾自动报警。
        flag("fas.fire_alarm", "火警", false, false),
        flag("fas.detector.hall", "站厅烟感报警", false, false),
        flag("fas.detector.platform", "站台烟感报警", false, false),
        flag("fas.mcp.hall", "站厅手报报警", false, false),
        flag("fas.mcp.platform", "站台手报报警", false, false),
        tag(
            "fas.hydrant.pressure",
            "消火栓压力",
            TagValueType::Number,
            "MPa",
            Some(0.0),
            Some(1.0),
            2,
            TagValue::Number(0.32),
            false,
            SimulatorKind::Sine,
        ),
        flag("fas.pump.run", "消防泵运行", false, true),
        flag("fas.linkage.active", "消防联动投入", false, false),
        // IBP 综合后备盘：按钮命令点，运行态可写。
        flag("ibp.emergency_stop", "紧急停车", false, true),
        flag("ibp.train_hold", "扣车", false, true),
        flag("ibp.power_cut", "接触网断电", false, true),
        flag("ibp.tunnel_vent", "隧道通风", false, true),
        flag("ibp.smoke_exhaust", "车站排烟", false, true),
        flag("ibp.psd_open", "屏蔽门开启", false, true),
        flag("ibp.gate_release", "闸机释放", false, true),
        flag("ibp.pa_start", "应急广播", false, true),
        flag("ibp.lighting_force", "照明强启", false, true),
        flag("ibp.lift_down", "电梯迫降", false, true),
        flag("ibp.shutter_down", "卷帘降落", false, true),
        flag("ibp.fire_linkage", "消防联动", false, true),
        tag(
            "ibp.power.capacity",
            "后备电源容量",
            TagValueType::Number,
            "%",
            Some(0.0),
            Some(100.0),
            0,
            TagValue::Number(96.0),
            false,
            SimulatorKind::Constant,
        ),
        // AFC 自动售检票。
        flag("afc.gate.in.open", "进站闸机开放", true, true),
        flag("afc.gate.out.open", "出站闸机开放", true, true),
        tag(
            "afc.flow.in",
            "进站客流",
            TagValueType::Number,
            "人/min",
            Some(0.0),
            Some(120.0),
            0,
            TagValue::Number(46.0),
            false,
            SimulatorKind::RandomWalk,
        ),
        tag(
            "afc.flow.out",
            "出站客流",
            TagValueType::Number,
            "人/min",
            Some(0.0),
            Some(120.0),
            0,
            TagValue::Number(38.0),
            false,
            SimulatorKind::RandomWalk,
        ),
        tag(
            "afc.tvm.online",
            "TVM 在线数",
            TagValueType::Number,
            "台",
            Some(0.0),
            Some(4.0),
            0,
            TagValue::Number(4.0),
            false,
            SimulatorKind::Constant,
        ),
        flag("afc.sc.online", "车站计算机在线", true, false),
    ]
}

pub fn station_demo() -> ProjectDocument {
    let mut project = crate::demo::bas_demo();
    for tag in station_tags() {
        if project.tag(&tag.id).is_none() {
            project.tags.push(tag);
        }
    }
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
        rect(38.0, 786.0, 1524.0, 86.0),
        "#071a27",
        FRAME_SOFT,
        6,
    );
    page.text(
        "nav.position",
        "当前页面序号",
        rect(52.0, 796.0, 96.0, 20.0),
        &format!("画面 {:02} / {:02}", index + 1, STATION_PAGE_COUNT),
        10.0,
        spec.accent,
        TextAlign::Left,
    );
    page.text(
        "nav.label",
        "专业索引标题",
        rect(52.0, 822.0, 96.0, 18.0),
        &format!("{STATION_PAGE_COUNT} 专业直达"),
        8.0,
        MUTED,
        TextAlign::Left,
    );
    // 两行排布：专业数超过一行容量时按钮仍保持可读的宽度。
    let gap = 4.0;
    let row_pitch = 38.0;
    let start = 150.0;
    let first_row_y = 792.0;
    let per_row = STATION_PAGE_COUNT.div_ceil(2);
    let button_width = ((1552.0 - start) - gap * (per_row as f32 - 1.0)) / per_row as f32;
    let button_width = button_width.floor();
    let slot = |target_index: usize| {
        let row = target_index / per_row;
        let column = target_index % per_row;
        (
            start + column as f32 * (button_width + gap),
            first_row_y + row as f32 * row_pitch,
        )
    };
    for (target_index, target) in PAGES.iter().enumerate() {
        let (x, y) = slot(target_index);
        page.button(
            &format!("nav.{target_index}"),
            target.short,
            ButtonAction::Navigate {
                screen_id: target.id.into(),
            },
            rect(x, y, button_width, 32.0),
        );
    }
    let (current_x, current_y) = slot(index);
    page.panel(
        "nav.current",
        "当前画面标记",
        rect(current_x, current_y + 34.0, button_width, 2.0),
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
        18 => fas_body(page, project),
        19 => ibp_body(page, project),
        20 => afc_body(page, project),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bas_demo, validate_project};
    use std::collections::HashSet;

    #[test]
    fn station_page_set_has_twenty_one_navigable_disciplines() {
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

    #[test]
    fn fire_ibp_and_afc_pages_carry_their_devices_and_commands() {
        let project = station_demo();
        let two_d = |page_id: &str| match project.screen(page_id) {
            Some(Screen::TwoD { nodes, .. }) => nodes,
            _ => panic!("missing 2D page {page_id}"),
        };
        let three_d = |page_id: &str| match project.screen(page_id) {
            Some(Screen::ThreeD { nodes, .. }) => nodes,
            _ => panic!("missing 3D page {page_id}"),
        };

        let fas = two_d("screen.station.fas");
        for kind in [
            EquipmentKind::SmokeDetector,
            EquipmentKind::ManualCallPoint,
            EquipmentKind::FireHydrant,
        ] {
            assert!(
                fas.iter().any(|node| matches!(
                    &node.widget,
                    Widget2D::EquipmentSymbol { equipment, .. } if *equipment == kind
                )),
                "FAS page must contain {kind:?}"
            );
        }

        let ibp = two_d("screen.station.ibp");
        let commands = ibp
            .iter()
            .filter(|node| node.id.starts_with("station.ibp.module."))
            .filter(|node| {
                matches!(
                    &node.widget,
                    Widget2D::Button {
                        action: ButtonAction::ToggleTag { tag_id },
                        ..
                    } if tag_id.starts_with("ibp.")
                )
            })
            .count();
        assert_eq!(commands, 12, "IBP 盘面应有 12 个后备命令按钮");

        let afc = two_d("screen.station.afc");
        let gates = afc
            .iter()
            .filter(|node| {
                matches!(
                    &node.widget,
                    Widget2D::EquipmentSymbol {
                        equipment: EquipmentKind::Turnstile,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(gates, 8, "AFC 页面应有 8 台闸机");

        let fas_3d = three_d("screen.station.fas.3d");
        assert!(
            fas_3d
                .iter()
                .any(|node| matches!(node.model, DeviceModel::SmokeDetector { .. }))
        );
        assert!(
            fas_3d
                .iter()
                .any(|node| matches!(node.model, DeviceModel::ManualCallPoint { .. }))
        );
        assert!(
            fas_3d
                .iter()
                .any(|node| matches!(node.model, DeviceModel::FireHydrant { .. }))
        );
        let afc_3d = three_d("screen.station.afc.3d");
        assert_eq!(
            afc_3d
                .iter()
                .filter(|node| matches!(node.model, DeviceModel::Turnstile { .. }))
                .count(),
            4
        );
    }
}
