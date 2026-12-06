use super::camera::{apply_zoom_2d, clamp_two_d_camera_view, frame_selected_2d};
use super::commit::commit_rects_for_screen;
use super::geometry::{
    clamped_group_move, grouped_previews, node_rects, selected_unlocked_nodes, union_rect,
};
use super::keyboard::nudge_2d;
use super::preview::apply_rect_preview;
use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_gamepad_2d(
    cached: &CachedProject,
    nodes: &[UiNode],
    pad: &GamepadState,
    dt: f32,
    now: f64,
    anchor: Option<Vec2>,
    camera: &Camera,
    camera_transform: &GlobalTransform,
    transform: &mut Transform,
    projection: &mut Projection,
    camera_state: &mut TwoDCameraState,
    edit_state: &mut TwoDEditState,
    root_query: &mut TwoDRootQuery<'_, '_>,
) {
    if crate::bridge::controller_tuning_active()
        || !input::gamepad_input_enabled()
        || !pad.connected
    {
        finish_gamepad_move(cached, edit_state);
        return;
    }

    let right = pad.right_stick();
    if right.length_squared() > 0.0 {
        transform.translation.x += right.x * GAMEPAD_PAN_SPEED * dt / camera_state.zoom;
        transform.translation.y -= right.y * GAMEPAD_PAN_SPEED * dt / camera_state.zoom;
    }
    let zoom = pad.right_trigger() - pad.left_trigger();
    if zoom.abs() > 0.01 {
        apply_zoom_2d(
            camera,
            camera_transform,
            transform,
            projection,
            camera_state,
            anchor,
            (zoom * 1.8 * dt).exp(),
        );
    }
    clamp_two_d_camera_view(transform);
    for (node_id, rect) in
        gamepad_edit_2d(cached, nodes, pad, edit_state, dt, now, camera_state.zoom)
    {
        apply_rect_preview(root_query, &node_id, rect);
    }
    if pad.just_pressed(PadButton::Cross) {
        frame_selected_2d(nodes, transform, projection, camera_state);
    }
}

pub(super) fn finish_gamepad_move(cached: &CachedProject, edit_state: &mut TwoDEditState) {
    if !matches!(edit_state.drag, Some(DragState::GamepadMove { .. })) {
        return;
    }
    let Some(DragState::GamepadMove {
        screen_id,
        originals,
        bounds_original,
        bounds_preview,
        ..
    }) = edit_state.drag.take()
    else {
        return;
    };
    if bounds_preview != bounds_original {
        commit_rects_for_screen(
            cached,
            &screen_id,
            &grouped_previews(&originals, bounds_original, bounds_preview),
        );
    }
}

pub(super) fn gamepad_edit_2d(
    cached: &CachedProject,
    nodes: &[UiNode],
    pad: &GamepadState,
    edit_state: &mut TwoDEditState,
    dt: f32,
    now: f64,
    zoom: f32,
) -> Vec<(String, Rect)> {
    let selected = crate::bridge::selected_nodes();
    let unlocked = selected_unlocked_nodes(nodes, &selected);
    let unlocked_ids = unlocked
        .iter()
        .map(|node| node.id.clone())
        .collect::<Vec<_>>();
    if let Some(DragState::GamepadMove { originals, .. }) = edit_state.drag.as_ref() {
        let drag_ids = originals
            .iter()
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>();
        if drag_ids != unlocked_ids
            && let Some(DragState::GamepadMove {
                screen_id,
                originals,
                bounds_original,
                bounds_preview,
                ..
            }) = edit_state.drag.take()
            && bounds_preview != bounds_original
        {
            commit_rects_for_screen(
                cached,
                &screen_id,
                &grouped_previews(&originals, bounds_original, bounds_preview),
            );
        }
    }
    if unlocked.is_empty() {
        return Vec::new();
    }

    let stick = pad.left_stick();
    if stick.length_squared() > 0.0 {
        if !matches!(edit_state.drag, Some(DragState::GamepadMove { .. })) {
            let Some(screen_id) = cached.screen_id.clone() else {
                return Vec::new();
            };
            let Some(bounds_original) = union_rect(unlocked.iter().map(|node| &node.rect)) else {
                return Vec::new();
            };
            let originals = node_rects(&unlocked);
            let targets = CenterSnapTargets::for_nodes(nodes, &selected);
            let snap = targets.snap(bounds_original, zoom);
            crate::scene::snap_feedback::prime();
            edit_state.drag = Some(DragState::GamepadMove {
                screen_id,
                originals,
                bounds_original,
                bounds_preview: bounds_original,
                snap,
                last_snap: (snap.x, snap.y),
                last_feedback_s: f64::NEG_INFINITY,
                targets,
            });
        }
        if let Some(DragState::GamepadMove {
            originals,
            bounds_original,
            bounds_preview,
            snap,
            last_snap,
            last_feedback_s,
            targets,
            ..
        }) = edit_state.drag.as_mut()
        {
            let speed = GAMEPAD_MOVE_SPEED * dt / zoom.max(f32::EPSILON);
            let raw = clamped_group_move(*bounds_preview, [stick.x * speed, -stick.y * speed]);
            *snap = targets.snap(raw, zoom);
            *bounds_preview = snap.rect;
            let engaged = snap.x.is_some_and(|target| last_snap.0 != Some(target))
                || snap.y.is_some_and(|target| last_snap.1 != Some(target));
            if engaged && now - *last_feedback_s >= SNAP_FEEDBACK_COOLDOWN_SECS {
                crate::scene::snap_feedback::trigger();
                *last_feedback_s = now;
            }
            *last_snap = (snap.x, snap.y);
            return grouped_previews(originals, *bounds_original, *bounds_preview);
        }
    }

    if matches!(edit_state.drag, Some(DragState::GamepadMove { .. })) {
        if let Some(DragState::GamepadMove {
            screen_id,
            originals,
            bounds_original,
            bounds_preview,
            ..
        }) = edit_state.drag.take()
            && bounds_preview != bounds_original
        {
            commit_rects_for_screen(
                cached,
                &screen_id,
                &grouped_previews(&originals, bounds_original, bounds_preview),
            );
        }
        return Vec::new();
    }

    let mut delta = [0.0, 0.0];
    if pad.just_pressed(PadButton::DpadLeft) {
        delta[0] -= 2.0;
    }
    if pad.just_pressed(PadButton::DpadRight) {
        delta[0] += 2.0;
    }
    if pad.just_pressed(PadButton::DpadUp) {
        delta[1] -= 2.0;
    }
    if pad.just_pressed(PadButton::DpadDown) {
        delta[1] += 2.0;
    }
    if delta != [0.0, 0.0] {
        return nudge_2d(cached, nodes, &selected, delta, zoom, edit_state, now);
    }
    Vec::new()
}
