use super::bindings::BindingsEditor;
use super::fields::{AxisFields, CheckField, ColorField, InspectorSection, NumberField, TextField};
use super::*;
use std::rc::Rc;

#[component]
pub(super) fn Inspector3D(screen_id: String, node: DeviceNode) -> Element {
    let node = Rc::new(node);
    let locked = node.locked;
    let node_id = node.id.clone();
    let duplicate_screen = screen_id.clone();
    let duplicate_id = node_id.clone();
    let delete_screen = screen_id.clone();
    let delete_id = node_id.clone();
    let delete_locked = locked;

    rsx! {
        div { class: "inspector-body",
            div { class: "kind-row",
                span { class: "kind-chip", "{model_label(&node.model)}" }
                span { class: "kind-note", "数字孪生设备" }
            }
            InspectorSection { title: "标识与可见性",
                TextField {
                    label: "名称".to_string(),
                    test_id: "node-name".to_string(),
                    value: node.name.clone(),
                    disabled: false,
                    on_commit: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |value: String| {
                            let mut node = (*node).clone();
                            node.name = value;
                            update_3d(&screen_id, node);
                        }
                    },
                }
                TextField {
                    label: "设备标签".to_string(),
                    test_id: "node-label".to_string(),
                    value: node.label.clone().unwrap_or_default(),
                    disabled: false,
                    on_commit: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |value: String| {
                            let mut node = (*node).clone();
                            node.label = if value.trim().is_empty() { None } else { Some(value) };
                            update_3d(&screen_id, node);
                        }
                    },
                }
                div { class: "field-grid two",
                    CheckField {
                        label: "可见".to_string(),
                        test_id: "node-visible".to_string(),
                        checked: node.visible,
                        disabled: false,
                        on_change: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            move |value: bool| {
                                let mut node = (*node).clone();
                                node.visible = value;
                                update_3d(&screen_id, node);
                            }
                        },
                    }
                    CheckField {
                        label: "锁定".to_string(),
                        test_id: "node-locked".to_string(),
                        checked: node.locked,
                        disabled: false,
                        on_change: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            move |value: bool| {
                                let mut node = (*node).clone();
                                node.locked = value;
                                update_3d(&screen_id, node);
                            }
                        },
                    }
                }
            }

            InspectorSection { title: "3D 变换",
                p { class: "axis-note", "坐标约定：X 左右 · Y 前后 · Z 垂直地面" }
                AxisFields {
                    labels: ["X", "Y", "Z"],
                    test_ids: ["node-position-x", "node-position-y", "node-position-z"],
                    values: scene_to_display_axes(node.position),
                    disabled: locked,
                    on_commit: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |(axis, value): (usize, f32)| {
                            let mut node = (*node).clone();
                            let scene_axis = display_axis_to_scene(axis);
                            node.position[scene_axis] = match scene_axis {
                                1 => value.clamp(0.1, 7.0),
                                _ => value.clamp(-13.5, 13.5),
                            };
                            update_3d(&screen_id, node);
                        }
                    },
                }
                AxisFields {
                    labels: ["RX", "RY", "RZ"],
                    test_ids: ["node-rotation-x", "node-rotation-y", "node-rotation-z"],
                    values: scene_to_display_axes(node.rotation_deg),
                    disabled: locked,
                    on_commit: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |(axis, value): (usize, f32)| {
                            let mut node = (*node).clone();
                            node.rotation_deg[display_axis_to_scene(axis)] = value;
                            update_3d(&screen_id, node);
                        }
                    },
                }
                AxisFields {
                    labels: ["SX", "SY", "SZ"],
                    test_ids: ["node-scale-x", "node-scale-y", "node-scale-z"],
                    values: scene_to_display_axes(node.scale),
                    disabled: locked,
                    on_commit: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |(axis, value): (usize, f32)| {
                            let mut node = (*node).clone();
                            node.scale[display_axis_to_scene(axis)] = value.max(0.01);
                            update_3d(&screen_id, node);
                        }
                    },
                }
                div { class: "field-grid two",
                    button {
                        class: "mini-button",
                        "data-testid": "align-3d-x",
                        disabled: locked,
                        onclick: move |_| {
                            if let Err(error) = bridge::align_selected_3d(0) {
                                report_error(error);
                            }
                            focus_canvas();
                        },
                        "垂直中心面 X=0"
                    }
                    button {
                        class: "mini-button",
                        "data-testid": "align-3d-y",
                        disabled: locked,
                        onclick: move |_| {
                            if let Err(error) = bridge::align_selected_3d(1) {
                                report_error(error);
                            }
                            focus_canvas();
                        },
                        "垂直中心面 Y=0"
                    }
                    button {
                        class: "mini-button",
                        "data-testid": "align-3d-z",
                        disabled: locked,
                        onclick: move |_| {
                            if let Err(error) = bridge::align_selected_3d(2) {
                                report_error(error);
                            }
                            focus_canvas();
                        },
                        "水平中心面 Z=0"
                    }
                }
                button {
                    class: "mini-button",
                    onclick: move |_| bridge::reset_camera_3d(),
                    "重置相机"
                }
            }

            InspectorSection { title: "设备模型",
                match &node.model {
                    DeviceModel::Ahu { size, color }
                    | DeviceModel::Fan { size, color }
                    | DeviceModel::Pump { size, color }
                    | DeviceModel::Chiller { size, color }
                    | DeviceModel::CoolingTower { size, color }
                    | DeviceModel::HeatExchanger { size, color }
                    | DeviceModel::ControlCabinet { size, color }
                    | DeviceModel::FireHydrant { size, color }
                    | DeviceModel::Turnstile { size, color }
                    | DeviceModel::AirCurtain { size, color }
                    | DeviceModel::PrecisionAc { size, color }
                    | DeviceModel::WaterTank { size, color }
                    | DeviceModel::Transformer { size, color } => {
                        let variant = match &node.model {
                            DeviceModel::Ahu { .. } => "Ahu",
                            DeviceModel::Fan { .. } => "Fan",
                            DeviceModel::Pump { .. } => "Pump",
                            DeviceModel::Chiller { .. } => "Chiller",
                            DeviceModel::CoolingTower { .. } => "CoolingTower",
                            DeviceModel::HeatExchanger { .. } => "HeatExchanger",
                            DeviceModel::ControlCabinet { .. } => "ControlCabinet",
                            DeviceModel::FireHydrant { .. } => "FireHydrant",
                            DeviceModel::Turnstile { .. } => "Turnstile",
                            DeviceModel::AirCurtain { .. } => "AirCurtain",
                            DeviceModel::PrecisionAc { .. } => "PrecisionAc",
                            DeviceModel::WaterTank { .. } => "WaterTank",
                            DeviceModel::Transformer { .. } => "Transformer",
                            _ => "Device",
                        };
                        rsx! {
                            AxisFields {
                                labels: ["宽", "高", "深"],
                                test_ids: ["model-size-x", "model-size-y", "model-size-z"],
                                values: *size,
                                disabled: false,
                                on_commit: {
                                    let screen_id = screen_id.clone();
                                    let node = node.clone();
                                    move |(axis, value): (usize, f32)| {
                                        let mut node = (*node).clone();
                                        match &mut node.model {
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
                                            | DeviceModel::Transformer { size, .. } => size[axis] = value.max(0.01),
                                            _ => {}
                                        }
                                        update_3d(&screen_id, node);
                                    }
                                },
                            }
                            ColorField {
                                label: "颜色".to_string(),
                                test_id: "model-color".to_string(),
                                value: color.0.clone(),
                                on_change: {
                                    let screen_id = screen_id.clone();
                                    let node = node.clone();
                                    move |value: String| {
                                        let mut node = (*node).clone();
                                        match &mut node.model {
                                            DeviceModel::Ahu { color, .. }
                                            | DeviceModel::Fan { color, .. }
                                            | DeviceModel::Pump { color, .. }
                                            | DeviceModel::Chiller { color, .. }
                                            | DeviceModel::CoolingTower { color, .. }
                                            | DeviceModel::HeatExchanger { color, .. }
                                            | DeviceModel::ControlCabinet { color, .. }
                                            | DeviceModel::FireHydrant { color, .. }
                                            | DeviceModel::Turnstile { color, .. }
                                            | DeviceModel::AirCurtain { color, .. }
                                            | DeviceModel::PrecisionAc { color, .. }
                                            | DeviceModel::WaterTank { color, .. }
                                            | DeviceModel::Transformer { color, .. } => *color = HexColor(value),
                                            _ => {}
                                        }
                                        update_3d(&screen_id, node);
                                    }
                                },
                            }
                            div { class: "kind-note", "模型类型：{variant}" }
                        }
                    }
                    DeviceModel::Duct { length, diameter, color } | DeviceModel::Pipe { length, diameter, color } => rsx! {
                        div { class: "field-grid two",
                            NumberField {
                                label: "长度".to_string(),
                                test_id: "model-length".to_string(),
                                value: *length,
                                disabled: false,
                                on_commit: {
                                    let screen_id = screen_id.clone();
                                    let node = node.clone();
                                    move |value: f32| {
                                        let mut node = (*node).clone();
                                        match &mut node.model {
                                            DeviceModel::Duct { length, .. } | DeviceModel::Pipe { length, .. } => *length = value.max(0.01),
                                            _ => {}
                                        }
                                        update_3d(&screen_id, node);
                                    }
                                },
                            }
                            NumberField {
                                label: "直径".to_string(),
                                test_id: "model-diameter".to_string(),
                                value: *diameter,
                                disabled: false,
                                on_commit: {
                                    let screen_id = screen_id.clone();
                                    let node = node.clone();
                                    move |value: f32| {
                                        let mut node = (*node).clone();
                                        match &mut node.model {
                                            DeviceModel::Duct { diameter, .. } | DeviceModel::Pipe { diameter, .. } => *diameter = value.max(0.01),
                                            _ => {}
                                        }
                                        update_3d(&screen_id, node);
                                    }
                                },
                            }
                        }
                        ColorField {
                            label: "颜色".to_string(),
                            test_id: "model-color".to_string(),
                            value: color.0.clone(),
                            on_change: {
                                let screen_id = screen_id.clone();
                                let node = node.clone();
                                move |value: String| {
                                    let mut node = (*node).clone();
                                    match &mut node.model {
                                        DeviceModel::Duct { color, .. } | DeviceModel::Pipe { color, .. } => *color = HexColor(value),
                                        _ => {}
                                    }
                                    update_3d(&screen_id, node);
                                }
                            },
                        }
                    },
                    DeviceModel::Valve { size, color }
                    | DeviceModel::SmokeDetector { size, color }
                    | DeviceModel::ManualCallPoint { size, color } => {
                        let size_label = match &node.model {
                            DeviceModel::SmokeDetector { .. } => "探头直径",
                            DeviceModel::ManualCallPoint { .. } => "外形边长",
                            _ => "阀体尺寸",
                        };
                        rsx! {
                        NumberField {
                            label: size_label.to_string(),
                            test_id: "model-size".to_string(),
                            value: *size,
                            disabled: false,
                            on_commit: {
                                let screen_id = screen_id.clone();
                                let node = node.clone();
                                move |value: f32| {
                                    let mut node = (*node).clone();
                                    match &mut node.model {
                                        DeviceModel::Valve { size, .. }
                                        | DeviceModel::SmokeDetector { size, .. }
                                        | DeviceModel::ManualCallPoint { size, .. } => {
                                            *size = value.max(0.01);
                                        }
                                        _ => {}
                                    }
                                    update_3d(&screen_id, node);
                                }
                            },
                        }
                        ColorField {
                            label: "颜色".to_string(),
                            test_id: "model-color".to_string(),
                            value: color.0.clone(),
                            on_change: {
                                let screen_id = screen_id.clone();
                                let node = node.clone();
                                move |value: String| {
                                    let mut node = (*node).clone();
                                    match &mut node.model {
                                        DeviceModel::Valve { color, .. }
                                        | DeviceModel::SmokeDetector { color, .. }
                                        | DeviceModel::ManualCallPoint { color, .. } => {
                                            *color = HexColor(value);
                                        }
                                        _ => {}
                                    }
                                    update_3d(&screen_id, node);
                                }
                            },
                        }
                        }
                    }
                    DeviceModel::Glb { path } => rsx! {
                        TextField {
                            label: "GLB 路径".to_string(),
                            test_id: "model-glb-path".to_string(),
                            value: path.clone(),
                            disabled: false,
                            on_commit: {
                                let screen_id = screen_id.clone();
                                let node = node.clone();
                                move |value: String| {
                                    let mut node = (*node).clone();
                                    if let DeviceModel::Glb { path } = &mut node.model {
                                        *path = value;
                                    }
                                    update_3d(&screen_id, node);
                                }
                            },
                        }
                    },
                }
            }

            InspectorSection {
                title: "Tag 绑定",
                BindingsEditor {
                    screen_id: screen_id,
                    node_id: node_id,
                    bindings: node.bindings.clone(),
                    domain: "3d".to_string(),
                    widget: None,
                }
            }

            div { class: "inspector-actions",
                button {
                    class: "mini-button",
                    "data-testid": "duplicate-button",
                    onclick: move |_| match bridge::execute(EditorCommand::DuplicateNode {
                        screen_id: duplicate_screen.clone(),
                        node_id: duplicate_id.clone(),
                    }) {
                        Ok(result) => {
                            if let Some(id) = result.affected_id {
                                bridge::select_node(Some(id));
                            }
                        }
                        Err(error) => report_error(error),
                    },
                    "复制设备"
                }
                button {
                    class: "mini-button danger",
                    "data-testid": "delete-button",
                    disabled: delete_locked,
                    onclick: move |_| match bridge::execute(EditorCommand::DeleteNode {
                        screen_id: delete_screen.clone(),
                        node_id: delete_id.clone(),
                    }) {
                        Ok(_) => bridge::select_node(None),
                        Err(error) => report_error(error),
                    },
                    "删除设备"
                }
            }
        }
    }
}
