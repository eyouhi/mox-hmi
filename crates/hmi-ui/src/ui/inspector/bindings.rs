use super::fields::RangeInput;
use super::*;

#[component]
pub(super) fn BindingsEditor(
    screen_id: String,
    node_id: String,
    bindings: Vec<Binding>,
    domain: String,
    widget: Option<Widget2D>,
) -> Element {
    let project = bridge::project();
    let tags = project.tags.clone();
    let mut draft = use_signal(|| bindings.clone());
    let mut active = use_signal(|| 0usize);
    let targets: &'static [BindingTarget] = if domain == "3d" {
        valid_targets_3d()
    } else {
        widget.as_ref().map(valid_targets).unwrap_or(&[
            BindingTarget::Text,
            BindingTarget::Color,
            BindingTarget::Visible,
        ])
    };

    let apply_screen = screen_id;
    let apply_node = node_id;
    let add_targets = targets;
    let add_tags = tags.clone();

    rsx! {
        div { class: "bindings-editor", "data-testid": "binding-list",
            onkeydown: move |event| event.stop_propagation(),
            if draft().is_empty() {
                div { class: "empty-copy", "暂无绑定。绑定后运行态会按 Tag 驱动视觉。" }
            }
            for (index, binding) in draft().iter().cloned().enumerate() {
                {
                    let tag_type = project
                        .tag(&binding.tag_id)
                        .map(|tag| tag.value_type)
                        .unwrap_or(TagValueType::Number);
                    let mappings = legal_mappings(binding.target, tag_type);
                    let project_tag = project.clone();
                    let project_target = project.clone();
                    let project_mapping = project.clone();
                    let binding_select_label = format!("选择第 {} 个绑定", index + 1);
                    let binding_tag_label = format!("绑定 {} 的 Tag", index + 1);
                    let binding_target_label = format!("绑定 {} 的目标", index + 1);
                    let binding_mapping_label = format!("绑定 {} 的映射", index + 1);
                    let binding_remove_label = format!("删除第 {} 个绑定", index + 1);
                    rsx! {
                        div {
                            key: "{index}",
                            class: if active() == index { "binding-row is-active" } else { "binding-row" },
                            div { class: "binding-row-head",
                                button {
                                    class: "binding-index",
                                    aria_label: "{binding_select_label}",
                                    aria_pressed: if active() == index { "true" } else { "false" },
                                    onclick: move |_| active.set(index),
                                    "#{index + 1}"
                                }
                                button {
                                    class: "icon-button danger tiny",
                                    "data-testid": "binding-remove-{index}",
                                    aria_label: "{binding_remove_label}",
                                    onclick: {
                                        let mut draft = draft;
                                        move |event| {
                                            event.stop_propagation();
                                            draft.write().remove(index);
                                            if active() >= draft().len() && active() > 0 {
                                                active.set(draft().len().saturating_sub(1));
                                            }
                                        }
                                    },
                                    "×"
                                }
                            }
                            select {
                                class: "select-input",
                                "data-testid": "binding-tag-{index}",
                                aria_label: "{binding_tag_label}",
                                value: "{binding.tag_id}",
                                onchange: {
                                    let mut draft = draft;
                                    move |event| {
                                        let tag_id = event.value();
                                        if let Some(tag) = project_tag.tag(&tag_id) {
                                            let mut list = draft.write();
                                            if let Some(target) = list.get_mut(index) {
                                                let next_target = if targets.contains(&target.target) { target.target } else { targets[0] };
                                                let kind = legal_mappings(next_target, tag.value_type).first().copied().unwrap_or("direct");
                                                *target = Binding {
                                                    tag_id,
                                                    target: next_target,
                                                    mapping: default_mapping_for_kind(next_target, tag, kind),
                                                };
                                            }
                                        }
                                    }
                                },
                                for tag in tags.iter() {
                                    option { value: "{tag.id}", "{tag.name} · {tag.id}" }
                                }
                            }
                            div { class: "field-grid two",
                                select {
                                    class: "select-input",
                                    "data-testid": "binding-target-{index}",
                                    aria_label: "{binding_target_label}",
                                    value: target_value(binding.target),
                                    onchange: {
                                        let mut draft = draft;
                                        move |event| {
                                            let target = parse_target(&event.value());
                                            if let Some(tag) = project_target.tag(&draft()[index].tag_id) {
                                                let kind = legal_mappings(target, tag.value_type).first().copied().unwrap_or("direct");
                                                draft.write()[index].target = target;
                                                draft.write()[index].mapping = default_mapping_for_kind(target, tag, kind);
                                            }
                                        }
                                    },
                                    for target in targets.iter().copied() {
                                        option { value: target_value(target), "{target_label(target)}" }
                                    }
                                }
                                select {
                                    class: "select-input",
                                    "data-testid": "binding-mapping-{index}",
                                    aria_label: "{binding_mapping_label}",
                                    value: mapping_value(&binding.mapping),
                                    onchange: {
                                        let mut draft = draft;
                                        move |event| {
                                            let kind = event.value();
                                            let current = draft()[index].clone();
                                            if let Some(tag) = project_mapping.tag(&current.tag_id) {
                                                draft.write()[index].mapping = default_mapping_for_kind(current.target, tag, &kind);
                                            }
                                        }
                                    },
                                    for mapping in mappings {
                                        option { value: "{mapping}", "{mapping_label_for_key(mapping)}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "binding-add-row",
                button {
                    class: "mini-button",
                    "data-testid": "binding-add",
                    disabled: tags.is_empty(),
                    onclick: move |_| {
                        let Some(tag) = add_tags.first() else { return; };
                        let target = add_targets[0];
                        let kind = legal_mappings(target, tag.value_type).first().copied().unwrap_or("direct");
                        draft.write().push(Binding {
                            tag_id: tag.id.clone(),
                            target,
                            mapping: default_mapping_for_kind(target, tag, kind),
                        });
                        active.set(draft().len().saturating_sub(1));
                    },
                    "+ 绑定"
                }
                if tags.is_empty() {
                    span { class: "hint-copy", "请先创建 Tag" }
                }
            }
            if let Some(binding) = draft().get(active()).cloned() {
                MappingFields {
                    binding,
                    on_change: move |mapping| {
                        if let Some(current) = draft.write().get_mut(active()) {
                            current.mapping = mapping;
                        }
                    },
                }
            }
            button {
                class: "mini-button primary apply-bindings",
                "data-testid": "apply-bindings",
                onclick: move |_| update_bindings(&apply_screen, &apply_node, draft()),
                "应用全部绑定"
            }
        }
    }
}

#[component]
pub(super) fn MappingFields(binding: Binding, on_change: EventHandler<BindingMapping>) -> Element {
    let mapping = binding.mapping;
    rsx! {
        div { class: "mapping-editor",
            match mapping {
                BindingMapping::Format { precision, unit } => {
                    let precision_unit = unit.clone();
                    let display_unit = unit;
                    rsx! {
                        div { class: "field-grid two",
                            label { class: "field", r#for: "binding-precision",
                                span { "精度（留空继承）" }
                                input {
                                    id: "binding-precision",
                                    class: "text-input numeric",
                                    "data-testid": "binding-precision",
                                    value: precision.map(|value| value.to_string()).unwrap_or_default(),
                                    oninput: move |event| {
                                        on_change.call(BindingMapping::Format {
                                            precision: event.value().trim().parse::<u8>().ok(),
                                            unit: precision_unit.clone(),
                                        });
                                    },
                                }
                            }
                            label { class: "field", r#for: "binding-unit",
                                span { "单位（留空继承）" }
                                input {
                                    id: "binding-unit",
                                    class: "text-input",
                                    "data-testid": "binding-unit",
                                    value: display_unit.unwrap_or_default(),
                                    oninput: move |event| {
                                        let value = event.value();
                                        on_change.call(BindingMapping::Format {
                                            precision,
                                            unit: if value.is_empty() { None } else { Some(value) },
                                        });
                                    },
                                }
                            }
                        }
                    }
                },
                BindingMapping::BoolColor { true_color, false_color } => rsx! {
                    div { class: "field-grid two",
                        label { class: "field color-field", r#for: "binding-true-color",
                            span { "True" }
                            input {
                                id: "binding-true-color",
                                r#type: "color",
                                "data-testid": "binding-true-color",
                                value: "{true_color.0}",
                                onchange: {
                                    let false_color = false_color.clone();
                                    move |event| on_change.call(BindingMapping::BoolColor {
                                        true_color: HexColor(event.value()),
                                        false_color: false_color.clone(),
                                    })
                                },
                            }
                        }
                        label { class: "field color-field", r#for: "binding-false-color",
                            span { "False" }
                            input {
                                id: "binding-false-color",
                                r#type: "color",
                                "data-testid": "binding-false-color",
                                value: "{false_color.0}",
                                onchange: {
                                    let true_color = true_color;
                                    move |event| on_change.call(BindingMapping::BoolColor {
                                        true_color: true_color.clone(),
                                        false_color: HexColor(event.value()),
                                    })
                                },
                            }
                        }
                    }
                },
                BindingMapping::ThresholdColor { thresholds } => {
                    rsx! {
                        div { class: "threshold-list",
                            for (index, stop) in thresholds.iter().cloned().enumerate() {
                                div { key: "{index}", class: "threshold-row",
                                    input {
                                        aria_label: format!("阈值 {} 的数值", index + 1),
                                        class: "text-input numeric",
                                        value: "{stop.value}",
                                        oninput: {
                                            let mut thresholds = thresholds.clone();
                                            move |event| {
                                                if let Ok(value) = event.value().parse::<f32>() {
                                                    thresholds[index].value = value;
                                                    on_change.call(BindingMapping::ThresholdColor { thresholds: thresholds.clone() });
                                                }
                                            }
                                        },
                                    }
                                    input {
                                        aria_label: format!("阈值 {} 的颜色", index + 1),
                                        r#type: "color",
                                        value: "{stop.color.0}",
                                        onchange: {
                                            let mut thresholds = thresholds.clone();
                                            move |event| {
                                                thresholds[index].color = HexColor(event.value());
                                                on_change.call(BindingMapping::ThresholdColor { thresholds: thresholds.clone() });
                                            }
                                        },
                                    }
                                    button {
                                        class: "icon-button tiny",
                                        aria_label: format!("删除阈值 {}", index + 1),
                                        disabled: thresholds.len() <= 1,
                                        onclick: {
                                            let mut thresholds = thresholds.clone();
                                            move |_| {
                                                if thresholds.len() > 1 {
                                                    thresholds.remove(index);
                                                    on_change.call(BindingMapping::ThresholdColor { thresholds: thresholds.clone() });
                                                }
                                            }
                                        },
                                        "×"
                                    }
                                }
                            }
                        }
                        button {
                            class: "mini-button",
                            disabled: thresholds.len() >= 8,
                            onclick: {
                                let mut thresholds = thresholds;
                                move |_| {
                                    thresholds.push(hmi_core::ThresholdStop {
                                        value: thresholds.last().map(|stop| stop.value + 1.0).unwrap_or(0.0),
                                        color: HexColor("#37e6d4".to_string()),
                                    });
                                    on_change.call(BindingMapping::ThresholdColor { thresholds: thresholds.clone() });
                                }
                            },
                            "+ 阈值"
                        }
                    }
                }
                BindingMapping::Range { input_min, input_max, output_min, output_max, clamp } => rsx! {
                    div { class: "field-grid two",
                        RangeInput { label: "输入最小", test_id: "binding-range-input-min", value: input_min, on_commit: move |value| on_change.call(BindingMapping::Range { input_min: value, input_max, output_min, output_max, clamp }) }
                        RangeInput { label: "输入最大", test_id: "binding-range-input-max", value: input_max, on_commit: move |value| on_change.call(BindingMapping::Range { input_min, input_max: value, output_min, output_max, clamp }) }
                        RangeInput { label: "输出最小", test_id: "binding-range-output-min", value: output_min, on_commit: move |value| on_change.call(BindingMapping::Range { input_min, input_max, output_min: value, output_max, clamp }) }
                        RangeInput { label: "输出最大", test_id: "binding-range-output-max", value: output_max, on_commit: move |value| on_change.call(BindingMapping::Range { input_min, input_max, output_min, output_max: value, clamp }) }
                    }
                    label { class: "check-field", r#for: "binding-range-clamp",
                        input {
                            id: "binding-range-clamp",
                            r#type: "checkbox",
                            "data-testid": "binding-range-clamp",
                            checked: clamp,
                            onchange: move |event| on_change.call(BindingMapping::Range { input_min, input_max, output_min, output_max, clamp: event.checked() }),
                        }
                        span { "超范围钳制" }
                    }
                },
                BindingMapping::Direct => rsx! {
                    div { class: "hint-copy", "直接映射，无需额外参数。" }
                },
            }
        }
    }
}

pub(super) fn target_value(target: BindingTarget) -> &'static str {
    match target {
        BindingTarget::Text => "text",
        BindingTarget::Color => "color",
        BindingTarget::Visible => "visible",
        BindingTarget::Progress => "progress",
        BindingTarget::RotationSpeed => "rotation_speed",
    }
}

pub(super) fn parse_target(value: &str) -> BindingTarget {
    match value {
        "color" => BindingTarget::Color,
        "visible" => BindingTarget::Visible,
        "progress" => BindingTarget::Progress,
        "rotation_speed" => BindingTarget::RotationSpeed,
        _ => BindingTarget::Text,
    }
}

pub(super) fn mapping_value(mapping: &BindingMapping) -> &'static str {
    match mapping {
        BindingMapping::Format { .. } => "format",
        BindingMapping::BoolColor { .. } => "bool_color",
        BindingMapping::ThresholdColor { .. } => "threshold_color",
        BindingMapping::Range { .. } => "range",
        BindingMapping::Direct => "direct",
    }
}

pub(super) fn mapping_label_for_key(key: &str) -> &'static str {
    match key {
        "format" => "格式化",
        "bool_color" => "布尔颜色",
        "threshold_color" => "阈值颜色",
        "range" => "范围映射",
        _ => "直接",
    }
}
