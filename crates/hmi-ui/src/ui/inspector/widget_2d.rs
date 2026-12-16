use super::codec::{
    backdrop_value, equipment_value, format_points, parse_backdrop, parse_equipment, parse_points,
    parse_text_align, text_align_value,
};
use super::fields::{ColorField, LabeledControl, NumberField, TextField};
use super::*;
use std::rc::Rc;

#[component]
pub(super) fn Widget2DEditor(screen_id: String, node: UiNode) -> Element {
    let node = Rc::new(node);
    match &node.widget {
        Widget2D::Panel {
            fill,
            stroke,
            stroke_width,
        } => rsx! {
            ColorField {
                label: "填充".to_string(),
                test_id: "widget-fill".to_string(),
                value: fill.0.clone(),
                on_change: {
                    let screen_id = screen_id.clone();
                    let node = node.clone();
                    move |value: String| {
                        let mut node = (*node).clone();
                        if let Widget2D::Panel { fill, .. } = &mut node.widget {
                            *fill = HexColor(value);
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
            ColorField {
                label: "描边".to_string(),
                test_id: "widget-stroke".to_string(),
                value: stroke.0.clone(),
                on_change: {
                    let screen_id = screen_id.clone();
                    let node = node.clone();
                    move |value: String| {
                        let mut node = (*node).clone();
                        if let Widget2D::Panel { stroke, .. } = &mut node.widget {
                            *stroke = HexColor(value);
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
            NumberField {
                label: "描边宽度".to_string(),
                test_id: "widget-stroke-width".to_string(),
                value: *stroke_width,
                disabled: false,
                on_commit: {
                    let screen_id = screen_id;
                    let node = node.clone();
                    move |value: f32| {
                        let mut node = (*node).clone();
                        if let Widget2D::Panel { stroke_width, .. } = &mut node.widget {
                            *stroke_width = value.max(0.0);
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
        },
        Widget2D::Label {
            text,
            font_size,
            color,
            align,
        } => rsx! {
            TextField {
                label: "文本".to_string(),
                test_id: "widget-text".to_string(),
                value: text.clone(),
                disabled: false,
                on_commit: {
                    let screen_id = screen_id.clone();
                    let node = node.clone();
                    move |value: String| {
                        let mut node = (*node).clone();
                        if let Widget2D::Label { text, .. } = &mut node.widget {
                            *text = value;
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
            NumberField {
                label: "字号".to_string(),
                test_id: "widget-font-size".to_string(),
                value: *font_size,
                disabled: false,
                on_commit: {
                    let screen_id = screen_id.clone();
                    let node = node.clone();
                    move |value: f32| {
                        let mut node = (*node).clone();
                        if let Widget2D::Label { font_size, .. } = &mut node.widget {
                            *font_size = value;
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
            ColorField {
                label: "颜色".to_string(),
                test_id: "widget-color".to_string(),
                value: color.0.clone(),
                on_change: {
                    let screen_id = screen_id.clone();
                    let node = node.clone();
                    move |value: String| {
                        let mut node = (*node).clone();
                        if let Widget2D::Label { color, .. } = &mut node.widget {
                            *color = HexColor(value);
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
            LabeledControl { label: "对齐", control_id: "widget-text-align",
                select {
                    id: "widget-text-align",
                    class: "select-input",
                    value: text_align_value(*align),
                    onchange: {
                        let screen_id = screen_id;
                        let node = node.clone();
                        move |event| {
                            let mut node = (*node).clone();
                            if let Widget2D::Label { align, .. } = &mut node.widget {
                                *align = parse_text_align(&event.value());
                            }
                            update_2d(&screen_id, node);
                        }
                    },
                    option { value: "left", "左对齐" }
                    option { value: "center", "居中" }
                    option { value: "right", "右对齐" }
                }
            }
        },
        Widget2D::ValueCard { label } | Widget2D::StatusLamp { label } => rsx! {
            TextField {
                label: "标签".to_string(),
                test_id: "widget-label".to_string(),
                value: label.clone(),
                disabled: false,
                on_commit: {
                    let screen_id = screen_id;
                    let node = node.clone();
                    move |value: String| {
                        let mut node = (*node).clone();
                        match &mut node.widget {
                            Widget2D::ValueCard { label }
                            | Widget2D::StatusLamp { label } => *label = value,
                            _ => {}
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
        },
        Widget2D::BarGauge {
            min,
            max,
            direction,
        } => rsx! {
            div { class: "field-grid two",
                NumberField {
                    label: "最小值".to_string(),
                    test_id: "widget-min".to_string(),
                    value: *min,
                    disabled: false,
                    on_commit: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |value: f32| {
                            let mut node = (*node).clone();
                            if let Widget2D::BarGauge { min, .. } = &mut node.widget {
                                *min = value;
                            }
                            update_2d(&screen_id, node);
                        }
                    },
                }
                NumberField {
                    label: "最大值".to_string(),
                    test_id: "widget-max".to_string(),
                    value: *max,
                    disabled: false,
                    on_commit: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |value: f32| {
                            let mut node = (*node).clone();
                            if let Widget2D::BarGauge { max, .. } = &mut node.widget {
                                *max = value;
                            }
                            update_2d(&screen_id, node);
                        }
                    },
                }
            }
            LabeledControl { label: "方向", control_id: "widget-bar-direction",
                select {
                    id: "widget-bar-direction",
                    class: "select-input",
                    value: match direction { BarDirection::Horizontal => "horizontal", BarDirection::Vertical => "vertical" },
                    onchange: {
                        let screen_id = screen_id;
                        let node = node.clone();
                        move |event| {
                            let mut node = (*node).clone();
                            if let Widget2D::BarGauge { direction, .. } = &mut node.widget {
                                *direction = if event.value() == "vertical" { BarDirection::Vertical } else { BarDirection::Horizontal };
                            }
                            update_2d(&screen_id, node);
                        }
                    },
                    option { value: "horizontal", "水平" }
                    option { value: "vertical", "垂直" }
                }
            }
        },
        Widget2D::Button { label, action } => {
            let project = bridge::project();
            let is_navigate = matches!(action, ButtonAction::Navigate { .. });
            let action_kind = if is_navigate { "navigate" } else { "tag" };
            let action_tag = match action {
                ButtonAction::ToggleTag { tag_id } | ButtonAction::SetTag { tag_id, .. } => {
                    tag_id.clone()
                }
                ButtonAction::Navigate { .. } => String::new(),
            };
            let target_screen = match action {
                ButtonAction::Navigate { screen_id } => screen_id.clone(),
                _ => String::new(),
            };
            let fallback_screen = project
                .screens
                .iter()
                .find(|candidate| candidate.id() != screen_id.as_str())
                .map(|candidate| candidate.id().to_string());
            let fallback_tag = project
                .tags
                .iter()
                .find(|tag| tag.writable && tag.value_type == TagValueType::Bool)
                .map(|tag| tag.id.clone());
            rsx! {
                TextField {
                    label: "按钮文本".to_string(),
                    test_id: "widget-label".to_string(),
                    value: label.clone(),
                    disabled: false,
                    on_commit: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |value: String| {
                            let mut node = (*node).clone();
                            if let Widget2D::Button { label, .. } = &mut node.widget {
                                *label = value;
                            }
                            update_2d(&screen_id, node);
                        }
                    },
                }
                LabeledControl { label: "点击动作", control_id: "widget-action-kind",
                    select {
                        id: "widget-action-kind",
                        class: "select-input",
                        value: action_kind,
                        onchange: {
                            let screen_id = screen_id.clone();
                            let node = node.clone();
                            let fallback_screen = fallback_screen;
                            let fallback_tag = fallback_tag;
                            move |event| {
                                let mut node = (*node).clone();
                                let next_action = if event.value() == "navigate" {
                                    let Some(target) = fallback_screen.clone() else {
                                        report_error("请先新建另一个画面，再设置页面跳转".to_string());
                                        return;
                                    };
                                    ButtonAction::Navigate { screen_id: target }
                                } else {
                                    let Some(tag) = fallback_tag.clone() else {
                                        report_error("请先创建一个可写 Bool Tag，再设置按钮动作".to_string());
                                        return;
                                    };
                                    ButtonAction::ToggleTag { tag_id: tag }
                                };
                                if let Widget2D::Button { action, .. } = &mut node.widget {
                                    *action = next_action;
                                }
                                update_2d(&screen_id, node);
                            }
                        },
                        option { value: "tag", "切换 Tag" }
                        option { value: "navigate", "跳转画面" }
                    }
                }
                if is_navigate {
                    LabeledControl { label: "目标画面", control_id: "widget-navigate-screen",
                        select {
                            id: "widget-navigate-screen",
                            class: "select-input",
                            value: target_screen.clone(),
                            onchange: {
                                let screen_id = screen_id;
                                let node = node.clone();
                                move |event| {
                                    let mut node = (*node).clone();
                                    if let Widget2D::Button { action, .. } = &mut node.widget {
                                        *action = ButtonAction::Navigate { screen_id: event.value() };
                                    }
                                    update_2d(&screen_id, node);
                                }
                            },
                            for candidate in project.screens.iter() {
                                option { value: "{candidate.id()}", "{candidate.name()}" }
                            }
                        }
                    }
                    div { class: "inspector-actions",
                        button {
                            class: "mini-button",
                            "data-testid": "open-navigate-target",
                            disabled: target_screen.is_empty(),
                            onclick: {
                                let target = target_screen;
                                move |_| {
                                    bridge::select_screen(&target);
                                    bridge::select_node(None);
                                    focus_canvas();
                                }
                            },
                            "打开目标画面"
                        }
                    }
                    p { class: "kind-note", "运行模式下点击此按钮会跳转到目标画面；编辑时可先用上方按钮打开目标页继续绘制。" }
                } else {
                    LabeledControl { label: "动作 Tag", control_id: "widget-action-tag",
                        select {
                            id: "widget-action-tag",
                            class: "select-input",
                            value: action_tag,
                            onchange: {
                                let screen_id = screen_id;
                                let node = node.clone();
                                move |event| {
                                    let mut node = (*node).clone();
                                    if let Widget2D::Button { action, .. } = &mut node.widget {
                                        *action = ButtonAction::ToggleTag { tag_id: event.value() };
                                    }
                                    update_2d(&screen_id, node);
                                }
                            },
                            for tag in project.tags.iter().filter(|tag| tag.writable && tag.value_type == TagValueType::Bool) {
                                option { value: "{tag.id}", "{tag.name}" }
                            }
                        }
                    }
                }
            }
        }
        Widget2D::Pipe {
            points,
            thickness,
            color,
        } => rsx! {
            p { class: "kind-note", "画布中拖动圆形折点；相邻线段接近水平/垂直时自动吸附，端点靠近设备会吸附到设备边缘，Shift 锁定指针水平/垂直方向。" }
            TextField {
                label: "折点 x,y;x,y".to_string(),
                test_id: "widget-points".to_string(),
                value: format_points(points),
                disabled: false,
                on_commit: {
                    let screen_id = screen_id.clone();
                    let node = node.clone();
                    move |value: String| {
                        let mut node = (*node).clone();
                        match parse_points(&value) {
                            Ok(points) => {
                                if let Widget2D::Pipe { points: target, .. } = &mut node.widget {
                                    *target = points;
                                }
                                update_2d(&screen_id, node);
                            }
                            Err(error) => report_error(error),
                        }
                    }
                },
            }
            NumberField {
                label: "线宽".to_string(),
                test_id: "widget-thickness".to_string(),
                value: *thickness,
                disabled: false,
                on_commit: {
                    let screen_id = screen_id.clone();
                    let node = node.clone();
                    move |value: f32| {
                        let mut node = (*node).clone();
                        if let Widget2D::Pipe { thickness, .. } = &mut node.widget {
                            *thickness = value.max(0.5);
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
            ColorField {
                label: "颜色".to_string(),
                test_id: "widget-color".to_string(),
                value: color.0.clone(),
                on_change: {
                    let screen_id = screen_id;
                    let node = node.clone();
                    move |value: String| {
                        let mut node = (*node).clone();
                        if let Widget2D::Pipe { color, .. } = &mut node.widget {
                            *color = HexColor(value);
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
        },
        Widget2D::EquipmentSymbol { equipment, label } => rsx! {
            LabeledControl { label: "设备类型", control_id: "widget-equipment-kind",
                select {
                    id: "widget-equipment-kind",
                    class: "select-input",
                    value: equipment_value(*equipment),
                    onchange: {
                        let screen_id = screen_id.clone();
                        let node = node.clone();
                        move |event| {
                            let mut node = (*node).clone();
                            if let Widget2D::EquipmentSymbol { equipment, .. } = &mut node.widget {
                                *equipment = parse_equipment(&event.value());
                            }
                            update_2d(&screen_id, node);
                        }
                    },
                    option { value: "ahu", "AHU" }
                    option { value: "fan", "风机" }
                    option { value: "pump", "水泵" }
                    option { value: "valve", "阀门" }
                    option { value: "chiller", "冷水机组" }
                    option { value: "cooling-tower", "冷却塔" }
                    option { value: "heat-exchanger", "板式换热器" }
                    option { value: "control-cabinet", "控制柜" }
                    option { value: "smoke-detector", "烟感探测器" }
                    option { value: "manual-call-point", "手动报警按钮" }
                    option { value: "fire-hydrant", "消火栓" }
                    option { value: "turnstile", "闸机" }
                    option { value: "air-curtain", "风幕机" }
                    option { value: "precision-ac", "精密空调" }
                    option { value: "water-tank", "不锈钢水箱" }
                    option { value: "transformer", "干式变压器" }
                }
            }
            TextField {
                label: "设备标签".to_string(),
                test_id: "widget-label".to_string(),
                value: label.clone(),
                disabled: false,
                on_commit: {
                    let screen_id = screen_id;
                    let node = node.clone();
                    move |value: String| {
                        let mut node = (*node).clone();
                        if let Widget2D::EquipmentSymbol { label, .. } = &mut node.widget {
                            *label = value;
                        }
                        update_2d(&screen_id, node);
                    }
                },
            }
        },
        Widget2D::Backdrop { style } => rsx! {
            LabeledControl { label: "背景风格", control_id: "widget-backdrop-style",
                select {
                    id: "widget-backdrop-style",
                    class: "select-input",
                    value: backdrop_value(*style),
                    onchange: {
                        let screen_id = screen_id;
                        let node = node.clone();
                        move |event| {
                            let mut node = (*node).clone();
                            if let Widget2D::Backdrop { style } = &mut node.widget {
                                *style = parse_backdrop(&event.value());
                            }
                            update_2d(&screen_id, node);
                        }
                    },
                    option { value: "technical_grid", "技术网格" }
                    option { value: "station_section", "车站剖面" }
                    option { value: "hvac_schematic", "环控原理" }
                    option { value: "equipment_plan", "设备平面" }
                }
            }
            p { class: "kind-note", "背景由 HMI 矢量图元绘制，可随画面保存、切换或删除。" }
        },
    }
}
