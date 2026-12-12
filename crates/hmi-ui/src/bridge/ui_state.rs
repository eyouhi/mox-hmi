use super::*;

use super::selection::set_selection_signals;

pub fn select_screen(screen_id: &str) {
    if project()
        .screens
        .iter()
        .any(|screen| screen.id() == screen_id)
    {
        *ACTIVE_SCREEN.write() = Some(screen_id.to_string());
        *CANVAS_TOOL.write() = CanvasTool::Select;
        set_selection_signals(Vec::new());
        clear_scene_labels_3d();
    }
}

pub fn active_screen() -> Option<String> {
    ACTIVE_SCREEN()
}

pub fn workspace_mode() -> WorkspaceMode {
    WORKSPACE_MODE()
}

pub fn set_workspace_mode(mode: WorkspaceMode) {
    *WORKSPACE_MODE.write() = mode;
}

pub fn runtime_only() -> bool {
    RUNTIME_ONLY()
}

pub fn guide_open() -> bool {
    GUIDE_OPEN()
}

pub fn canvas_tool() -> CanvasTool {
    CANVAS_TOOL()
}

pub fn set_canvas_tool(tool: CanvasTool) {
    if *CANVAS_TOOL.read() != tool {
        *CANVAS_TOOL.write() = tool;
    }
}

pub fn set_guide_open(open: bool) {
    *GUIDE_OPEN.write() = open;
}

pub fn toggle_guide() {
    let open = !guide_open();
    set_guide_open(open);
}

pub fn guide_section() -> GuideSection {
    GUIDE_SECTION()
}

pub fn set_guide_section(section: GuideSection) {
    if *GUIDE_SECTION.read() != section {
        *GUIDE_SECTION.write() = section;
    }
}

pub fn cycle_guide_section(direction: isize) {
    set_guide_section(guide_section().next(direction));
}

pub fn guide_scroll_request() -> GuideScrollRequest {
    GUIDE_SCROLL_REQUEST()
}

pub fn request_guide_scroll(delta: f64) {
    if !delta.is_finite() || delta.abs() < f64::EPSILON {
        return;
    }
    let mut request = GUIDE_SCROLL_REQUEST.write();
    request.revision = request.revision.wrapping_add(1);
    request.delta = delta;
}

/// 两侧面板的折叠状态。默认全部展开，首次打开与既有布局一致。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PanelLayout {
    pub left_collapsed: bool,
    pub right_collapsed: bool,
}

impl PanelLayout {
    fn encode(&self) -> String {
        format!(
            "{{\"left\":{},\"right\":{}}}",
            self.left_collapsed, self.right_collapsed
        )
    }

    fn decode(raw: &str) -> Option<Self> {
        let value: serde_json::Value = serde_json::from_str(raw).ok()?;
        Some(Self {
            left_collapsed: value.get("left")?.as_bool()?,
            right_collapsed: value.get("right")?.as_bool()?,
        })
    }
}

pub fn panel_layout() -> PanelLayout {
    PanelLayout {
        left_collapsed: LEFT_PANEL_COLLAPSED(),
        right_collapsed: RIGHT_PANEL_COLLAPSED(),
    }
}

pub fn left_panel_collapsed() -> bool {
    LEFT_PANEL_COLLAPSED()
}

pub fn right_panel_collapsed() -> bool {
    RIGHT_PANEL_COLLAPSED()
}

/// 专注模式：两侧面板都已收起，画布占满中间区域。
pub fn focus_mode() -> bool {
    left_panel_collapsed() && right_panel_collapsed()
}

pub fn set_left_panel_collapsed(collapsed: bool) {
    apply_panel_layout(PanelLayout {
        left_collapsed: collapsed,
        right_collapsed: right_panel_collapsed(),
    });
}

pub fn set_right_panel_collapsed(collapsed: bool) {
    apply_panel_layout(PanelLayout {
        left_collapsed: left_panel_collapsed(),
        right_collapsed: collapsed,
    });
}

pub fn toggle_left_panel() {
    set_left_panel_collapsed(!left_panel_collapsed());
}

pub fn toggle_right_panel() {
    set_right_panel_collapsed(!right_panel_collapsed());
}

/// 两侧都已收起时恢复两侧，否则收起两侧。
pub fn toggle_focus_mode() {
    let next = !focus_mode();
    apply_panel_layout(PanelLayout {
        left_collapsed: next,
        right_collapsed: next,
    });
}

/// 启动时读回上次的面板布局；存储不可用或内容无效时保持默认展开。
pub fn restore_panel_layout() {
    if let Ok(Some(raw)) = storage::load_panel_layout_raw()
        && let Some(layout) = PanelLayout::decode(&raw)
    {
        apply_panel_layout(layout);
    }
}

fn apply_panel_layout(layout: PanelLayout) {
    if panel_layout() == layout {
        return;
    }
    *LEFT_PANEL_COLLAPSED.write() = layout.left_collapsed;
    *RIGHT_PANEL_COLLAPSED.write() = layout.right_collapsed;
    persist_panel_layout();
}

#[cfg(not(test))]
fn persist_panel_layout() {
    let _ = storage::save_panel_layout_raw(&panel_layout().encode());
}

// 单元测试不写用户数据目录。
#[cfg(test)]
fn persist_panel_layout() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_layout_round_trips_through_storage_text() {
        let layout = PanelLayout {
            left_collapsed: true,
            right_collapsed: false,
        };
        assert_eq!(PanelLayout::decode(&layout.encode()), Some(layout));
        assert_eq!(PanelLayout::decode("{}"), None);
        assert_eq!(PanelLayout::decode("not json"), None);
    }

    // 全局面板信号在进程内共享，状态相关断言放在同一个测试里串行执行。
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn panel_toggles_and_focus_mode() {
        init::pin_runtime_on_current_thread();
        apply_panel_layout(PanelLayout::default());
        toggle_focus_mode();
        assert!(focus_mode());
        toggle_focus_mode();
        assert!(!focus_mode());
        assert!(!left_panel_collapsed());
        assert!(!right_panel_collapsed());

        toggle_left_panel();
        assert!(left_panel_collapsed());
        assert!(!right_panel_collapsed());
        assert!(!focus_mode());
        toggle_right_panel();
        assert!(focus_mode());
        toggle_left_panel();
        assert!(!focus_mode());
        apply_panel_layout(PanelLayout::default());
    }
}
