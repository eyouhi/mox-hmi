use super::common::sanitize_test_id;
use crate::bridge::{self, EngineStatus, WorkspaceMode};
use dioxus::prelude::*;
use hmi_core::{ButtonAction, TagValue, format_tag_value, station_2d_page_id, station_3d_page_id};

#[component]
pub fn DeviceLabels3D() -> Element {
    let labels = bridge::VIEW_LABELS_3D();
    rsx! {
        div { class: "device-label-layer",
            for label in labels {
                div {
                    key: "{label.node_id}",
                    class: if label.visible { "device-label" } else { "device-label is-hidden" },
                    "data-testid": "device-label-{sanitize_test_id(&label.node_id)}",
                    "data-point-x": "{label.point_left_pct:.4}",
                    "data-point-y": "{label.point_top_pct:.4}",
                    aria_hidden: if label.visible { "false" } else { "true" },
                    style: "--label-x: {label.left_pct:.2}%; --label-y: {label.top_pct:.2}%;",
                    strong { "{label.title}" }
                    if !label.value.is_empty() {
                        span { "{label.value}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn RuntimeTopbar() -> Element {
    let _ = bridge::TAG_REVISION();
    let _ = bridge::ACTIVE_SCREEN();
    let mut clock = use_signal(current_clock);
    use_future(move || async move {
        loop {
            crate::timer::sleep_ms(1_000).await;
            clock.set(current_clock());
        }
    });

    // 导航信息只在文档或活动画面变化时才会不同：借用工程一次性取出，
    // 4 Hz 刷新只更新下面的 Tag 数值，不再深拷贝整个工程。
    let Some(nav) = runtime_nav(bridge::active_screen()) else {
        return rsx! {};
    };
    let RuntimeNav {
        project_name,
        active_id,
        screen_2d,
        screen_3d,
        screen_count,
        active_page_number,
        active_screen_name,
        previous_screen_id,
        next_screen_id,
    } = nav;
    let snapshot = bridge::tag_snapshot();
    let fan_running = snapshot
        .get("bas.supply_fan.run")
        .and_then(TagValue::as_bool)
        .unwrap_or(false);
    let supply_temp = format_tag_value(
        snapshot
            .get("bas.ahu.supply_temp")
            .unwrap_or(&TagValue::Number(0.0)),
        1,
        "°C",
    );
    let fan_freq = format_tag_value(
        snapshot
            .get("bas.supply_fan.freq")
            .unwrap_or(&TagValue::Number(0.0)),
        1,
        "Hz",
    );
    let engine = bridge::ENGINE_STATUS();
    let runtime_only = bridge::runtime_only();
    let remote_runner = bridge::remote_runner_active();
    let remote_connected = bridge::remote_runner_connected();

    rsx! {
        header { class: "runtime-topbar", "data-testid": "run-shell",
            div { class: "runtime-brand",
                div { class: "brand-mark", aria_hidden: "true", "M" }
                div {
                    h1 { class: "brand-title", "MOX HMI Runtime" }
                    div { class: "brand-subtitle", "{project_name}" }
                }
            }
            div { class: "runtime-clock", aria_label: "当前时间", "{clock()}" }
            div {
                class: "runtime-page-picker",
                role: "group",
                aria_label: "运行画面步进",
                span { class: "runtime-page-picker-label", aria_hidden: "true", "画面" }
                div { class: "runtime-screen-stepper",
                    button {
                        class: "runtime-page-step",
                        r#type: "button",
                        "data-testid": "run-screen-prev",
                        aria_label: "上一页画面",
                        title: "上一页画面",
                        disabled: previous_screen_id.is_none(),
                        onclick: {
                            let screen_id = previous_screen_id.clone();
                            move |_| {
                                if let Some(screen_id) = screen_id.as_deref() {
                                    bridge::select_screen(screen_id);
                                    bridge::select_node(None);
                                }
                            }
                        },
                        "‹ 上一页"
                    }
                    div {
                        class: "runtime-screen-current",
                        "data-testid": "run-screen-current",
                        aria_live: "polite",
                        aria_atomic: "true",
                        span { class: "runtime-screen-count", "{active_page_number:02} / {screen_count:02}" }
                        strong { class: "runtime-screen-name", title: "{active_screen_name}", "{active_screen_name}" }
                    }
                    button {
                        class: "runtime-page-step",
                        r#type: "button",
                        "data-testid": "run-screen-next",
                        aria_label: "下一页画面",
                        title: "下一页画面",
                        disabled: next_screen_id.is_none(),
                        onclick: {
                            let screen_id = next_screen_id.clone();
                            move |_| {
                                if let Some(screen_id) = screen_id.as_deref() {
                                    bridge::select_screen(screen_id);
                                    bridge::select_node(None);
                                }
                            }
                        },
                        "下一页 ›"
                    }
                }
            }
            nav { class: "runtime-nav", aria_label: "运行画面切换",
                if let Some(screen_id) = screen_2d.as_deref() {
                    button {
                        class: if screen_id == active_id { "runtime-tab is-active" } else { "runtime-tab" },
                        aria_current: if screen_id == active_id { "page" } else { "false" },
                        "data-testid": "run-screen-2d",
                        onclick: {
                            let id = screen_id.to_string();
                            move |_| {
                                bridge::select_screen(&id);
                                bridge::select_node(None);
                            }
                        },
                        "2D 工艺图"
                    }
                }
                if let Some(screen_id) = screen_3d.as_deref() {
                    button {
                        class: if screen_id == active_id { "runtime-tab is-active" } else { "runtime-tab" },
                        aria_current: if screen_id == active_id { "page" } else { "false" },
                        "data-testid": "run-screen-3d",
                        onclick: {
                            let id = screen_id.to_string();
                            move |_| {
                                bridge::select_screen(&id);
                                bridge::select_node(None);
                            }
                        },
                        "3D 机房"
                    }
                }
            }
            div { class: "runtime-spacer" }
            span {
                class: if remote_runner && !remote_connected {
                    "status-pill is-waiting"
                } else {
                    "status-pill is-ok"
                },
                if remote_runner {
                    if remote_connected {
                        "服务端实时 4 Hz"
                    } else {
                        "服务端重连中"
                    }
                } else {
                    "本地仿真 4 Hz"
                }
            }
            span {
                class: "runtime-value",
                "data-testid": "supply-fan-state",
                if fan_running { "送风机：运行" } else { "送风机：停止" }
            }
            span {
                class: "runtime-value",
                "data-testid": "runtime-tag-bas-ahu-supply-temp",
                "{supply_temp}"
            }
            span {
                class: "runtime-value",
                "data-testid": "runtime-tag-bas-supply-fan-freq",
                "{fan_freq}"
            }
            button {
                class: "toolbar-button",
                "data-testid": "button-supply-fan",
                onclick: move |_| {
                    let action = ButtonAction::ToggleTag {
                        tag_id: "bas.supply_fan.run".to_string(),
                    };
                    match bridge::invoke_button_action(&action) {
                        Ok(()) => {
                            bridge::select_node(Some("node.button.fan".to_string()));
                            #[cfg(target_arch = "wasm32")]
                            web_sys::console::log_1(&wasm_bindgen::JsValue::from_str(
                                "MOX HMI button: ToggleTag { tag_id: \"bas.supply_fan.run\" }",
                            ));
                        }
                        Err(error) => bridge::set_notice(bridge::NoticeLevel::Error, error.to_string()),
                    }
                },
                "送风机启停"
            }
            if !runtime_only {
                button {
                    class: "toolbar-button toolbar-button-danger",
                    "data-testid": "run-exit",
                    onclick: move |_| bridge::set_workspace_mode(WorkspaceMode::Edit),
                    "退出运行"
                }
            }
            if let EngineStatus::Failed(error) = engine {
                div { class: "engine-strip", role: "alert", "渲染引擎异常：{error}" }
            }
        }
    }
}

/// 运行态顶栏需要的导航数据，全部为自有值，便于在借用闭包中一次取出。
struct RuntimeNav {
    project_name: String,
    active_id: String,
    screen_2d: Option<String>,
    screen_3d: Option<String>,
    screen_count: usize,
    active_page_number: usize,
    active_screen_name: String,
    previous_screen_id: Option<String>,
    next_screen_id: Option<String>,
}

fn runtime_nav(active_id: Option<String>) -> Option<RuntimeNav> {
    bridge::with_project(|project| {
        let active_id = active_id.unwrap_or_else(|| project.startup_screen.clone());
        let active_screen = project.screen(&active_id);
        let active_is_2d = active_screen.is_some_and(|screen| screen.is_two_d());
        let paired_2d = station_2d_page_id(&active_id).and_then(|id| project.screen(id));
        let paired_3d = station_3d_page_id(&active_id).and_then(|id| project.screen(&id));
        let screen_2d = if active_is_2d {
            active_screen
        } else {
            paired_2d
        }
        .or_else(|| project.screens.iter().find(|screen| screen.is_two_d()));
        let screen_3d = if !active_is_2d {
            active_screen
        } else {
            paired_3d
        }
        .or_else(|| project.screens.iter().find(|screen| !screen.is_two_d()));
        let screen_count = project.screens.len();
        let active_index = project
            .screens
            .iter()
            .position(|screen| screen.id() == active_id);
        let active_page_number = active_index.map_or(0, |index| index + 1);
        let active_screen_name = active_index
            .and_then(|index| project.screens.get(index))
            .map(|screen| screen.name().to_string())
            .unwrap_or_else(|| "未选择画面".to_string());
        let (previous_screen_id, next_screen_id) = if screen_count > 1 {
            active_index.map_or((None, None), |index| {
                (
                    Some(
                        project.screens[(index + screen_count - 1) % screen_count]
                            .id()
                            .to_string(),
                    ),
                    Some(project.screens[(index + 1) % screen_count].id().to_string()),
                )
            })
        } else {
            (None, None)
        };
        RuntimeNav {
            project_name: project.name.clone(),
            active_id,
            screen_2d: screen_2d.map(|screen| screen.id().to_string()),
            screen_3d: screen_3d.map(|screen| screen.id().to_string()),
            screen_count,
            active_page_number,
            active_screen_name,
            previous_screen_id,
            next_screen_id,
        }
    })
}

#[component]
pub fn RuntimeAccessibleData() -> Element {
    let _ = bridge::TAG_REVISION();
    // 只克隆 Tag 定义，不触碰任何画面节点。
    let tags = bridge::tag_definitions();
    let snapshot = bridge::tag_snapshot();

    rsx! {
        div { class: "sr-only",
            h2 { "运行数据" }
            ul {
                for tag in tags.iter() {
                    {
                        let value = snapshot
                            .get(&tag.id)
                            .map(|value| format_tag_value(value, tag.precision, &tag.unit))
                            .unwrap_or_else(|| "—".to_string());
                        rsx! {
                            li { key: "{tag.id}",
                                span { "{tag.name}" }
                                span { "（{tag.id}）：{value}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn current_clock() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let text = js_sys::Date::new_0().to_locale_time_string("zh-CN");
        text.as_string().unwrap_or_else(|| "--:--:--".to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or_default();
        let seconds_of_day = seconds % 86_400;
        format!(
            "{:02}:{:02}:{:02}",
            seconds_of_day / 3_600,
            seconds_of_day % 3_600 / 60,
            seconds_of_day % 60
        )
    }
}
