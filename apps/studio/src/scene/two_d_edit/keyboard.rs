use super::camera::{frame_selected_2d, reset_two_d_camera};
use super::commit::commit_rects;
use super::geometry::{
    clamped_group_move, grouped_previews, node_rects, selected_unlocked_nodes, union_rect,
};
use super::snap::fine_nudge_snap;
use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_keyboard_2d(
    cached: &CachedProject,
    nodes: &[UiNode],
    keyboard: &ButtonInput<KeyCode>,
    now: f64,
    edit_state: &mut TwoDEditState,
    camera_state: &mut TwoDCameraState,
    transform: &mut Transform,
    projection: &mut Projection,
) -> bool {
    if !input::keyboard_input_enabled() || input::command_modifier_pressed(keyboard) {
        return true;
    }
    if keyboard.just_pressed(KeyCode::KeyF) {
        frame_selected_2d(nodes, transform, projection, camera_state);
    }
    if keyboard.just_pressed(KeyCode::Home) {
        reset_two_d_camera(transform, projection, camera_state);
    }
    let selected = crate::bridge::selected_nodes();
    let unlocked = selected_unlocked_nodes(nodes, &selected);
    if unlocked.is_empty() {
        return true;
    }

    let step = if input::shift_pressed(keyboard) {
        10.0
    } else {
        1.0
    };
    let mut delta = [0.0, 0.0];
    if keyboard.just_pressed(KeyCode::ArrowLeft) {
        delta[0] -= step;
    }
    if keyboard.just_pressed(KeyCode::ArrowRight) {
        delta[0] += step;
    }
    if keyboard.just_pressed(KeyCode::ArrowUp) {
        delta[1] -= step;
    }
    if keyboard.just_pressed(KeyCode::ArrowDown) {
        delta[1] += step;
    }

    let mut updates = Vec::new();
    if delta != [0.0, 0.0] {
        let Some(bounds) = union_rect(unlocked.iter().map(|node| &node.rect)) else {
            return false;
        };
        let raw = clamped_group_move(bounds, delta);
        let targets = CenterSnapTargets::for_nodes(nodes, &selected);
        let snap = fine_nudge_snap(targets.snap(raw, camera_state.zoom), raw, delta, bounds);
        let engaged = snap
            .x
            .is_some_and(|target| edit_state.keyboard_snap.0 != Some(target))
            || snap
                .y
                .is_some_and(|target| edit_state.keyboard_snap.1 != Some(target));
        if engaged {
            crate::scene::snap_feedback::trigger();
        }
        edit_state.keyboard_snap = (snap.x, snap.y);
        edit_state.keyboard_snap_until_s = now + 0.45;
        updates = grouped_previews(&node_rects(&unlocked), bounds, snap.rect);
    }

    let rotation_step = if input::shift_pressed(keyboard) {
        15.0
    } else {
        1.0
    };
    let rotation: f32 = match (
        selected.len(),
        keyboard.just_pressed(KeyCode::KeyQ),
        keyboard.just_pressed(KeyCode::KeyE),
    ) {
        (1, true, _) => -rotation_step,
        (1, _, true) => rotation_step,
        _ => 0.0,
    };
    let primary = crate::bridge::selected_node();
    if rotation.abs() > f32::EPSILON
        && let Some(primary_id) = primary.as_ref()
        && let Some(primary_node) = unlocked.iter().find(|node| &node.id == primary_id)
        && !updates.iter().any(|(id, _)| id == primary_id)
    {
        updates.push((primary_node.id.clone(), primary_node.rect));
    }
    if updates.is_empty() {
        return true;
    }

    let Some(screen_id) = cached.screen_id.clone() else {
        return false;
    };
    let commands = updates
        .into_iter()
        .filter_map(|(id, rect)| {
            let node = nodes.iter().find(|node| node.id == id)?;
            let mut updated = node.clone();
            updated.rect = rect;
            if rotation.abs() > f32::EPSILON && primary.as_deref() == Some(id.as_str()) {
                updated.rotation_deg = (updated.rotation_deg + rotation).rem_euclid(360.0);
            }
            if updated == *node {
                return None;
            }
            Some(EditorCommand::Update2dNode {
                screen_id: screen_id.clone(),
                node: updated,
            })
        })
        .collect::<Vec<_>>();
    if let Err(error) = crate::bridge::execute_batch(commands) {
        crate::bridge::set_notice(crate::bridge::NoticeLevel::Error, error.to_string());
    }
    true
}

pub(super) fn nudge_2d(
    cached: &CachedProject,
    nodes: &[UiNode],
    selected: &[String],
    delta: [f32; 2],
    zoom: f32,
    edit_state: &mut TwoDEditState,
    now: f64,
) -> Vec<(String, Rect)> {
    let unlocked = selected_unlocked_nodes(nodes, selected);
    let Some(bounds) = union_rect(unlocked.iter().map(|node| &node.rect)) else {
        return Vec::new();
    };
    let raw = clamped_group_move(bounds, delta);
    let targets = CenterSnapTargets::for_nodes(nodes, selected);
    let snap = fine_nudge_snap(targets.snap(raw, zoom), raw, delta, bounds);
    let engaged = snap
        .x
        .is_some_and(|target| edit_state.keyboard_snap.0 != Some(target))
        || snap
            .y
            .is_some_and(|target| edit_state.keyboard_snap.1 != Some(target));
    if engaged {
        let _ = now;
        crate::scene::snap_feedback::trigger();
    }
    edit_state.keyboard_snap = (snap.x, snap.y);
    edit_state.keyboard_snap_until_s = now + 0.45;
    let previews = grouped_previews(&node_rects(&unlocked), bounds, snap.rect);
    commit_rects(cached, &previews);
    previews
}
