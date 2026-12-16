use super::common::{format_number, sanitize_test_id, target_label};
use crate::bridge;
use dioxus::prelude::*;
use hmi_core::{
    Binding, ButtonAction, DeviceModel, EquipmentKind, Screen, TagDefinition, TagSnapshot,
    TagValue, TagValueType, Widget2D, format_tag_value,
};

/// 选中节点在运行态需要的派生数据。
struct RuntimeNode {
    name: String,
    label: Option<String>,
    bindings: Vec<Binding>,
    action_tag: Option<String>,
    kind: &'static str,
    glyph: DeviceGlyph,
}

/// 设备详情需要的全部工程派生数据，4 Hz 刷新时不再重算。
struct DeviceDetailsView {
    kind: &'static str,
    glyph: DeviceGlyph,
    name: String,
    label: Option<String>,
    action_tag: Option<String>,
    rows: Vec<(Binding, Option<TagDefinition>)>,
}

/// 数值 Tag 的量程条：填充宽度与两端刻度。
struct RangeBar {
    fill: String,
    min: String,
    max: String,
}

/// 详情卡左上角的设备图形，按节点类型选取。
#[derive(Clone, Copy, PartialEq, Eq)]
enum DeviceGlyph {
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
    Glb,
    Panel,
    Label,
    ValueCard,
    StatusLamp,
    BarGauge,
    Button,
    Backdrop,
}

#[component]
pub fn DeviceDetails() -> Element {
    let _ = bridge::TAG_REVISION();
    let _ = bridge::SELECTED_NODE();
    let Some(selected) = bridge::selected_node() else {
        return rsx! {};
    };
    // 4 Hz 刷新只需要 Tag 快照；节点与 Tag 定义通过借用读取，不再深拷贝整个工程。
    let Some(view) = bridge::with_project(|project| {
        let node = runtime_node(project, &selected)?;
        let rows = node
            .bindings
            .into_iter()
            .map(|binding| {
                let tag = project.tag(&binding.tag_id).cloned();
                (binding, tag)
            })
            .collect();
        Some(DeviceDetailsView {
            kind: node.kind,
            glyph: node.glyph,
            name: node.name,
            label: node.label,
            action_tag: node.action_tag,
            rows,
        })
    })
    .flatten() else {
        return rsx! {};
    };
    let DeviceDetailsView {
        kind,
        glyph,
        name,
        label,
        action_tag,
        rows,
    } = view;
    let snapshot = bridge::tag_snapshot();
    let mut tag_ids: Vec<&str> = rows
        .iter()
        .map(|(binding, _)| binding.tag_id.as_str())
        .collect();
    if let Some(tag) = action_tag.as_deref() {
        tag_ids.push(tag);
    }
    let status = runtime_status(&snapshot, &tag_ids);
    let shell_class = match &status {
        Some((_, class)) => format!("device-details {class}"),
        None => "device-details".to_string(),
    };
    let row_count = rows.len();

    rsx! {
        div { class: "{shell_class}", "data-testid": "device-details",
            div { class: "device-details-head",
                div { class: "device-glyph", aria_hidden: "true", {glyph_icon(glyph)} }
                div { class: "device-head-copy",
                    div { class: "eyebrow", "{kind}" }
                    h2 { class: "device-title", "data-testid": "device-details-title", "{name}" }
                    if let Some(label) = label {
                        div { class: "device-label-text", "{label}" }
                    }
                }
                button {
                    class: "icon-button",
                    "data-testid": "device-details-close",
                    aria_label: "关闭设备详情",
                    onclick: move |_| bridge::select_node(None),
                    "×"
                }
            }
            if let Some((text, class)) = status {
                div { class: "device-status-bar {class}",
                    div {
                        class: "device-status {class}",
                        "data-testid": "device-details-status",
                        span { class: "status-dot", aria_hidden: "true" }
                        "{text}"
                    }
                    span { class: "device-status-note", "实时 · 4 Hz" }
                }
            }
            div { class: "device-section-head",
                span { class: "device-section-title", "绑定数据" }
                span { class: "device-section-count", "{row_count} 项" }
            }
            ul { class: "device-binding-list",
                if rows.is_empty() {
                    li { class: "empty-copy", "此设备未配置 Tag 绑定" }
                }
                for (binding, tag) in rows {
                    {
                        let tag = tag.as_ref();
                        let value = snapshot.get(&binding.tag_id);
                        let (body, unit) = match (value, tag) {
                            (Some(value), Some(tag)) => {
                                (format_tag_value(value, tag.precision, ""), tag.unit.clone())
                            }
                            (Some(value), None) => (value.display_text(), String::new()),
                            (None, _) => ("—".to_string(), String::new()),
                        };
                        let display_name = tag
                            .map(|tag| tag.name.clone())
                            .unwrap_or_else(|| binding.tag_id.clone());
                        let type_chip = tag.map(|tag| match tag.value_type {
                            TagValueType::Number => "数值",
                            TagValueType::Bool => "布尔",
                            TagValueType::Enum => "枚举",
                        });
                        let state = value_state(value);
                        let range = tag.and_then(|tag| range_bar(value, tag));
                        rsx! {
                            li { key: "{binding.tag_id}", class: "device-tag-row",
                                div { class: "device-tag-main",
                                    div { class: "device-tag-head",
                                        span { class: "device-tag-name", "{display_name}" }
                                        span {
                                            class: "device-tag-chip is-target",
                                            "{target_label(binding.target)}"
                                        }
                                        if let Some(chip) = type_chip {
                                            span { class: "device-tag-chip", "{chip}" }
                                        }
                                    }
                                    code { class: "device-tag-id", "{binding.tag_id}" }
                                }
                                div { class: "device-tag-readout",
                                    strong {
                                        class: "device-tag-value{state}",
                                        "data-testid": "device-tag-{sanitize_test_id(&binding.tag_id)}",
                                        "{body}"
                                        if !unit.is_empty() {
                                            span { class: "device-tag-unit", " {unit}" }
                                        }
                                    }
                                    if let Some(RangeBar { fill, min, max }) = range {
                                        div { class: "device-tag-range", aria_hidden: "true",
                                            div { class: "device-tag-range-track",
                                                div { class: "device-tag-range-fill", style: "{fill}" }
                                            }
                                            div { class: "device-tag-range-scale",
                                                span { "{min}" }
                                                span { "{max}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "device-hint", "运行态写入不会进入工程、撤销栈或自动保存。" }
        }
    }
}

fn runtime_node(project: &hmi_core::ProjectDocument, node_id: &str) -> Option<RuntimeNode> {
    for screen in &project.screens {
        match screen {
            Screen::TwoD { nodes, .. } => {
                if let Some(node) = nodes.iter().find(|node| node.id == node_id) {
                    let action_tag = match &node.widget {
                        Widget2D::Button { action, .. } => match action {
                            ButtonAction::ToggleTag { tag_id }
                            | ButtonAction::SetTag { tag_id, .. } => Some(tag_id.clone()),
                            ButtonAction::Navigate { .. } => None,
                        },
                        _ => None,
                    };
                    let (kind, glyph) = describe_widget(&node.widget);
                    return Some(RuntimeNode {
                        name: node.name.clone(),
                        label: None,
                        bindings: node.bindings.clone(),
                        action_tag,
                        kind,
                        glyph,
                    });
                }
            }
            Screen::ThreeD { nodes, .. } => {
                if let Some(node) = nodes.iter().find(|node| node.id == node_id) {
                    let (kind, glyph) = describe_model(&node.model);
                    return Some(RuntimeNode {
                        name: node.name.clone(),
                        label: node.label.clone(),
                        bindings: node.bindings.clone(),
                        action_tag: None,
                        kind,
                        glyph,
                    });
                }
            }
        }
    }
    None
}

fn runtime_status(snapshot: &TagSnapshot, tags: &[&str]) -> Option<(String, &'static str)> {
    if tags.is_empty() {
        return None;
    }
    let fault = tags.iter().any(|tag| {
        tag.ends_with(".fault")
            && snapshot
                .get(tag)
                .and_then(TagValue::as_bool)
                .unwrap_or(false)
    });
    if fault {
        return Some(("故障".to_string(), "is-fault"));
    }
    let running = tags.iter().any(|tag| {
        tag.ends_with(".run")
            && snapshot
                .get(tag)
                .and_then(TagValue::as_bool)
                .unwrap_or(false)
    });
    if running {
        Some(("运行".to_string(), "is-running"))
    } else {
        Some(("停止".to_string(), "is-stopped"))
    }
}

/// 数值在量程内的位置，Tag 未配置 min/max 时不画量程条。
fn range_bar(value: Option<&TagValue>, tag: &TagDefinition) -> Option<RangeBar> {
    let value = value?.as_number()?;
    let (min, max) = (tag.min?, tag.max?);
    if !(max > min) {
        return None;
    }
    let fraction = ((value - min) / (max - min)).clamp(0.0, 1.0);
    Some(RangeBar {
        fill: format!("width: {:.0}%", fraction * 100.0),
        min: format_number(min),
        max: format_number(max),
    })
}

fn value_state(value: Option<&TagValue>) -> &'static str {
    match value {
        None => " is-missing",
        Some(TagValue::Bool(true)) => " is-on",
        Some(TagValue::Bool(false)) => " is-off",
        Some(TagValue::Enum(_)) => " is-enum",
        Some(TagValue::Number(_)) => "",
    }
}

/// 2D 节点的类型说明与图标。
fn describe_widget(widget: &Widget2D) -> (&'static str, DeviceGlyph) {
    match widget {
        Widget2D::Panel { .. } => ("2D 面板", DeviceGlyph::Panel),
        Widget2D::Label { .. } => ("2D 文本", DeviceGlyph::Label),
        Widget2D::ValueCard { .. } => ("2D 数值卡", DeviceGlyph::ValueCard),
        Widget2D::StatusLamp { .. } => ("2D 状态灯", DeviceGlyph::StatusLamp),
        Widget2D::BarGauge { .. } => ("2D 进度条", DeviceGlyph::BarGauge),
        Widget2D::Button { .. } => ("2D 按钮", DeviceGlyph::Button),
        Widget2D::Pipe { .. } => ("2D 管线", DeviceGlyph::Pipe),
        Widget2D::EquipmentSymbol { equipment, .. } => {
            ("2D 设备符号", glyph_for_equipment(equipment))
        }
        Widget2D::Backdrop { .. } => ("2D 背景", DeviceGlyph::Backdrop),
    }
}

fn glyph_for_equipment(equipment: &EquipmentKind) -> DeviceGlyph {
    match equipment {
        EquipmentKind::Fan => DeviceGlyph::Fan,
        EquipmentKind::Pump => DeviceGlyph::Pump,
        EquipmentKind::Ahu => DeviceGlyph::Ahu,
        EquipmentKind::Valve => DeviceGlyph::Valve,
        EquipmentKind::Chiller => DeviceGlyph::Chiller,
        EquipmentKind::CoolingTower => DeviceGlyph::CoolingTower,
        EquipmentKind::HeatExchanger => DeviceGlyph::HeatExchanger,
        EquipmentKind::ControlCabinet => DeviceGlyph::ControlCabinet,
        EquipmentKind::SmokeDetector => DeviceGlyph::SmokeDetector,
        EquipmentKind::ManualCallPoint => DeviceGlyph::ManualCallPoint,
        EquipmentKind::FireHydrant => DeviceGlyph::FireHydrant,
        EquipmentKind::Turnstile => DeviceGlyph::Turnstile,
        EquipmentKind::AirCurtain => DeviceGlyph::AirCurtain,
        EquipmentKind::PrecisionAc => DeviceGlyph::PrecisionAc,
        EquipmentKind::WaterTank => DeviceGlyph::WaterTank,
        EquipmentKind::Transformer => DeviceGlyph::Transformer,
    }
}

/// 3D 节点的类型说明与图标。
fn describe_model(model: &DeviceModel) -> (&'static str, DeviceGlyph) {
    match model {
        DeviceModel::Ahu { .. } => ("3D 组合空调机组", DeviceGlyph::Ahu),
        DeviceModel::Fan { .. } => ("3D 风机", DeviceGlyph::Fan),
        DeviceModel::Pump { .. } => ("3D 水泵", DeviceGlyph::Pump),
        DeviceModel::Duct { .. } => ("3D 风管", DeviceGlyph::Duct),
        DeviceModel::Pipe { .. } => ("3D 水管", DeviceGlyph::Pipe),
        DeviceModel::Valve { .. } => ("3D 阀门", DeviceGlyph::Valve),
        DeviceModel::Chiller { .. } => ("3D 冷水机组", DeviceGlyph::Chiller),
        DeviceModel::CoolingTower { .. } => ("3D 冷却塔", DeviceGlyph::CoolingTower),
        DeviceModel::HeatExchanger { .. } => ("3D 板式换热器", DeviceGlyph::HeatExchanger),
        DeviceModel::ControlCabinet { .. } => ("3D 控制柜", DeviceGlyph::ControlCabinet),
        DeviceModel::SmokeDetector { .. } => ("3D 烟感探测器", DeviceGlyph::SmokeDetector),
        DeviceModel::ManualCallPoint { .. } => ("3D 手动报警按钮", DeviceGlyph::ManualCallPoint),
        DeviceModel::FireHydrant { .. } => ("3D 消火栓", DeviceGlyph::FireHydrant),
        DeviceModel::Turnstile { .. } => ("3D 闸机", DeviceGlyph::Turnstile),
        DeviceModel::AirCurtain { .. } => ("3D 风幕机", DeviceGlyph::AirCurtain),
        DeviceModel::PrecisionAc { .. } => ("3D 精密空调", DeviceGlyph::PrecisionAc),
        DeviceModel::WaterTank { .. } => ("3D 不锈钢水箱", DeviceGlyph::WaterTank),
        DeviceModel::Transformer { .. } => ("3D 干式变压器", DeviceGlyph::Transformer),
        DeviceModel::Glb { .. } => ("3D 外部模型", DeviceGlyph::Glb),
    }
}

/// 24×24 线性图标，描边与填充都跟随卡片状态色。
fn glyph_icon(glyph: DeviceGlyph) -> Element {
    let body = match glyph {
        DeviceGlyph::Fan => rsx! {
            circle { cx: "12", cy: "12", r: "9" }
            circle { cx: "12", cy: "12", r: "1.8" }
            path { class: "is-fill", d: "M12 10.2 Q16.6 8.2 15 3.5 Q11 6.6 12 10.2 Z" }
            path { class: "is-fill", d: "M13.56 12.9 Q12.99 17.88 17.86 18.85 Q17.18 13.83 13.56 12.9 Z" }
            path { class: "is-fill", d: "M10.44 12.9 Q6.41 9.92 3.14 13.65 Q7.82 15.57 10.44 12.9 Z" }
        },
        DeviceGlyph::Pump => rsx! {
            circle { cx: "11.5", cy: "13", r: "6.5" }
            circle { cx: "11.5", cy: "13", r: "1.8" }
            path { d: "M11.5 6.5 V3.5 H19" }
            path { d: "M2.5 13 H5" }
            path { d: "M5.5 21 H17.5" }
            path { d: "M8 19.3 V21 M15 19.3 V21" }
        },
        DeviceGlyph::Valve => rsx! {
            path { class: "is-soft", d: "M4 7.5 L12 12 L4 16.5 Z" }
            path { class: "is-soft", d: "M20 7.5 L12 12 L20 16.5 Z" }
            path { d: "M12 12 V5.5" }
            path { d: "M8.5 5.5 H15.5" }
        },
        DeviceGlyph::Pipe => rsx! {
            path { d: "M2.5 9 H21.5 M2.5 15 H21.5" }
            path { d: "M6 7 V17 M18 7 V17" }
            path { d: "M9.5 12 H14.5 M13 10.3 L14.7 12 L13 13.7" }
        },
        DeviceGlyph::Duct => rsx! {
            rect { x: "2.5", y: "7.5", width: "19", height: "9", rx: "1.2" }
            path { d: "M7.5 7.5 V16.5 M16.5 7.5 V16.5" }
            path { d: "M9.6 10.2 L11.6 12 L9.6 13.8 M12.8 10.2 L14.8 12 L12.8 13.8" }
        },
        DeviceGlyph::Ahu => rsx! {
            rect { x: "2.5", y: "5.5", width: "19", height: "13", rx: "1.5" }
            path { d: "M9 5.5 V18.5" }
            path { d: "M4.6 8.2 L7.4 9.8 L4.6 11.4 L7.4 13 L4.6 14.6 L7.4 16.2" }
            circle { cx: "15.2", cy: "12", r: "3.4" }
            path { d: "M15.2 9.6 V14.4 M12.8 12 H17.6" }
        },
        DeviceGlyph::Chiller => rsx! {
            rect { x: "2.5", y: "9", width: "19", height: "9", rx: "2.5" }
            path { d: "M6.5 18 V21 M17.5 18 V21" }
            circle { cx: "8", cy: "5.6", r: "2.3" }
            path { d: "M10.3 5.6 H16.5" }
            path { d: "M12 11 V16 M9.9 12.2 L14.1 14.8 M14.1 12.2 L9.9 14.8" }
        },
        DeviceGlyph::CoolingTower => rsx! {
            path { d: "M6.5 20.5 L8.5 7 H15.5 L17.5 20.5 Z" }
            path { d: "M8.5 7 L7.2 3.5 H16.8 L15.5 7" }
            path { d: "M8.1 11 H15.9 M7.6 14.5 H16.4" }
            path { d: "M4 20.5 H20" }
        },
        DeviceGlyph::HeatExchanger => rsx! {
            rect { x: "3.5", y: "4.5", width: "17", height: "15", rx: "1.5" }
            path { d: "M7 7.5 L10 9.5 L7 11.5 L10 13.5 L7 15.5 L10 17" }
            path { d: "M17 7.5 L14 9.5 L17 11.5 L14 13.5 L17 15.5 L14 17" }
            path { d: "M3.5 8 H1.8 M3.5 16 H1.8 M20.5 8 H22.2 M20.5 16 H22.2" }
        },
        DeviceGlyph::ControlCabinet => rsx! {
            rect { x: "5", y: "2.5", width: "14", height: "18", rx: "1.5" }
            path { d: "M8.5 7 H15.5" }
            circle { class: "is-fill", cx: "8.6", cy: "11", r: "0.9" }
            circle { class: "is-fill", cx: "12", cy: "11", r: "0.9" }
            circle { class: "is-fill", cx: "15.4", cy: "11", r: "0.9" }
            path { d: "M8.5 14.5 H15.5 M8.5 17 H12.5" }
            path { d: "M7.5 20.5 V22 M16.5 20.5 V22" }
        },
        DeviceGlyph::SmokeDetector => rsx! {
            path { d: "M4.5 5 H19.5" }
            path { d: "M12 5 V7.4" }
            circle { cx: "12", cy: "13.6", r: "6.6" }
            circle { cx: "12", cy: "13.6", r: "2.6" }
            circle { class: "is-fill", cx: "16.3", cy: "17.4", r: "0.9" }
        },
        DeviceGlyph::ManualCallPoint => rsx! {
            rect { x: "4.5", y: "4.5", width: "15", height: "15", rx: "2" }
            circle { cx: "12", cy: "12.6", r: "3.6" }
            circle { class: "is-fill", cx: "12", cy: "12.6", r: "1.4" }
            path { d: "M8.5 7.4 H15.5" }
        },
        DeviceGlyph::FireHydrant => rsx! {
            rect { x: "5", y: "3.5", width: "14", height: "17", rx: "1.5" }
            circle { cx: "12", cy: "10.2", r: "3.6" }
            circle { class: "is-fill", cx: "12", cy: "10.2", r: "1.2" }
            path { d: "M8.5 17.2 H15.5" }
            path { d: "M9 3.5 V1.8 M15 3.5 V1.8" }
        },
        DeviceGlyph::Turnstile => rsx! {
            rect { x: "2.5", y: "7.5", width: "5", height: "13", rx: "1" }
            rect { x: "16.5", y: "7.5", width: "5", height: "13", rx: "1" }
            path { class: "is-soft", d: "M7.5 10.5 L12 13 L7.5 15.5 Z" }
            path { class: "is-soft", d: "M16.5 10.5 L12 13 L16.5 15.5 Z" }
            path { d: "M12 6.6 V2.8 M10.2 4.5 L12 2.7 L13.8 4.5" }
        },
        DeviceGlyph::AirCurtain => rsx! {
            rect { x: "2.5", y: "5.5", width: "19", height: "7", rx: "1.8" }
            path { d: "M5 12.5 V17.5 M9.5 12.5 V18.5 M14.5 12.5 V18.5 M19 12.5 V17.5" }
            path { d: "M6 8.5 H18" }
            circle { class: "is-fill", cx: "18.5", cy: "8.5", r: "0.8" }
        },
        DeviceGlyph::PrecisionAc => rsx! {
            rect { x: "5", y: "2.5", width: "14", height: "19", rx: "1.8" }
            circle { cx: "12", cy: "6.3", r: "2.2" }
            path { d: "M8 11 H16 M8 13 H16 M8 15 H16 M8 17 H16" }
            path { d: "M8 19.3 H12.5" }
        },
        DeviceGlyph::WaterTank => rsx! {
            rect { x: "3.5", y: "7", width: "17", height: "9", rx: "4.5" }
            path { d: "M7.5 7 V16.5 M16.5 7 V16.5" }
            path { d: "M6 19.5 V21 M18 19.5 V21" }
            path { d: "M12 4.2 V2.7 M10.3 3.4 H13.7" }
        },
        DeviceGlyph::Transformer => rsx! {
            rect { x: "3", y: "5", width: "18", height: "14", rx: "1.5" }
            path { d: "M8 5 V19 M16 5 V19 M3 9 H21 M3 15 H21" }
            path { d: "M9.5 3 V5 M14.5 3 V5 M12 2.5 V5" }
            path { d: "M7 21 H17" }
        },
        DeviceGlyph::Glb => rsx! {
            path { d: "M12 2.8 L20 7.4 V16.6 L12 21.2 L4 16.6 V7.4 Z" }
            path { d: "M4 7.4 L12 12 L20 7.4 M12 12 V21.2" }
        },
        DeviceGlyph::Panel => rsx! {
            rect { x: "3", y: "4.5", width: "18", height: "15", rx: "2" }
            path { d: "M3 9 H21" }
            path { d: "M6.5 12.5 H17.5 M6.5 15.5 H13" }
        },
        DeviceGlyph::Label => rsx! {
            path { d: "M5.5 6.5 H18.5 M12 6.5 V18" }
            path { d: "M8.5 18 H15.5" }
        },
        DeviceGlyph::ValueCard => rsx! {
            rect { x: "3", y: "4.5", width: "18", height: "15", rx: "2" }
            path { d: "M6.5 14.8 L10 10.8 L13 13.4 L17.5 8.8" }
            circle { class: "is-fill", cx: "17.5", cy: "8.8", r: "1.1" }
        },
        DeviceGlyph::StatusLamp => rsx! {
            circle { cx: "12", cy: "12", r: "6.2" }
            circle { class: "is-fill", cx: "12", cy: "12", r: "2.8" }
            path { d: "M12 2.4 V4 M12 20 V21.6 M2.4 12 H4 M20 12 H21.6" }
        },
        DeviceGlyph::BarGauge => rsx! {
            rect { x: "2.5", y: "8", width: "19", height: "6", rx: "3" }
            rect { class: "is-fill", x: "2.5", y: "8", width: "11", height: "6", rx: "3" }
            path { d: "M6 17 V18.6 M12 17 V18.6 M18 17 V18.6" }
        },
        DeviceGlyph::Button => rsx! {
            rect { x: "2.5", y: "7.5", width: "19", height: "9", rx: "4.5" }
            circle { class: "is-fill", cx: "16.5", cy: "12", r: "2.6" }
        },
        DeviceGlyph::Backdrop => rsx! {
            rect { x: "3", y: "4.5", width: "18", height: "15", rx: "2" }
            path { d: "M4.5 16.8 L9.2 11.2 L12.8 14.8 L15.4 12.2 L19.5 16.8" }
            circle { cx: "15.8", cy: "8.8", r: "1.4" }
        },
    };
    rsx! {
        svg { view_box: "0 0 24 24", {body} }
    }
}

#[allow(dead_code)]
fn format_value_for_badge(value: &TagValue) -> String {
    match value {
        TagValue::Number(value) => format_number(*value),
        other => other.display_text(),
    }
}
