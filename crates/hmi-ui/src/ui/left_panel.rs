use super::common::{
    Chevron, chevron_icon, execute_command, focus_canvas, format_hmi_error, report_error,
    sanitize_test_id,
};
use crate::bridge;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::html::{MountedData, ScrollBehavior};
use dioxus::prelude::*;
use hmi_core::{
    Binding, BindingMapping, BindingTarget, EditorCommand, Screen, SimulatorKind, TagDefinition,
    TagValue, TagValueType,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeftWorkspace {
    Content,
    Data,
}

#[component]
pub fn LeftPanel() -> Element {
    let _ = bridge::DOCUMENT_REVISION();
    let _ = bridge::ACTIVE_SCREEN();
    let _ = bridge::SELECTED_NODE();
    let mut workspace = use_signal(|| LeftWorkspace::Content);
    let tag_count = bridge::tag_definitions().len();
    rsx! {
        aside { class: "left-panel", "data-testid": "left-panel", aria_label: "工程结构",
            ScreenTree {}
            div {
                class: "left-workspace-tabs",
                role: "group",
                aria_label: "左侧工作区",
                button {
                    class: if workspace() == LeftWorkspace::Content { "left-workspace-tab is-active" } else { "left-workspace-tab" },
                    r#type: "button",
                    "data-testid": "left-tab-content",
                    aria_pressed: if workspace() == LeftWorkspace::Content { "true" } else { "false" },
                    onclick: move |_| workspace.set(LeftWorkspace::Content),
                    "组件库"
                }
                button {
                    class: if workspace() == LeftWorkspace::Data { "left-workspace-tab is-active" } else { "left-workspace-tab" },
                    r#type: "button",
                    "data-testid": "left-tab-data",
                    aria_pressed: if workspace() == LeftWorkspace::Data { "true" } else { "false" },
                    onclick: move |_| workspace.set(LeftWorkspace::Data),
                    "数据点位"
                    span { class: "workspace-tab-count", "{tag_count}" }
                }
            }
            if workspace() == LeftWorkspace::Content {
                ComponentPalette {}
            } else {
                TagPanel {}
            }
        }
    }
}

#[component]
fn ScreenTree() -> Element {
    let _ = bridge::DOCUMENT_REVISION();
    let project = bridge::project();
    let active_id = bridge::active_screen().unwrap_or_else(|| project.startup_screen.clone());
    let selected = bridge::selected_nodes();
    let mut renaming = use_signal(|| false);
    let mut name_draft = use_signal(String::new);
    let mut creating_screen = use_signal(|| false);
    let mut list_mounted = use_signal(|| None::<Rc<MountedData>>);
    let mut screen_list_mounted = use_signal(|| None::<Rc<MountedData>>);
    let mut node_mount_revision = use_signal(|| 0u64);
    let mut screen_mount_revision = use_signal(|| 0u64);
    let row_mounted = use_hook(|| {
        Rc::new(RefCell::new(
            HashMap::<(String, String), Rc<MountedData>>::new(),
        ))
    });
    let screen_tab_mounted =
        use_hook(|| Rc::new(RefCell::new(HashMap::<String, Rc<MountedData>>::new())));
    let active_screen = project.screen(&active_id).cloned();
    let active_name = active_screen
        .as_ref()
        .map(|screen| screen.name().to_string())
        .unwrap_or_default();
    let active_nodes: Vec<(String, String, bool)> = match active_screen.as_ref() {
        Some(Screen::TwoD { nodes, .. }) => nodes
            .iter()
            .map(|node| (node.id.clone(), node.name.clone(), node.locked))
            .collect(),
        Some(Screen::ThreeD { nodes, .. }) => nodes
            .iter()
            .map(|node| (node.id.clone(), node.name.clone(), node.locked))
            .collect(),
        None => Vec::new(),
    };
    let first_node_id = active_nodes.first().map(|(node_id, ..)| node_id.clone());
    let first_screen_id = project
        .screens
        .first()
        .map(|screen| screen.id().to_string());
    let active_node_count = active_nodes.len();

    let effect_rows = Rc::clone(&row_mounted);
    use_effect(move || {
        let _selection_revision = bridge::SELECTION_REVISION();
        let _document_revision = bridge::DOCUMENT_REVISION();
        let _mount_revision = node_mount_revision();
        let Some(selected) = bridge::SELECTED_NODE() else {
            return;
        };
        let Some(container) = list_mounted.read().clone() else {
            return;
        };
        let project = bridge::project();
        let screen_id = bridge::active_screen().unwrap_or_else(|| project.startup_screen.clone());
        let Some(first_node_id) = project.screen(&screen_id).and_then(|screen| match screen {
            Screen::TwoD { nodes, .. } => nodes.first().map(|node| node.id.clone()),
            Screen::ThreeD { nodes, .. } => nodes.first().map(|node| node.id.clone()),
        }) else {
            return;
        };
        let rows = effect_rows.borrow();
        let Some(row) = rows.get(&(screen_id.clone(), selected)).cloned() else {
            return;
        };
        let Some(anchor) = rows.get(&(screen_id, first_node_id)).cloned() else {
            return;
        };
        drop(rows);
        reveal_scroll_row(container, anchor, row);
    });

    let effect_tabs = Rc::clone(&screen_tab_mounted);
    use_effect(move || {
        let _selection_revision = bridge::SELECTION_REVISION();
        let _document_revision = bridge::DOCUMENT_REVISION();
        let _mount_revision = screen_mount_revision();
        let Some(active) = bridge::ACTIVE_SCREEN() else {
            return;
        };
        let Some(container) = screen_list_mounted.read().clone() else {
            return;
        };
        let Some(first_screen_id) = bridge::project()
            .screens
            .first()
            .map(|screen| screen.id().to_string())
        else {
            return;
        };
        let tabs = effect_tabs.borrow();
        let Some(tab) = tabs.get(&active).cloned() else {
            return;
        };
        let Some(anchor) = tabs.get(&first_screen_id).cloned() else {
            return;
        };
        drop(tabs);
        reveal_scroll_row(container, anchor, tab);
    });

    rsx! {
        section { class: "panel-section screen-section", "data-testid": "screen-tree",
            div { class: "section-heading",
                div {
                    div { class: "eyebrow", "工程结构" }
                    h2 { class: "section-title", "画面" }
                }
                div { class: "section-actions",
                    button {
                        class: "icon-button panel-collapse-button",
                        "data-testid": "left-panel-collapse",
                        title: "收起工程结构 ⌘B",
                        aria_label: "收起工程结构",
                        aria_expanded: "true",
                        aria_keyshortcuts: "Meta+B Control+B",
                        onclick: move |_| bridge::set_left_panel_collapsed(true),
                        {chevron_icon(Chevron::Left)}
                    }
                    button {
                        class: "icon-button",
                        title: "新增画面",
                        aria_label: "新增画面",
                        "data-testid": "add-screen",
                        aria_expanded: if creating_screen() { "true" } else { "false" },
                        onclick: move |_| creating_screen.set(!creating_screen()),
                        "+"
                    }
                    button {
                        class: "icon-button",
                        title: "重命名画面",
                        aria_label: "重命名画面",
                        onclick: move |_| {
                            name_draft.set(active_name.clone());
                            renaming.set(true);
                        },
                        "改"
                    }
                    button {
                        class: "icon-button danger",
                        title: "删除画面",
                        aria_label: "删除画面",
                        onclick: move |_| delete_screen(&active_id),
                        "删"
                    }
                }
            }

            if creating_screen() {
                div {
                    class: "screen-create-menu",
                    role: "group",
                    aria_label: "选择画面类型",
                    button {
                        class: "screen-create-option",
                        "data-testid": "add-screen-2d",
                        onclick: move |_| {
                            creating_screen.set(false);
                            add_screen(false);
                        },
                        span { class: "screen-create-mark", "2D" }
                        span {
                            strong { "空白 2D 画面" }
                            small { "工艺图、仪表、按钮" }
                        }
                    }
                    button {
                        class: "screen-create-option",
                        "data-testid": "add-screen-3d",
                        onclick: move |_| {
                            creating_screen.set(false);
                            add_screen(true);
                        },
                        span { class: "screen-create-mark", "3D" }
                        span {
                            strong { "3D 机房画面" }
                            small { "设备、管线、数字孪生" }
                        }
                    }
                }
            }

            if renaming() {
                div { class: "inline-editor",
                    input {
                        id: "screen-name-input",
                        class: "text-input",
                        aria_label: "画面名称",
                        value: "{name_draft}",
                        autofocus: true,
                        oninput: move |event| name_draft.set(event.value()),
                        onkeydown: {
                            let active_id = active_id.clone();
                            move |event| {
                                event.stop_propagation();
                                if event.key() == Key::Named(NamedKey::Enter) {
                                    event.prevent_default();
                                    if event.is_composing() {
                                        return;
                                    }
                                    if rename_screen(&active_id, name_draft().trim()) {
                                        renaming.set(false);
                                    }
                                } else if event.key() == Key::Named(NamedKey::Escape) {
                                    renaming.set(false);
                                }
                            }
                        },
                    }
                    button {
                        class: "mini-button",
                        onclick: {
                            let active_id = active_id.clone();
                            move |_| {
                                if rename_screen(&active_id, name_draft().trim()) {
                                    renaming.set(false);
                                }
                            }
                        },
                        "确定"
                    }
                    button {
                        class: "mini-button ghost",
                        onclick: move |_| renaming.set(false),
                        "取消"
                    }
                }
            }

            nav {
                class: "screen-list",
                aria_label: "画面切换",
                onmounted: move |event| screen_list_mounted.set(Some(event.data())),
                for screen in project.screens.iter() {
                    {
                        let screen_id = screen.id().to_string();
                        let test_id = format!("screen-tab-{}", sanitize_test_id(&screen_id));
                        let is_active = screen_id == active_id;
                        let kind = if screen.is_two_d() { "2D" } else { "3D" };
                        let mount_id = screen_id.clone();
                        let anchor_id = first_screen_id.clone();
                        let tab_mounted = Rc::clone(&screen_tab_mounted);
                        rsx! {
                            button {
                                key: "{screen_id}",
                                class: if is_active { "screen-tab is-active" } else { "screen-tab" },
                                aria_current: if is_active { "page" } else { "false" },
                                "data-testid": "{test_id}",
                                onmounted: {
                                    let mount_id = mount_id.clone();
                                    let anchor_id = anchor_id.clone();
                                    let tab_mounted = Rc::clone(&tab_mounted);
                                    move |event| {
                                        let mounted = event.data();
                                        tab_mounted
                                            .borrow_mut()
                                            .insert(mount_id.clone(), mounted);
                                        if bridge::active_screen().as_deref() == Some(mount_id.as_str())
                                            || anchor_id.as_deref() == Some(mount_id.as_str())
                                        {
                                            *screen_mount_revision.write() += 1;
                                        }
                                    }
                                },
                                onclick: {
                                    let screen_id = screen_id.clone();
                                    move |_| bridge::select_screen(&screen_id)
                                },
                                span { class: "screen-kind", "{kind}" }
                                span { class: "screen-name", "{screen.name()}" }
                            }
                        }
                    }
                }
            }

            div { class: "node-list-heading",
                span { class: "eyebrow", "当前画面节点" }
                span { class: "node-count", "{active_node_count}" }
            }
            ul {
                key: "{active_id}",
                class: "node-list",
                "data-testid": "node-list",
                onmounted: move |event| list_mounted.set(Some(event.data())),
                if active_nodes.is_empty() {
                    li { class: "empty-copy", "当前画面没有节点" }
                }
                for (node_id, name, locked) in active_nodes {
                    {
                        let test_id = format!("node-row-{}", sanitize_test_id(&node_id));
                        let is_selected = selected.contains(&node_id);
                        let mount_id = node_id.clone();
                        let row_mounted = Rc::clone(&row_mounted);
                        let anchor_id = first_node_id.clone();
                        let row_screen_id = active_id.clone();
                        rsx! {
                            li {
                                key: "{node_id}",
                                button {
                                    class: if is_selected { "node-row is-active" } else { "node-row" },
                                    "data-testid": "{test_id}",
                                    onmounted: {
                                        let mount_id = mount_id.clone();
                                        let anchor_id = anchor_id.clone();
                                        let row_screen_id = row_screen_id.clone();
                                        move |event| {
                                            let mounted = event.data();
                                            row_mounted
                                                .borrow_mut()
                                                .insert((row_screen_id.clone(), mount_id.clone()), mounted);
                                            if anchor_id.as_deref() == Some(mount_id.as_str())
                                                || bridge::selected_node().as_deref() == Some(mount_id.as_str())
                                            {
                                                *node_mount_revision.write() += 1;
                                            }
                                        }
                                    },
                                    onclick: {
                                        let node_id = node_id.clone();
                                        move |event| {
                                            let modifiers = event.modifiers();
                                            if modifiers.shift() || modifiers.ctrl() || modifiers.meta() {
                                                bridge::toggle_node_selection(&node_id);
                                            } else {
                                                bridge::select_node(Some(node_id.clone()));
                                            }
                                            focus_canvas();
                                        }
                                    },
                                    span { class: "node-dot", aria_hidden: "true" }
                                    span { class: "node-label", "{name}" }
                                    if locked {
                                        span { class: "lock-mark", "锁" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn reveal_scroll_row(container: Rc<MountedData>, anchor: Rc<MountedData>, row: Rc<MountedData>) {
    spawn(async move {
        let (Ok(container_rect), Ok(anchor_rect), Ok(row_rect), Ok(offset)) = (
            container.get_client_rect().await,
            anchor.get_client_rect().await,
            row.get_client_rect().await,
            container.get_scroll_offset().await,
        ) else {
            return;
        };
        // The anchor is the first row in the scroll content, so the difference between the two
        // client rects is the target row's position in content coordinates. Using the container
        // rect directly would double-count its scroll offset in Blitz.
        let content_top = row_rect.origin.y - anchor_rect.origin.y;
        let max_scroll = match container.get_scroll_size().await {
            // Blitz native reports the scrollable overflow here, while the web backend reports
            // the full content height. Using it as the upper bound works for both; `scroll`
            // performs the final platform clamp.
            Ok(size) => size.height.max(0.0),
            Err(_) => f64::INFINITY,
        };
        let Some(target_y) = scroll_target_for_row(
            offset.y,
            container_rect.size.height,
            content_top,
            row_rect.size.height,
            max_scroll,
        ) else {
            return;
        };
        let _ = container
            .scroll(
                PixelsVector2D::new(offset.x, target_y),
                ScrollBehavior::Instant,
            )
            .await;
    });
}

fn scroll_target_for_row(
    offset_y: f64,
    viewport_height: f64,
    content_top: f64,
    row_height: f64,
    max_scroll: f64,
) -> Option<f64> {
    let margin = 4.0;
    let content_bottom = content_top + row_height;
    let visible_top = offset_y + margin;
    let visible_bottom = offset_y + viewport_height - margin;
    if content_top >= visible_top && content_bottom <= visible_bottom {
        return None;
    }
    let target = if content_top < visible_top {
        content_top - margin
    } else {
        content_bottom - viewport_height + margin
    };
    Some(target.clamp(0.0, max_scroll))
}

fn rename_screen(active_id: &str, name: &str) -> bool {
    if name.is_empty() {
        bridge::set_notice(bridge::NoticeLevel::Warning, "画面名称不能为空");
        return false;
    }
    match bridge::execute(EditorCommand::RenameScreen {
        screen_id: active_id.to_string(),
        name: name.to_string(),
    }) {
        Ok(_) => {
            bridge::set_notice(bridge::NoticeLevel::Info, "画面已重命名");
            true
        }
        Err(error) => {
            report_error(error);
            false
        }
    }
}

fn add_screen(three_d: bool) {
    match bridge::create_screen(three_d) {
        Ok(_) => focus_canvas(),
        Err(error) => bridge::set_notice(bridge::NoticeLevel::Error, error),
    }
}

fn delete_screen(active_id: &str) {
    let project = bridge::project();
    if project.screens.len() <= 1 {
        bridge::set_notice(bridge::NoticeLevel::Warning, "工程至少需要保留一个画面");
        return;
    }
    let next = project
        .screens
        .iter()
        .find(|screen| screen.id() != active_id)
        .map(|screen| screen.id().to_string());
    match bridge::execute(EditorCommand::DeleteScreen {
        screen_id: active_id.to_string(),
        new_startup: next.clone(),
    }) {
        Ok(_) => {
            if let Some(next) = next {
                bridge::select_screen(&next);
            }
        }
        Err(error) => report_error(error),
    }
}

#[component]
fn ComponentPalette() -> Element {
    let _ = bridge::DOCUMENT_REVISION();
    let _ = bridge::ACTIVE_SCREEN();
    let _ = bridge::GAMEPAD_STATUS();
    let active_id = bridge::active_screen();
    let is_two_d = bridge::with_project(|project| {
        let active_id = active_id.unwrap_or_else(|| project.startup_screen.clone());
        project
            .screen(&active_id)
            .is_some_and(|screen| screen.is_two_d())
    })
    .unwrap_or(true);
    let gamepad_connected = bridge::gamepad_status().connected;

    rsx! {
        section { class: "panel-section palette-section", "data-testid": "component-palette",
            div { class: "section-heading compact",
                div {
                    div { class: "eyebrow", "组件库" }
                    h2 { class: "section-title",
                        if is_two_d { "2D 图元 · 24" } else { "3D 设备 · 18" }
                    }
                }
            }
            if is_two_d {
                PaletteCategory { label: "基础图元" }
                div { class: "palette-grid",
                    PaletteButton { test_id: "add-panel", label: "面板", glyph: "▦", kind: "panel" }
                    PaletteButton { test_id: "add-label", label: "文本", glyph: "T", kind: "label" }
                    PaletteButton { test_id: "add-value-card", label: "数值卡", glyph: "123", kind: "value-card" }
                    PaletteButton { test_id: "add-status-lamp", label: "状态灯", glyph: "●", kind: "status-lamp" }
                    PaletteButton { test_id: "add-bar-gauge", label: "仪表条", glyph: "▤", kind: "bar-gauge" }
                    PaletteButton { test_id: "add-button", label: "按钮", glyph: "◉", kind: "button" }
                    PaletteButton { test_id: "add-page-link", label: "页面跳转", glyph: "↗", kind: "page-link" }
                    PaletteButton { test_id: "add-pipe", label: "管线", glyph: "┄", kind: "pipe" }
                }
                PaletteCategory { label: "暖通空调" }
                div { class: "palette-grid",
                    PaletteButton { test_id: "add-equipment-symbol", label: "风机", glyph: "◇", kind: "equipment" }
                    PaletteButton { test_id: "add-2d-ahu", label: "AHU", glyph: "▩", kind: "ahu" }
                    PaletteButton { test_id: "add-2d-precision-ac", label: "精密空调", glyph: "▥", kind: "precision-ac" }
                    PaletteButton { test_id: "add-2d-air-curtain", label: "风幕机", glyph: "≡", kind: "air-curtain" }
                    PaletteButton { test_id: "add-2d-chiller", label: "冷机", glyph: "▥", kind: "chiller" }
                    PaletteButton { test_id: "add-2d-cooling-tower", label: "冷却塔", glyph: "⌂", kind: "cooling-tower" }
                    PaletteButton { test_id: "add-2d-heat-exchanger", label: "换热器", glyph: "≋", kind: "heat-exchanger" }
                    PaletteButton { test_id: "add-2d-valve", label: "阀门", glyph: "◈", kind: "valve" }
                }
                PaletteCategory { label: "水系统" }
                div { class: "palette-grid",
                    PaletteButton { test_id: "add-2d-pump", label: "水泵", glyph: "⊙", kind: "pump" }
                    PaletteButton { test_id: "add-2d-water-tank", label: "不锈钢水箱", glyph: "◍", kind: "water-tank" }
                }
                PaletteCategory { label: "电气 · 消防 · 通行" }
                div { class: "palette-grid",
                    PaletteButton { test_id: "add-2d-control-cabinet", label: "控制柜", glyph: "▤", kind: "control-cabinet" }
                    PaletteButton { test_id: "add-2d-transformer", label: "变压器", glyph: "⊞", kind: "transformer" }
                    PaletteButton { test_id: "add-2d-smoke-detector", label: "烟感", glyph: "◎", kind: "smoke-detector" }
                    PaletteButton { test_id: "add-2d-manual-call-point", label: "手报", glyph: "▣", kind: "manual-call-point" }
                    PaletteButton { test_id: "add-2d-fire-hydrant", label: "消火栓", glyph: "◧", kind: "fire-hydrant" }
                    PaletteButton { test_id: "add-2d-turnstile", label: "闸机", glyph: "◫", kind: "turnstile" }
                }
            } else {
                PaletteCategory { label: "暖通空调" }
                div { class: "palette-grid",
                    PaletteButton { test_id: "add-ahu", label: "AHU", glyph: "▣", kind: "ahu" }
                    PaletteButton { test_id: "add-fan", label: "风机", glyph: "◌", kind: "fan" }
                    PaletteButton { test_id: "add-precision-ac", label: "精密空调", glyph: "▥", kind: "precision-ac" }
                    PaletteButton { test_id: "add-air-curtain", label: "风幕机", glyph: "≡", kind: "air-curtain" }
                    PaletteButton { test_id: "add-chiller", label: "冷机", glyph: "▥", kind: "chiller" }
                    PaletteButton { test_id: "add-cooling-tower", label: "冷却塔", glyph: "⌂", kind: "cooling-tower" }
                    PaletteButton { test_id: "add-heat-exchanger", label: "换热器", glyph: "≋", kind: "heat-exchanger" }
                    PaletteButton { test_id: "add-duct", label: "风管", glyph: "▤", kind: "duct" }
                }
                PaletteCategory { label: "水系统" }
                div { class: "palette-grid",
                    PaletteButton { test_id: "add-pump", label: "水泵", glyph: "⊙", kind: "pump" }
                    PaletteButton { test_id: "add-pipe-3d", label: "水管", glyph: "━", kind: "pipe-3d" }
                    PaletteButton { test_id: "add-valve", label: "阀门", glyph: "◎", kind: "valve" }
                    PaletteButton { test_id: "add-water-tank", label: "不锈钢水箱", glyph: "◍", kind: "water-tank" }
                }
                PaletteCategory { label: "电气 · 消防 · 通行" }
                div { class: "palette-grid",
                    PaletteButton { test_id: "add-control-cabinet", label: "控制柜", glyph: "▤", kind: "control-cabinet" }
                    PaletteButton { test_id: "add-transformer", label: "变压器", glyph: "⊞", kind: "transformer" }
                    PaletteButton { test_id: "add-smoke-detector", label: "烟感", glyph: "◎", kind: "smoke-detector" }
                    PaletteButton { test_id: "add-manual-call-point", label: "手报", glyph: "▣", kind: "manual-call-point" }
                    PaletteButton { test_id: "add-fire-hydrant", label: "消火栓", glyph: "◧", kind: "fire-hydrant" }
                    PaletteButton { test_id: "add-turnstile", label: "闸机", glyph: "◫", kind: "turnstile" }
                }
            }
            if gamepad_connected {
                p { class: "panel-gamepad-hint", "手柄：Options → 添加组件，↑↓ 选择，× 添加" }
            }
        }
    }
}

#[component]
fn PaletteCategory(label: &'static str) -> Element {
    rsx! {
        div { class: "palette-category",
            span { "{label}" }
        }
    }
}

#[component]
fn PaletteButton(
    test_id: &'static str,
    label: &'static str,
    glyph: &'static str,
    kind: &'static str,
) -> Element {
    rsx! {
        button {
            class: "palette-button",
            "data-testid": "{test_id}",
            title: "添加{label}",
            onclick: move |_| add_node(kind),
            span { class: "palette-glyph", aria_hidden: "true", "{glyph}" }
            span { "{label}" }
        }
    }
}

fn add_node(kind: &str) {
    match bridge::add_palette_node(kind) {
        Ok(_) => focus_canvas(),
        Err(error) => bridge::set_notice(bridge::NoticeLevel::Error, error),
    }
}

#[component]
fn TagPanel() -> Element {
    let _ = bridge::DOCUMENT_REVISION();
    let _ = bridge::TAG_REVISION();
    let _ = bridge::GAMEPAD_STATUS();
    // 4 Hz 刷新只需要 Tag 定义与快照，不克隆画面节点。
    let tags = bridge::tag_definitions();
    let snapshot = bridge::tag_snapshot();
    let selected_tag = bridge::SELECTED_TAG();
    let gamepad_connected = bridge::gamepad_status().connected;

    rsx! {
        section { class: "panel-section tag-section", "data-testid": "tag-list",
            div { class: "section-heading compact",
                div {
                    div { class: "eyebrow", "数据字典" }
                    h2 { class: "section-title", "Tags · {tags.len()}" }
                }
                button {
                    class: "mini-button",
                    "data-testid": "add-tag",
                    onclick: move |_| {
                        let id = next_tag_id(&bridge::tag_definitions());
                        let tag = TagDefinition {
                            id: id.clone(),
                            name: "新 Tag".to_string(),
                            value_type: TagValueType::Number,
                            unit: String::new(),
                            min: Some(0.0),
                            max: Some(100.0),
                            precision: 0,
                            initial: TagValue::Number(0.0),
                            writable: false,
                            simulator: SimulatorKind::Constant,
                        };
                        match bridge::execute(EditorCommand::AddTag { tag }) {
                            Ok(_) => *bridge::SELECTED_TAG.write() = Some(id),
                            Err(error) => report_error(error),
                        }
                    },
                    "+ Tag"
                }
            }
            if gamepad_connected {
                p { class: "panel-gamepad-hint", "手柄：Options → 数据字典，可浏览并选中 Tag" }
            }
            ul { class: "tag-rows",
                for tag in tags.iter() {
                    {
                        let tag_id = tag.id.clone();
                        let row_id = format!("tag-row-{}", sanitize_test_id(&tag_id));
                        let is_selected = selected_tag.as_deref() == Some(tag_id.as_str());
                        let value = snapshot
                            .get(&tag_id)
                            .map(|value| value.display_text())
                            .unwrap_or_else(|| "—".to_string());
                        rsx! {
                            li {
                                key: "{tag_id}",
                                button {
                                    class: if is_selected { "tag-row is-active" } else { "tag-row" },
                                    "data-testid": "{row_id}",
                                    onclick: {
                                        let tag_id = tag_id.clone();
                                        move |_| *bridge::SELECTED_TAG.write() = Some(tag_id.clone())
                                    },
                                    span { class: "tag-name", "{tag.name}" }
                                    span { class: "tag-value", "{value}" }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(tag_id) = selected_tag {
                if let Some(tag) = tags.iter().find(|tag| tag.id == tag_id).cloned() {
                    TagEditor {
                        key: "{tag.id}-{bridge::DOCUMENT_REVISION()}",
                        tag,
                        on_deleted: move |_| *bridge::SELECTED_TAG.write() = None,
                    }
                }
            }
        }
    }
}

fn next_tag_id(tags: &[TagDefinition]) -> String {
    for index in 1..=10_000 {
        let candidate = format!("bas.custom.{index}");
        if tags.iter().all(|tag| tag.id != candidate) {
            return candidate;
        }
    }
    "bas.custom.new".to_string()
}

#[component]
fn TagEditor(tag: TagDefinition, on_deleted: EventHandler<()>) -> Element {
    let mut name = use_signal(|| tag.name.clone());
    let mut unit = use_signal(|| tag.unit.clone());
    let mut min = use_signal(|| tag.min.map(|value| value.to_string()).unwrap_or_default());
    let mut max = use_signal(|| tag.max.map(|value| value.to_string()).unwrap_or_default());
    let mut precision = use_signal(|| tag.precision.to_string());
    let mut writable = use_signal(|| tag.writable);
    let mut simulator = use_signal(|| tag.simulator);
    let mut initial = use_signal(|| match &tag.initial {
        TagValue::Number(value) => value.to_string(),
        TagValue::Bool(value) => value.to_string(),
        TagValue::Enum(value) => value.clone(),
    });
    let tag_id = tag.id.clone();
    let tag_type = tag.value_type;

    let apply = {
        let tag_id = tag_id.clone();
        move |_| {
            let min_value = if tag_type == TagValueType::Number || !min().trim().is_empty() {
                match min().trim().parse::<f32>() {
                    Ok(value) if value.is_finite() => Some(value),
                    _ => {
                        bridge::set_notice(bridge::NoticeLevel::Error, "Tag min 必须是有限数值");
                        return;
                    }
                }
            } else {
                None
            };
            let max_value = if tag_type == TagValueType::Number || !max().trim().is_empty() {
                match max().trim().parse::<f32>() {
                    Ok(value) if value.is_finite() => Some(value),
                    _ => {
                        bridge::set_notice(bridge::NoticeLevel::Error, "Tag max 必须是有限数值");
                        return;
                    }
                }
            } else {
                None
            };
            let Ok(precision_value) = precision().parse::<u8>() else {
                bridge::set_notice(
                    bridge::NoticeLevel::Error,
                    "Tag precision 必须是 0–6 的整数",
                );
                return;
            };
            let initial_value = match tag_type {
                TagValueType::Number => match initial().trim().parse::<f32>() {
                    Ok(value) if value.is_finite() => TagValue::Number(value),
                    _ => {
                        bridge::set_notice(bridge::NoticeLevel::Error, "Tag 初始值必须是有限数值");
                        return;
                    }
                },
                TagValueType::Bool => match initial().trim() {
                    "true" | "运行" => TagValue::Bool(true),
                    "false" | "停止" => TagValue::Bool(false),
                    _ => {
                        bridge::set_notice(
                            bridge::NoticeLevel::Error,
                            "Bool 初始值使用 true/false 或 运行/停止",
                        );
                        return;
                    }
                },
                TagValueType::Enum => TagValue::Enum(initial()),
            };
            let updated = TagDefinition {
                id: tag_id.clone(),
                name: name().trim().to_string(),
                value_type: tag_type,
                unit: unit().trim().to_string(),
                min: min_value,
                max: max_value,
                precision: precision_value,
                initial: initial_value,
                writable: writable(),
                simulator: simulator(),
            };
            execute_command(
                EditorCommand::UpdateTag { tag: updated },
                Some("Tag 已更新"),
            );
        }
    };

    let delete = {
        let tag_id = tag_id.clone();
        move |_| match bridge::execute(EditorCommand::DeleteTag {
            tag_id: tag_id.clone(),
        }) {
            Ok(_) => on_deleted.call(()),
            Err(error) => bridge::set_notice(bridge::NoticeLevel::Error, format_hmi_error(&error)),
        }
    };

    let simulators: &[SimulatorKind] = match tag_type {
        TagValueType::Number => &[
            SimulatorKind::Constant,
            SimulatorKind::Sine,
            SimulatorKind::Step,
            SimulatorKind::RandomWalk,
            SimulatorKind::Manual,
        ],
        TagValueType::Bool => &[
            SimulatorKind::Constant,
            SimulatorKind::Pulse,
            SimulatorKind::Manual,
        ],
        TagValueType::Enum => &[SimulatorKind::Constant, SimulatorKind::Manual],
    };

    rsx! {
        div {
            class: "sub-editor tag-editor",
            onkeydown: move |event| event.stop_propagation(),
            div { class: "sub-editor-head",
                div {
                    div { class: "eyebrow", "Tag 编辑器" }
                    code { class: "id-chip", "{tag_id}" }
                }
            }
            label { class: "field", r#for: "tag-name-input",
                span { "名称" }
                input {
                    id: "tag-name-input",
                    class: "text-input",
                    "data-testid": "tag-name",
                    value: "{name}",
                    oninput: move |event| name.set(event.value()),
                }
            }
            div { class: "field-grid two",
                label { class: "field", r#for: "tag-unit-input",
                    span { "单位" }
                    input {
                        id: "tag-unit-input",
                        class: "text-input",
                        "data-testid": "tag-unit",
                        value: "{unit}",
                        oninput: move |event| unit.set(event.value()),
                    }
                }
                label { class: "field", r#for: "tag-precision-input",
                    span { "精度" }
                    input {
                        id: "tag-precision-input",
                        class: "text-input numeric",
                        r#type: "number",
                        min: "0",
                        max: "6",
                        "data-testid": "tag-precision",
                        value: "{precision}",
                        oninput: move |event| precision.set(event.value()),
                    }
                }
                label { class: "field", r#for: "tag-min-input",
                    span { "最小值" }
                    input {
                        id: "tag-min-input",
                        class: "text-input numeric",
                        "data-testid": "tag-min",
                        value: "{min}",
                        oninput: move |event| min.set(event.value()),
                    }
                }
                label { class: "field", r#for: "tag-max-input",
                    span { "最大值" }
                    input {
                        id: "tag-max-input",
                        class: "text-input numeric",
                        "data-testid": "tag-max",
                        value: "{max}",
                        oninput: move |event| max.set(event.value()),
                    }
                }
            }
            label { class: "field", r#for: "tag-initial-input",
                span { "初始值" }
                input {
                    id: "tag-initial-input",
                    class: "text-input",
                    "data-testid": "tag-initial",
                    value: "{initial}",
                    oninput: move |event| initial.set(event.value()),
                }
            }
            label { class: "field", r#for: "tag-simulator-input",
                span { "仿真器" }
                select {
                    id: "tag-simulator-input",
                    class: "select-input",
                    "data-testid": "tag-simulator",
                    value: simulator_value(simulator()),
                    onchange: move |event| simulator.set(parse_simulator(&event.value())),
                    for option in simulators {
                        option {
                            value: simulator_value(*option),
                            selected: simulator() == *option,
                            "{simulator_label(*option)}"
                        }
                    }
                }
            }
            label { class: "check-field", r#for: "tag-writable-input",
                input {
                    id: "tag-writable-input",
                    r#type: "checkbox",
                    "data-testid": "tag-writable",
                    checked: writable(),
                    onchange: move |event| writable.set(event.checked()),
                }
                span { "允许运行态写入" }
            }
            div { class: "sub-editor-actions",
                button { class: "mini-button primary", "data-testid": "apply-tag", onclick: apply, "应用 Tag" }
                button { class: "mini-button danger", "data-testid": "delete-tag", onclick: delete, "删除 Tag" }
            }
        }
    }
}

fn simulator_value(simulator: SimulatorKind) -> &'static str {
    match simulator {
        SimulatorKind::Constant => "constant",
        SimulatorKind::Sine => "sine",
        SimulatorKind::Pulse => "pulse",
        SimulatorKind::Step => "step",
        SimulatorKind::RandomWalk => "random_walk",
        SimulatorKind::Manual => "manual",
    }
}

fn simulator_label(simulator: SimulatorKind) -> &'static str {
    match simulator {
        SimulatorKind::Constant => "常量",
        SimulatorKind::Sine => "正弦",
        SimulatorKind::Pulse => "脉冲",
        SimulatorKind::Step => "阶跃",
        SimulatorKind::RandomWalk => "随机游走",
        SimulatorKind::Manual => "手动",
    }
}

fn parse_simulator(value: &str) -> SimulatorKind {
    match value {
        "sine" => SimulatorKind::Sine,
        "pulse" => SimulatorKind::Pulse,
        "step" => SimulatorKind::Step,
        "random_walk" => SimulatorKind::RandomWalk,
        "manual" => SimulatorKind::Manual,
        _ => SimulatorKind::Constant,
    }
}

#[allow(dead_code)]
fn unused_binding_types() -> (
    Option<Binding>,
    Option<BindingMapping>,
    Option<BindingTarget>,
) {
    (None, None, None)
}

#[cfg(test)]
mod tests {
    use super::scroll_target_for_row;

    #[test]
    fn visible_row_needs_no_scroll() {
        assert_eq!(
            scroll_target_for_row(100.0, 200.0, 120.0, 20.0, 500.0),
            None
        );
    }

    #[test]
    fn row_below_viewport_scrolls_up_to_its_bottom_edge() {
        assert_eq!(
            scroll_target_for_row(0.0, 100.0, 250.0, 20.0, 500.0),
            Some(174.0)
        );
    }

    #[test]
    fn row_above_viewport_scrolls_down_to_its_top_edge() {
        assert_eq!(
            scroll_target_for_row(200.0, 100.0, 50.0, 20.0, 500.0),
            Some(46.0)
        );
    }

    #[test]
    fn target_scroll_is_clamped_to_the_scroll_range() {
        assert_eq!(
            scroll_target_for_row(0.0, 100.0, 900.0, 20.0, 300.0),
            Some(300.0)
        );
    }
}
