use super::*;

pub(super) fn finish_pan_release(
    mouse_buttons: &ButtonInput<MouseButton>,
    keyboard: &ButtonInput<KeyCode>,
    edit_state: &mut TwoDEditState,
) {
    if (mouse_buttons.just_released(MouseButton::Middle)
        || (mouse_buttons.just_released(MouseButton::Left) && keyboard.pressed(KeyCode::Space)))
        && matches!(edit_state.drag, Some(DragState::Pan { .. }))
    {
        edit_state.drag = None;
    }
}

pub(super) fn drag_activation_reached(delta: [f32; 2], zoom: f32) -> bool {
    delta[0].hypot(delta[1]) * zoom >= DRAG_ACTIVATION_SCREEN_PX
}

pub(super) fn wheel_pan_translation(delta: Vec2, zoom: f32) -> Vec2 {
    Vec2::new(-delta.x, delta.y) / zoom.max(f32::EPSILON)
}

pub(super) fn snap_moved_axes(mut snap: CenterSnap, raw: Rect, delta: [f32; 2]) -> CenterSnap {
    if delta[0].abs() <= f32::EPSILON {
        snap.rect.x = raw.x;
        snap.x = None;
    }
    if delta[1].abs() <= f32::EPSILON {
        snap.rect.y = raw.y;
        snap.y = None;
    }
    snap
}

pub(super) fn fine_nudge_snap(
    snap: CenterSnap,
    raw: Rect,
    delta: [f32; 2],
    original: Rect,
) -> CenterSnap {
    let mut snap = snap_moved_axes(snap, raw, delta);
    let center_x = original.x + original.width * 0.5;
    let center_y = original.y + original.height * 0.5;
    if delta[0].abs() > f32::EPSILON
        && snap
            .x
            .is_some_and(|target| !moving_toward(center_x, delta[0], target))
    {
        snap.rect.x = raw.x;
        snap.x = None;
    }
    if delta[1].abs() > f32::EPSILON
        && snap
            .y
            .is_some_and(|target| !moving_toward(center_y, delta[1], target))
    {
        snap.rect.y = raw.y;
        snap.y = None;
    }
    snap
}

pub(super) fn moving_toward(center: f32, delta: f32, target: f32) -> bool {
    (target - center) * delta > f32::EPSILON
}

pub(super) fn active_center_snap(
    edit_state: &TwoDEditState,
    now: f64,
    preview_bounds: Option<Rect>,
) -> Option<CenterSnap> {
    match &edit_state.drag {
        Some(DragState::Move { snap, .. }) | Some(DragState::GamepadMove { snap, .. }) => {
            Some(*snap)
        }
        _ if now <= edit_state.keyboard_snap_until_s => preview_bounds
            .filter(|_| {
                edit_state.keyboard_snap.0.is_some() || edit_state.keyboard_snap.1.is_some()
            })
            .map(|rect| CenterSnap {
                rect,
                x: edit_state.keyboard_snap.0,
                y: edit_state.keyboard_snap.1,
            }),
        _ => None,
    }
}
