use super::*;

#[component]
pub(super) fn InspectorSection(title: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "inspector-section",
            h3 { class: "inspector-section-title", "{title}" }
            {children}
        }
    }
}

#[component]
pub(super) fn NumberField(
    label: String,
    test_id: String,
    value: f32,
    disabled: bool,
    on_commit: EventHandler<f32>,
) -> Element {
    let mut draft = use_signal(|| format_number(value));
    let mut dirty = use_signal(|| false);
    let mut invalid = use_signal(|| false);
    let initial = format_number(value);
    let field_id = format!("field-{test_id}");
    let error_id = format!("error-{test_id}");
    let commit = move || {
        if disabled || !dirty() {
            return;
        }
        match draft().trim().parse::<f32>() {
            Ok(parsed) if parsed.is_finite() => {
                dirty.set(false);
                invalid.set(false);
                bridge::clear_field_error_announcement();
                on_commit.call(parsed);
            }
            _ => {
                invalid.set(true);
                bridge::announce_field_error();
            }
        }
    };
    let mut blur_commit = commit;
    let mut key_commit = commit;
    let reset = initial;

    rsx! {
        div { class: "field",
            label { r#for: "{field_id}", "{label}" }
            input {
                id: "{field_id}",
                class: if invalid() { "text-input numeric is-invalid" } else { "text-input numeric" },
                "data-testid": "{test_id}",
                aria_invalid: if invalid() { "true" } else { "false" },
                "aria-describedby": if invalid() { error_id } else { String::new() },
                value: "{draft}",
                disabled,
                oninput: move |event| {
                    draft.set(event.value());
                    dirty.set(true);
                    invalid.set(false);
                    bridge::clear_field_error_announcement();
                },
                onblur: move |_| blur_commit(),
                onkeydown: move |event| {
                    event.stop_propagation();
                    if event.key() == Key::Named(NamedKey::Enter) {
                        event.prevent_default();
                        if event.is_composing() {
                            return;
                        }
                        key_commit();
                    } else if event.key() == Key::Named(NamedKey::Escape) {
                        draft.set(reset.clone());
                        dirty.set(false);
                        invalid.set(false);
                        bridge::clear_field_error_announcement();
                    }
                },
            }
            if invalid() {
                span { id: "{error_id}", class: "field-error", "data-testid": "{error_id}", "请输入有效数值" }
            }
        }
    }
}

#[component]
pub(super) fn TextField(
    label: String,
    test_id: String,
    value: String,
    disabled: bool,
    on_commit: EventHandler<String>,
) -> Element {
    let mut draft = use_signal(|| value.clone());
    let mut dirty = use_signal(|| false);
    let initial = value;
    let field_id = format!("field-{test_id}");
    let commit = move || {
        if disabled || !dirty() {
            return;
        }
        dirty.set(false);
        on_commit.call(draft());
    };
    let mut blur_commit = commit;
    let mut key_commit = commit;
    let reset = initial;
    rsx! {
        div { class: "field",
            label { r#for: "{field_id}", "{label}" }
            input {
                id: "{field_id}",
                class: "text-input",
                "data-testid": "{test_id}",
                value: "{draft}",
                disabled,
                oninput: move |event| {
                    draft.set(event.value());
                    dirty.set(true);
                },
                onblur: move |_| blur_commit(),
                onkeydown: move |event| {
                    event.stop_propagation();
                    if event.key() == Key::Named(NamedKey::Enter) {
                        event.prevent_default();
                        if event.is_composing() {
                            return;
                        }
                        key_commit();
                    } else if event.key() == Key::Named(NamedKey::Escape) {
                        draft.set(reset.clone());
                        dirty.set(false);
                    }
                },
            }
        }
    }
}

#[component]
pub(super) fn ColorField(
    label: String,
    test_id: String,
    value: String,
    on_change: EventHandler<String>,
) -> Element {
    let field_id = format!("field-{test_id}");
    rsx! {
        div { class: "field color-field",
            label { r#for: "{field_id}", "{label}" }
            div { class: "color-control",
                input {
                    id: "{field_id}",
                    r#type: "color",
                    "data-testid": "{test_id}",
                    value: "{value}",
                    onchange: move |event| on_change.call(event.value()),
                }
                code { "{value}" }
            }
        }
    }
}

#[component]
pub(super) fn CheckField(
    label: String,
    test_id: String,
    checked: bool,
    disabled: bool,
    on_change: EventHandler<bool>,
) -> Element {
    let field_id = format!("field-{test_id}");
    rsx! {
        label { class: "check-field", r#for: "{field_id}",
            input {
                id: "{field_id}",
                r#type: "checkbox",
                "data-testid": "{test_id}",
                checked,
                disabled,
                onchange: move |event| on_change.call(event.checked()),
            }
            span { "{label}" }
        }
    }
}

#[component]
pub(super) fn LabeledControl(
    label: &'static str,
    control_id: &'static str,
    children: Element,
) -> Element {
    rsx! {
        div { class: "field",
            label { r#for: "{control_id}", "{label}" }
            {children}
        }
    }
}

#[component]
pub(super) fn TextOnly(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "field",
            span { "{label}" }
            code { class: "readonly-value", "{value}" }
        }
    }
}

#[component]
pub(super) fn AxisFields(
    labels: [&'static str; 3],
    test_ids: [&'static str; 3],
    values: [f32; 3],
    disabled: bool,
    on_commit: EventHandler<(usize, f32)>,
) -> Element {
    rsx! {
        div { class: "axis-row",
            for index in 0..3 {
                NumberField {
                    label: labels[index].to_string(),
                    test_id: test_ids[index].to_string(),
                    value: values[index],
                    disabled,
                    on_commit: move |value| on_commit.call((index, value)),
                }
            }
        }
    }
}

#[component]
pub(super) fn RangeInput(
    label: &'static str,
    test_id: &'static str,
    value: f32,
    on_commit: EventHandler<f32>,
) -> Element {
    let mut draft = use_signal(|| format_number(value));
    let initial = format_number(value);
    let field_id = format!("field-{test_id}");
    rsx! {
        div { class: "field",
            label { r#for: "{field_id}", "{label}" }
            input {
                id: "{field_id}",
                class: "text-input numeric",
                "data-testid": "{test_id}",
                value: "{draft}",
                oninput: move |event| draft.set(event.value()),
                onchange: move |_| {
                    if let Ok(parsed) = draft().trim().parse::<f32>()
                        && parsed.is_finite()
                    {
                        on_commit.call(parsed);
                    }
                },
                onkeydown: move |event| {
                    event.stop_propagation();
                    if event.key() == Key::Named(NamedKey::Escape) {
                        draft.set(initial.clone());
                    }
                },
            }
        }
    }
}
