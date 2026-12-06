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

mod builder;
mod pages_hvac;
mod pages_power;
mod pages_station;
mod specs;

use builder::*;
use pages_hvac::*;
use pages_power::*;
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
