use super::common::{
    Chevron, chevron_icon, default_mapping_for_kind, execute_command, focus_canvas,
    format_hmi_error, format_number, legal_mappings, model_label, report_error, target_label,
    valid_targets, valid_targets_3d, widget_label,
};
use crate::bridge;
use dioxus::prelude::*;
use fields::{InspectorSection, TextOnly};
use hmi_core::{
    BackdropStyle, BarDirection, Binding, BindingMapping, BindingTarget, ButtonAction, DeviceModel,
    DeviceNode, EditorCommand, EquipmentKind, HexColor, TagValueType, TextAlign, UiNode, Widget2D,
    display_axis_to_scene, scene_to_display_axes,
};
use inspector_2d::Inspector2D;
use inspector_3d::Inspector3D;

#[component]
pub fn Inspector() -> Element {
    let _ = bridge::DOCUMENT_REVISION();
    let _ = bridge::ACTIVE_SCREEN();
    let _ = bridge::SELECTED_NODES();
    let project = bridge::project();
    let active_id = bridge::active_screen().unwrap_or_else(|| project.startup_screen.clone());
    let selected_nodes = bridge::selected_nodes();
    let selected = selected_nodes.last().cloned();
    let multi_selection = selected_nodes.len() > 1;
    let selection_label = if multi_selection {
        format!("{} 个节点", selected_nodes.len())
    } else {
        selected.clone().unwrap_or_else(|| "未选择".to_string())
    };
    let ScreenSelection { node_2d, node_3d } = selected
        .as_deref()
        .and_then(|node_id| {
            project
                .screen(&active_id)
                .and_then(|screen| find_node(screen, node_id))
        })
        .unwrap_or(ScreenSelection {
            node_2d: None,
            node_3d: None,
        });

    rsx! {
        aside {
            class: "right-panel",
            id: "inspector",
            "data-testid": "inspector",
            aria_label: "属性检查器",
            onkeydown: move |event| event.stop_propagation(),
            div { class: "section-heading inspector-heading",
                div {
                    div { class: "eyebrow", "属性检查器" }
                    h2 { class: "section-title", "Selection" }
                }
                span { class: "selection-badge", "data-testid": "selection-id",
                    "{selection_label}"
                }
                button {
                    class: "icon-button panel-collapse-button",
                    "data-testid": "right-panel-collapse",
                    title: "收起属性检查器 ⌘I",
                    aria_label: "收起属性检查器",
                    aria_expanded: "true",
                    aria_keyshortcuts: "Meta+I Control+I",
                    onclick: move |_| bridge::set_right_panel_collapsed(true),
                    {chevron_icon(Chevron::Right)}
                }
            }
            if multi_selection {
                MultiInspector {
                    screen_id: active_id,
                    ids: selected_nodes,
                }
            } else if let Some(node) = node_2d {
                Inspector2D {
                    key: "{node.id}-{bridge::DOCUMENT_REVISION()}",
                    screen_id: active_id,
                    node,
                }
            } else if let Some(node) = node_3d {
                Inspector3D {
                    key: "{node.id}-{bridge::DOCUMENT_REVISION()}",
                    screen_id: active_id,
                    node,
                }
            } else {
                div { class: "empty-state",
                    h3 { class: "empty-title", "未选择节点" }
                    p { "在画面或左侧结构树中选择设备，即可编辑几何、组件和 Tag 绑定。" }
                    button {
                        class: "mini-button",
                        onclick: move |_| bridge::reset_camera_3d(),
                        "重置 3D 视角"
                    }
                }
            }
        }
    }
}

#[component]
fn MultiInspector(screen_id: String, ids: Vec<String>) -> Element {
    let project = bridge::project();
    let screen = project.screen(&screen_id);
    let (kind, names, locked_count) = match screen {
        Some(hmi_core::Screen::TwoD { nodes, .. }) => {
            let selected = nodes.iter().filter(|node| ids.contains(&node.id));
            let mut count = 0;
            let mut locked = 0;
            let mut names = Vec::new();
            for node in selected {
                count += 1;
                locked += usize::from(node.locked);
                names.push(node.name.clone());
            }
            (format!("2D · {count} 个图元"), names, locked)
        }
        Some(hmi_core::Screen::ThreeD { nodes, .. }) => {
            let selected = nodes.iter().filter(|node| ids.contains(&node.id));
            let mut count = 0;
            let mut locked = 0;
            let mut names = Vec::new();
            for node in selected {
                count += 1;
                locked += usize::from(node.locked);
                names.push(node.name.clone());
            }
            (format!("3D · {count} 个设备"), names, locked)
        }
        None => (format!("{} 个节点", ids.len()), Vec::new(), 0),
    };
    let primary = ids.last().cloned().unwrap_or_default();
    let all_locked = !names.is_empty() && locked_count == names.len();
    let is_three_d = kind.starts_with("3D");
    let mut preview = names.iter().take(6).cloned().collect::<Vec<_>>().join("、");
    if names.len() > 6 {
        preview.push_str(&format!(" 等 {} 个", names.len()));
    }
    rsx! {
        div { class: "inspector-body", "data-testid": "multi-inspector",
            div { class: "kind-row",
                span { class: "kind-chip", "多选" }
                span { class: "kind-note", "{kind}" }
            }
            InspectorSection { title: "选择摘要",
                p { class: "empty-copy", "{preview}" }
                div { class: "field-grid two",
                    TextOnly { label: "主节点", value: primary }
                    TextOnly { label: "锁定", value: format!("{locked_count} 个") }
                }
            }
            div { class: "inspector-actions multi-actions",
                button {
                    class: "mini-button",
                    "data-testid": "multi-copy",
                    onclick: move |_| {
                        bridge::copy_selection();
                        focus_canvas();
                    },
                    "复制 ⌘C"
                }
                button {
                    class: "mini-button",
                    "data-testid": "multi-cut",
                    onclick: move |_| {
                        if let Err(error) = bridge::cut_selection() {
                            report_error(error);
                        }
                        focus_canvas();
                    },
                    "剪切 ⌘X"
                }
                button {
                    class: "mini-button",
                    "data-testid": "multi-duplicate",
                    disabled: all_locked,
                    onclick: move |_| {
                        if let Err(error) = bridge::duplicate_selection() {
                            report_error(error);
                        }
                        focus_canvas();
                    },
                    "原地复制 ⌘D"
                }
                button {
                    class: "mini-button danger",
                    "data-testid": "multi-delete",
                    disabled: all_locked,
                    onclick: move |_| {
                        if let Err(error) = bridge::delete_selection() {
                            report_error(error);
                        }
                        focus_canvas();
                    },
                    "删除"
                }
                if is_three_d {
                    button {
                        class: "mini-button",
                        "data-testid": "multi-align-3d-x",
                        disabled: all_locked,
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
                        "data-testid": "multi-align-3d-y",
                        disabled: all_locked,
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
                        "data-testid": "multi-align-3d-z",
                        disabled: all_locked,
                        onclick: move |_| {
                            if let Err(error) = bridge::align_selected_3d(2) {
                                report_error(error);
                            }
                            focus_canvas();
                        },
                        "水平中心面 Z=0"
                    }
                }
            }
            p { class: "kind-note", "组移动、组轻推、剪切、粘贴和删除都会合并为一条撤销记录。锁定节点不会被组操作修改。" }
        }
    }
}

#[derive(Default)]
struct ScreenSelection {
    node_2d: Option<UiNode>,
    node_3d: Option<DeviceNode>,
}

fn find_node(screen: &hmi_core::Screen, node_id: &str) -> Option<ScreenSelection> {
    match screen {
        hmi_core::Screen::TwoD { nodes, .. } => nodes
            .iter()
            .find(|node| node.id == node_id)
            .cloned()
            .map(|node| ScreenSelection {
                node_2d: Some(node),
                node_3d: None,
            }),
        hmi_core::Screen::ThreeD { nodes, .. } => nodes
            .iter()
            .find(|node| node.id == node_id)
            .cloned()
            .map(|node| ScreenSelection {
                node_2d: None,
                node_3d: Some(node),
            }),
    }
}

fn update_2d(screen_id: &str, node: UiNode) {
    execute_command(
        EditorCommand::Update2dNode {
            screen_id: screen_id.to_string(),
            node,
        },
        None,
    );
}

fn update_3d(screen_id: &str, node: DeviceNode) {
    execute_command(
        EditorCommand::Update3dNode {
            screen_id: screen_id.to_string(),
            node,
        },
        None,
    );
}

fn update_bindings(screen_id: &str, node_id: &str, bindings: Vec<Binding>) {
    execute_command(
        EditorCommand::SetBindings {
            screen_id: screen_id.to_string(),
            node_id: node_id.to_string(),
            bindings,
        },
        Some("绑定已应用"),
    );
}

#[allow(dead_code)]
fn suppress_unused(label: &str, ids: &[&str], values: [f32; 3], targets: &[BindingTarget]) {
    let _ = (label, ids, values, targets, format_hmi_error);
}

mod bindings;
mod codec;
mod fields;
mod inspector_2d;
mod inspector_3d;
mod widget_2d;
