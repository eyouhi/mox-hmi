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
