use super::common::focus_canvas;
use crate::bridge::{self, CameraPreset3D};
use dioxus::prelude::*;

#[component]
pub fn CameraDock3D() -> Element {
    let selected_count = bridge::selected_nodes().len();
    rsx! {
        section {
            class: "camera-dock",
            "data-testid": "camera-dock-3d",
            aria_label: "3D 安全视角控制",
            div { class: "camera-dock-head",
                div { class: "camera-dock-title",
                    span { class: "camera-dock-kicker", "VIEW" }
                    strong { "安全视角" }
                }
                span { class: "camera-safety-badge", title: "视角锁定在地面上方，设备不会移出作业区",
                    span { class: "camera-safety-dot", aria_hidden: "true" }
                    "地面保护"
                }
            }
            div { class: "camera-dock-controls",
                div { class: "camera-control-group camera-preset-group", role: "group", aria_label: "视角预设",
                    button {
                        class: "camera-control-button",
                        r#type: "button",
                        "data-testid": "camera-overview-3d",
                        title: "自由观察视角",
                        onclick: move |_| {
                            bridge::request_camera_preset_3d(CameraPreset3D::Overview);
                            focus_canvas();
                        },
                        "自由"
                    }
                    button {
                        class: "camera-control-button",
                        r#type: "button",
                        "data-testid": "camera-top-3d",
                        title: "俯视整个机房",
                        onclick: move |_| {
                            bridge::request_camera_preset_3d(CameraPreset3D::Top);
                            focus_canvas();
                        },
                        "俯视"
                    }
                    button {
                        class: "camera-control-button",
                        r#type: "button",
                        "data-testid": "camera-front-3d",
                        title: "从正面平视机房",
                        onclick: move |_| {
                            bridge::request_camera_preset_3d(CameraPreset3D::Front);
                            focus_canvas();
                        },
                        "立面"
                    }
                    button {
                        class: "camera-control-button is-accent",
                        r#type: "button",
                        "data-testid": "camera-focus-3d",
                        title: if selected_count > 0 { "聚焦所选设备 F" } else { "先在画布或结构树中选择设备" },
                        disabled: selected_count == 0,
                        onclick: move |_| {
                            bridge::request_camera_focus_3d();
                            focus_canvas();
                        },
                        "聚焦"
                    }
                }
                span { class: "camera-control-divider", aria_hidden: "true" }
                div { class: "camera-control-group camera-nudge-group", role: "group", aria_label: "平移视角中心",
                    button {
                        class: "camera-icon-button",
                        r#type: "button",
                        title: "视角中心向前",
                        aria_label: "视角中心向前",
                        onclick: move |_| {
                            bridge::request_camera_pan_3d(0.0, 1.0);
                            focus_canvas();
                        },
                        "↑"
                    }
                    button {
                        class: "camera-icon-button",
                        r#type: "button",
                        title: "视角中心向左",
                        aria_label: "视角中心向左",
                        onclick: move |_| {
                            bridge::request_camera_pan_3d(-1.0, 0.0);
                            focus_canvas();
                        },
                        "←"
                    }
                    button {
                        class: "camera-icon-button",
                        r#type: "button",
                        title: "视角中心向后",
                        aria_label: "视角中心向后",
                        onclick: move |_| {
                            bridge::request_camera_pan_3d(0.0, -1.0);
                            focus_canvas();
                        },
                        "↓"
                    }
                    button {
                        class: "camera-icon-button",
                        r#type: "button",
                        title: "视角中心向右",
                        aria_label: "视角中心向右",
                        onclick: move |_| {
                            bridge::request_camera_pan_3d(1.0, 0.0);
                            focus_canvas();
                        },
                        "→"
                    }
                }
                span { class: "camera-control-divider", aria_hidden: "true" }
                div { class: "camera-control-group camera-orbit-group", role: "group", aria_label: "环绕与缩放",
                    button {
                        class: "camera-icon-button",
                        r#type: "button",
                        title: "向左环绕 10°",
                        aria_label: "视角向左环绕",
                        onclick: move |_| {
                            bridge::request_camera_orbit_3d(0.18, 0.0);
                            focus_canvas();
                        },
                        "↺"
                    }
                    button {
                        class: "camera-icon-button",
                        r#type: "button",
                        title: "向右环绕 10°",
                        aria_label: "视角向右环绕",
                        onclick: move |_| {
                            bridge::request_camera_orbit_3d(-0.18, 0.0);
                            focus_canvas();
                        },
                        "↻"
                    }
                    button {
                        class: "camera-icon-button",
                        r#type: "button",
                        title: "缩小",
                        aria_label: "缩小视角",
                        onclick: move |_| {
                            bridge::request_camera_zoom_3d(1.0 / 1.18);
                            focus_canvas();
                        },
                        "−"
                    }
                    button {
                        class: "camera-icon-button",
                        r#type: "button",
                        title: "放大",
                        aria_label: "放大视角",
                        onclick: move |_| {
                            bridge::request_camera_zoom_3d(1.18);
                            focus_canvas();
                        },
                        "+"
                    }
                }
            }
        }
    }
}
