use super::common::focus_canvas;
use crate::bridge::{self, CanvasTool, NoticeLevel};
use dioxus::prelude::*;
use hmi_core::{BackdropStyle, STATION_PAGE_IDS, Screen, Widget2D};

const BACKDROPS: [(BackdropStyle, &str, &str); 4] = [
    (BackdropStyle::TechnicalGrid, "网格", "技术网格背景"),
    (BackdropStyle::StationSection, "剖面", "车站剖面背景"),
    (BackdropStyle::HvacSchematic, "环控", "环控原理背景"),
    (BackdropStyle::EquipmentPlan, "设备", "设备平面背景"),
];

#[component]
pub fn StationComposer() -> Element {
    let _ = bridge::DOCUMENT_REVISION();
    let _ = bridge::ACTIVE_SCREEN();
    let _ = bridge::CANVAS_TOOL();
    let project = bridge::project();
    let active_id = bridge::active_screen().unwrap_or_else(|| project.startup_screen.clone());
    let Some(Screen::TwoD { nodes, .. }) = project.screen(&active_id) else {
        return rsx! {};
    };
    let tool = bridge::canvas_tool();
    let current_backdrop = nodes.iter().find_map(|node| match node.widget {
        Widget2D::Backdrop { style } => Some(style),
        _ => None,
    });
    let station_active = STATION_PAGE_IDS.contains(&active_id.as_str());
    let hint = match tool {
        CanvasTool::Select => "选中设备后，右侧属性面板可绑定 Tag",
        CanvasTool::Pen => "钢笔：单击落点，双击 / Enter 完成，Esc 取消",
        CanvasTool::Rectangle => "区域：在画布上拖动即可生成可编辑面板",
        CanvasTool::Text => "文本：在画布上单击放置文本，再到右侧修改内容",
    };

    rsx! {
        div { class: "station-composer", "data-testid": "station-composer", role: "toolbar", aria_label: "HMI 组态绘制工具",
            div { class: "composer-heading",
                span { class: "composer-mark", aria_hidden: "true", "H" }
                div {
                    strong { "HMI 组态笔" }
                    small { if station_active { "专业页面集" } else { "2D 画面" } }
                }
            }
            div { class: "composer-tools", role: "group", aria_label: "绘制工具",
                ToolButton { tool: CanvasTool::Select, active: tool, glyph: "⌖", label: "选择", test_id: "canvas-tool-select" }
                ToolButton { tool: CanvasTool::Pen, active: tool, glyph: "✎", label: "钢笔", test_id: "canvas-tool-pen" }
                ToolButton { tool: CanvasTool::Rectangle, active: tool, glyph: "▭", label: "区域", test_id: "canvas-tool-rect" }
                ToolButton { tool: CanvasTool::Text, active: tool, glyph: "T", label: "文本", test_id: "canvas-tool-text" }
            }
            div { class: "composer-divider", aria_hidden: "true" }
            div { class: "composer-backgrounds", role: "group", aria_label: "背景风格",
                span { class: "composer-group-label", "背景" }
                for (style, label, title) in BACKDROPS {
                    button {
                        key: "{label}",
                        class: if current_backdrop == Some(style) { "composer-bg is-active" } else { "composer-bg" },
                        title: "{title}",
                        aria_pressed: if current_backdrop == Some(style) { "true" } else { "false" },
                        onclick: move |_| {
                            if let Err(error) = bridge::apply_backdrop_style(style) {
                                bridge::set_notice(NoticeLevel::Error, error);
                            }
                            focus_canvas();
                        },
                        "{label}"
                    }
                }
            }
            div { class: "composer-hint", title: "{hint}",
                span { class: "composer-hint-dot", aria_hidden: "true" }
                span { "{hint}" }
            }
            button {
                class: "composer-open-station",
                "data-testid": "open-station-composer",
                title: "生成或打开 18 个专业：每个专业含 2D 工艺页与配套 3D 机房",
                onclick: move |_| match bridge::open_station_pages() {
                    Ok(()) => focus_canvas(),
                    Err(error) => bridge::set_notice(NoticeLevel::Error, error),
                },
                if station_active { "专业页面集" } else { "生成专业页面" }
            }
            button {
                class: "composer-bind-help",
                title: "点位绑定方法",
                onclick: move |_| {
                    bridge::set_notice(
                        NoticeLevel::Info,
                        "选择设备后，在右侧 Inspector 的 Tag 绑定区域新增并选择点位。",
                    );
                },
                "怎么绑点？"
            }
        }
    }
}

#[component]
fn ToolButton(
    tool: CanvasTool,
    active: CanvasTool,
    glyph: &'static str,
    label: &'static str,
    test_id: &'static str,
) -> Element {
    rsx! {
        button {
            class: if tool == active { "composer-tool is-active" } else { "composer-tool" },
            "data-testid": "{test_id}",
            title: "{label}",
            aria_pressed: if tool == active { "true" } else { "false" },
            onclick: move |_| {
                bridge::set_canvas_tool(tool);
                focus_canvas();
            },
            span { class: "composer-tool-glyph", aria_hidden: "true", "{glyph}" }
            span { "{label}" }
        }
    }
}
