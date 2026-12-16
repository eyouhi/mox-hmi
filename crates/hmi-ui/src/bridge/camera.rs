use super::*;

pub fn view_center_2d() -> [f32; 2] {
    VIEW_CENTER_2D.with(Cell::get)
}

pub fn set_view_center_2d(center: [f32; 2]) {
    VIEW_CENTER_2D.with(|cell| cell.set(center));
}

pub fn zoom_2d() -> f32 {
    ZOOM_2D.with(Cell::get)
}

pub fn view_focus_3d() -> [f32; 3] {
    VIEW_FOCUS_3D.with(Cell::get)
}

pub fn set_view_focus_3d(focus: [f32; 3]) {
    VIEW_FOCUS_3D.with(|cell| cell.set(focus));
}

pub fn set_zoom_2d(zoom: f32) {
    let previous = ZOOM_2D.with(Cell::get);
    ZOOM_2D.with(|cell| cell.set(zoom));
    // 引擎每帧同步一次缩放：只在状态栏显示的整数百分比变化时通知界面，
    // 否则滚轮缩放后读数不会刷新。
    if (previous * 100.0).round() != (zoom * 100.0).round() {
        *ZOOM_2D_REVISION.write() += 1;
    }
}

pub fn request_camera_view_2d(center: [f32; 2], zoom: f32) {
    *CAMERA_COMMAND.write() = Some(CameraCommand::View2d { center, zoom });
    *CAMERA_COMMAND_REVISION.write() += 1;
}

pub fn request_camera_focus_2d() {
    *CAMERA_COMMAND.write() = Some(CameraCommand::Focus2d);
    *CAMERA_COMMAND_REVISION.write() += 1;
}

pub fn request_camera_view_3d(focus: [f32; 3]) {
    *CAMERA_COMMAND.write() = Some(CameraCommand::View3d { focus });
    *CAMERA_COMMAND_REVISION.write() += 1;
}

pub fn request_camera_focus_3d() {
    *CAMERA_COMMAND.write() = Some(CameraCommand::Focus3d);
    *CAMERA_COMMAND_REVISION.write() += 1;
}

pub fn request_camera_preset_3d(preset: CameraPreset3D) {
    *CAMERA_COMMAND.write() = Some(CameraCommand::Preset3d(preset));
    *CAMERA_COMMAND_REVISION.write() += 1;
}

pub fn request_camera_orbit_3d(yaw_delta: f32, pitch_delta: f32) {
    *CAMERA_COMMAND.write() = Some(CameraCommand::Orbit3d {
        yaw_delta,
        pitch_delta,
    });
    *CAMERA_COMMAND_REVISION.write() += 1;
}

pub fn request_camera_pan_3d(right: f32, forward: f32) {
    *CAMERA_COMMAND.write() = Some(CameraCommand::Pan3d { right, forward });
    *CAMERA_COMMAND_REVISION.write() += 1;
}

pub fn request_camera_zoom_3d(factor: f32) {
    if factor.is_finite() && factor > 0.0 {
        *CAMERA_COMMAND.write() = Some(CameraCommand::Zoom3d { factor });
        *CAMERA_COMMAND_REVISION.write() += 1;
    }
}

pub fn camera_command_revision() -> u64 {
    *CAMERA_COMMAND_REVISION.read()
}

pub fn camera_command() -> Option<CameraCommand> {
    *CAMERA_COMMAND.read()
}

pub fn camera_reset_revision() -> u32 {
    *CAMERA_RESET_REVISION.read()
}

pub fn reset_camera_view() {
    *CAMERA_RESET_REVISION.write() += 1;
}

pub fn reset_camera_3d() {
    reset_camera_view();
}

pub fn align_selected_3d(display_axis: usize) -> Result<usize, String> {
    if display_axis > 2 {
        return Err("无效的 3D 中心面".to_string());
    }
    let project = project();
    let screen_id = active_screen().unwrap_or_else(|| project.startup_screen.clone());
    let Some(Screen::ThreeD { nodes, .. }) = project.screen(&screen_id) else {
        return Err("当前画面不是 3D 画面".to_string());
    };
    let selected = selected_nodes();
    let unlocked = selected
        .iter()
        .filter_map(|id| nodes.iter().find(|node| &node.id == id))
        .filter(|node| !node.locked && node.visible)
        .collect::<Vec<_>>();
    if unlocked.is_empty() {
        return Err("请先选择至少一个未锁定的 3D 设备".to_string());
    }
    let scene_axis = display_axis_to_scene(display_axis);
    let center = unlocked
        .iter()
        .map(|node| node.position[scene_axis])
        .sum::<f32>()
        / unlocked.len() as f32;
    if center.abs() <= f32::EPSILON {
        return Ok(0);
    }
    let commands = unlocked
        .iter()
        .map(|node| {
            let mut updated = (*node).clone();
            updated.position[scene_axis] -= center;
            EditorCommand::Update3dNode {
                screen_id: screen_id.clone(),
                node: updated,
            }
        })
        .collect::<Vec<_>>();
    execute_batch(commands).map_err(|error| error.to_string())?;
    let axis = ["X", "Y", "Z"][display_axis];
    set_notice(
        NoticeLevel::Info,
        format!("已将 {} 个设备对齐到 {axis}=0 中心面", unlocked.len()),
    );
    Ok(unlocked.len())
}

pub fn set_scene_labels_3d(labels: Vec<SceneLabel3D>) {
    if *VIEW_LABELS_3D.read() != labels {
        *VIEW_LABELS_3D.write() = labels;
    }
}

pub fn clear_scene_labels_3d() {
    if !VIEW_LABELS_3D.read().is_empty() {
        *VIEW_LABELS_3D.write() = Vec::new();
    }
}

pub fn axis_gizmo_3d() -> Option<AxisGizmo3D> {
    *AXIS_GIZMO_3D.read()
}

pub fn set_axis_gizmo_3d(gizmo: Option<AxisGizmo3D>) {
    if *AXIS_GIZMO_3D.read() != gizmo {
        *AXIS_GIZMO_3D.write() = gizmo;
    }
}
