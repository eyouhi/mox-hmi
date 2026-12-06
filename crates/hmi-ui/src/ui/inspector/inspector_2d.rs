use super::bindings::BindingsEditor;
use super::fields::{CheckField, InspectorSection, NumberField, TextField, TextOnly};
use super::widget_2d::Widget2DEditor;
use super::*;
use std::rc::Rc;

#[component]
pub(super) fn Inspector2D(screen_id: String, node: UiNode) -> Element {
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
                span { class: "kind-chip", "{widget_label(&node.widget)}" }
                span { class: "kind-note", "2D 图元" }
            }
            InspectorSection { title: "标识与层级",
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
                            update_2d(&screen_id, node);
                        }
                    },
                }
                div { class: "field-grid two",
                    TextOnly { label: "ID", value: node.id.clone() }
                    NumberField {
                        label: "层级 Z".to_string(),
                        test_id: "node-z".to_string(),
                        value: node.z as f32,
                        disabled: locked,
                        on_commit: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            move |value: f32| {
                                let mut node = (*node).clone();
                                node.z = value.round() as i32;
                                update_2d(&screen_id, node);
                            }
                        },
                    }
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
                                update_2d(&screen_id, node);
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
                                update_2d(&screen_id, node);
                            }
                        },
                    }
                }
            }

            InspectorSection { title: "几何",
                div { class: "field-grid two",
                    NumberField {
                        label: "X".to_string(),
                        test_id: "node-x".to_string(),
                        value: node.rect.x,
                        disabled: locked,
                        on_commit: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            move |value: f32| {
                                let mut node = (*node).clone();
                                node.rect.x = value.clamp(0.0, 1600.0 - node.rect.width.min(1600.0));
                                update_2d(&screen_id, node);
                            }
                        },
                    }
                    NumberField {
                        label: "Y".to_string(),
                        test_id: "node-y".to_string(),
                        value: node.rect.y,
                        disabled: locked,
                        on_commit: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            move |value: f32| {
                                let mut node = (*node).clone();
                                node.rect.y = value.clamp(0.0, 900.0 - node.rect.height.min(900.0));
                                update_2d(&screen_id, node);
                            }
                        },
                    }
                    NumberField {
                        label: "宽度".to_string(),
                        test_id: "node-width".to_string(),
                        value: node.rect.width,
                        disabled: locked,
                        on_commit: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            move |value: f32| {
                                let mut node = (*node).clone();
                                node.rect.width = value.clamp(8.0, 1600.0);
                                update_2d(&screen_id, node);
                            }
                        },
                    }
                    NumberField {
                        label: "高度".to_string(),
                        test_id: "node-height".to_string(),
                        value: node.rect.height,
                        disabled: locked,
                        on_commit: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            move |value: f32| {
                                let mut node = (*node).clone();
                                node.rect.height = value.clamp(8.0, 900.0);
                                update_2d(&screen_id, node);
                            }
                        },
                    }
                }
                div { class: "field-grid two",
                    NumberField {
                        label: "旋转 °".to_string(),
                        test_id: "node-rotation".to_string(),
                        value: node.rotation_deg,
                        disabled: locked,
                        on_commit: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            move |value: f32| {
                                let mut node = (*node).clone();
                                node.rotation_deg = value;
                                update_2d(&screen_id, node);
                            }
                        },
                    }
                    div { class: "field field-align-end",
                        button {
                            class: "mini-button",
                            onclick: {
                                let selected = node.id.clone();
                                move |_| bridge::select_node(Some(selected.clone()))
                            },
                            "定位节点"
                        }
                    }
                }
            }

            InspectorSection { title: "组件参数",
                Widget2DEditor { screen_id: screen_id.clone(), node: (*node).clone() }
            }

            InspectorSection {
                title: "Tag 绑定",
                BindingsEditor {
                    screen_id: screen_id,
                    node_id: node_id,
                    bindings: node.bindings.clone(),
                    domain: "2d".to_string(),
                    widget: Some(node.widget.clone()),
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
                    "复制节点"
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
                    "删除节点"
                }
            }
        }
    }
}
