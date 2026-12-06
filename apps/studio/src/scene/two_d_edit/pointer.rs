use super::camera::{
    apply_camera_view_2d, apply_pinch_2d, apply_wheel_2d, clamp_two_d_camera_view,
    frame_selected_2d, reset_two_d_camera,
};
use super::drag::{begin_left_press, finish_left_release, update_active_drag};
use super::gamepad::{apply_gamepad_2d, finish_gamepad_move};
use super::geometry::{active_nodes, cursor_design, editor_modifier_pressed};
use super::keyboard::apply_keyboard_2d;
use super::snap::finish_pan_release;
use super::*;

#[allow(clippy::too_many_arguments)]
pub fn two_d_input(
    cached: Res<CachedProject>,
    cameras: Res<HmiCameras>,
    visual_index: Res<TwoDVisualIndex>,
    time: Res<Time>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    pad: Res<GamepadState>,
    mut wheel_events: MessageReader<MouseWheel>,
    mut pinch_events: MessageReader<CanvasPinch>,
    mut camera_query: TwoDCameraQuery<'_, '_>,
    mut root_query: TwoDRootQuery<'_, '_>,
    mut child_transforms: TwoDChildTransformQuery<'_, '_>,
    mut edit_state: ResMut<TwoDEditState>,
    mut camera_state: ResMut<TwoDCameraState>,
    mut camera_sync: Local<CameraSync>,
) {
    let current_command = crate::bridge::camera_command_revision();
    let command = if current_command != camera_sync.command_revision {
        camera_sync.command_revision = current_command;
        crate::bridge::camera_command()
    } else {
        None
    };
    if !cached.is_two_d() {
        reset_two_d_input(
            &cached,
            &mut wheel_events,
            &mut pinch_events,
            &mut edit_state,
        );
        return;
    }
    let Some(nodes) = active_nodes(&cached) else {
        return;
    };
    let Ok(window) = window_query.single() else {
        return;
    };
    let Ok((camera, camera_transform, mut transform, mut projection)) =
        camera_query.get_mut(cameras.two_d)
    else {
        return;
    };
    let current_reset = crate::bridge::camera_reset_revision();
    if current_reset != camera_sync.reset_revision {
        camera_sync.reset_revision = current_reset;
        reset_two_d_camera(&mut transform, &mut projection, &mut camera_state);
    }
    match command {
        Some(crate::bridge::CameraCommand::View2d { center, zoom }) => {
            apply_camera_view_2d(
                center,
                zoom,
                &mut transform,
                &mut projection,
                &mut camera_state,
            );
        }
        Some(crate::bridge::CameraCommand::Focus2d) => {
            frame_selected_2d(nodes, &mut transform, &mut projection, &mut camera_state);
        }
        _ => {}
    }
    let cursor = window.cursor_position();
    let pointer_on_canvas = cursor.is_some_and(input::pointer_over_canvas);
    let viewport_center = camera.logical_viewport_size().map(|size| size * 0.5);
    let anchor = cursor.or(viewport_center);
    let Some(point) = anchor.and_then(|anchor| cursor_design(camera, camera_transform, anchor))
    else {
        return;
    };
    let run_mode = crate::bridge::WORKSPACE_MODE() == crate::bridge::WorkspaceMode::Run;

    let canvas_tool = crate::bridge::canvas_tool();
    if !run_mode && canvas_tool != crate::bridge::CanvasTool::Select {
        handle_drawing_input(
            canvas_tool,
            point,
            pointer_on_canvas,
            &mouse_buttons,
            &keyboard,
            time.elapsed_secs_f64(),
            &mut edit_state,
        );
        apply_wheel_2d(
            &mut wheel_events,
            pointer_on_canvas,
            &keyboard,
            camera,
            camera_transform,
            &mut transform,
            &mut projection,
            &mut camera_state,
            cursor,
        );
        apply_pinch_2d(
            &mut pinch_events,
            pointer_on_canvas,
            camera,
            camera_transform,
            &mut transform,
            &mut projection,
            &mut camera_state,
            cursor,
        );
        return;
    }

    if update_pan(
        &mouse_buttons,
        &keyboard,
        pointer_on_canvas,
        point,
        &mut transform,
        &mut edit_state,
    ) {
        return;
    }

    if pointer_on_canvas && mouse_buttons.just_pressed(MouseButton::Left) {
        begin_left_press(
            nodes,
            point,
            run_mode,
            editor_modifier_pressed(&keyboard),
            input::alt_pressed(&keyboard),
            camera_state.zoom,
            &mut edit_state,
        );
    }

    let continuing_drag = matches!(
        edit_state.drag,
        Some(DragState::Move { .. })
            | Some(DragState::Resize { .. })
            | Some(DragState::PipePoint { .. })
            | Some(DragState::Marquee { .. })
    );
    if (pointer_on_canvas || continuing_drag)
        && mouse_buttons.pressed(MouseButton::Left)
        && !update_active_drag(
            nodes,
            &mut edit_state,
            &mut root_query,
            point,
            time.elapsed_secs_f64(),
            camera_state.zoom,
            input::shift_pressed(&keyboard),
            &visual_index,
            &mut child_transforms,
        )
    {
        return;
    }

    if mouse_buttons.just_released(MouseButton::Left) {
        finish_left_release(&cached, nodes, &mut edit_state);
    }

    apply_wheel_2d(
        &mut wheel_events,
        pointer_on_canvas,
        &keyboard,
        camera,
        camera_transform,
        &mut transform,
        &mut projection,
        &mut camera_state,
        cursor,
    );
    apply_pinch_2d(
        &mut pinch_events,
        pointer_on_canvas,
        camera,
        camera_transform,
        &mut transform,
        &mut projection,
        &mut camera_state,
        cursor,
    );

    if !apply_keyboard_2d(
        &cached,
        nodes,
        &keyboard,
        time.elapsed_secs_f64(),
        &mut edit_state,
        &mut camera_state,
        &mut transform,
        &mut projection,
    ) {
        return;
    }

    apply_gamepad_2d(
        &cached,
        nodes,
        &pad,
        time.delta_secs().min(0.05),
        time.elapsed_secs_f64(),
        anchor,
        camera,
        camera_transform,
        &mut transform,
        &mut projection,
        &mut camera_state,
        &mut edit_state,
        &mut root_query,
    );

    finish_pan_release(&mouse_buttons, &keyboard, &mut edit_state);
}

pub(super) fn reset_two_d_input(
    cached: &CachedProject,
    wheel_events: &mut MessageReader<'_, '_, MouseWheel>,
    pinch_events: &mut MessageReader<'_, '_, CanvasPinch>,
    edit_state: &mut TwoDEditState,
) {
    finish_gamepad_move(cached, edit_state);
    for _event in wheel_events.read() {}
    for _event in pinch_events.read() {}
    edit_state.drag = None;
    edit_state.drawing = None;
    edit_state.keyboard_snap = (None, None);
}

pub(super) fn update_pan(
    mouse_buttons: &ButtonInput<MouseButton>,
    keyboard: &ButtonInput<KeyCode>,
    pointer_on_canvas: bool,
    point: [f32; 2],
    transform: &mut Transform,
    edit_state: &mut TwoDEditState,
) -> bool {
    let continuing_pan = matches!(edit_state.drag, Some(DragState::Pan { .. }));
    let pan_requested = (pointer_on_canvas || continuing_pan)
        && (mouse_buttons.pressed(MouseButton::Middle)
            || (mouse_buttons.pressed(MouseButton::Left)
                && (keyboard.pressed(KeyCode::Space) || continuing_pan)));
    if !pan_requested {
        if matches!(edit_state.drag, Some(DragState::Pan { .. }))
            && let Some(DragState::Pan {
                last_world,
                start_world,
                clear_on_click,
            }) = edit_state.drag.take()
            && clear_on_click
            && (last_world - start_world).length_squared() <= f32::EPSILON
        {
            crate::bridge::select_node(None);
        }
        return false;
    }

    let current = Vec2::new(point[0], point[1]);
    let last = match edit_state.drag.as_ref() {
        Some(DragState::Pan { last_world, .. }) => *last_world,
        _ => {
            edit_state.drag = Some(DragState::Pan {
                last_world: current,
                start_world: current,
                clear_on_click: false,
            });
            current
        }
    };
    if (current - last).length_squared() > f32::EPSILON {
        let previous_world = design_to_world([last.x, last.y], DESIGN_SIZE);
        let current_world = design_to_world([current.x, current.y], DESIGN_SIZE);
        transform.translation.x -= current_world[0] - previous_world[0];
        transform.translation.y -= current_world[1] - previous_world[1];
        if let Some(DragState::Pan { last_world, .. }) = edit_state.drag.as_mut() {
            *last_world = current;
        }
    }
    clamp_two_d_camera_view(transform);
    true
}

pub(super) fn handle_drawing_input(
    tool: crate::bridge::CanvasTool,
    point: [f32; 2],
    pointer_on_canvas: bool,
    mouse_buttons: &ButtonInput<MouseButton>,
    keyboard: &ButtonInput<KeyCode>,
    now: f64,
    edit_state: &mut TwoDEditState,
) {
    let session_matches = matches!(
        (tool, edit_state.drawing.as_ref()),
        (
            crate::bridge::CanvasTool::Pen,
            Some(DrawingSession::Pen { .. })
        ) | (
            crate::bridge::CanvasTool::Rectangle,
            Some(DrawingSession::Rectangle { .. })
        ) | (crate::bridge::CanvasTool::Text, None)
            | (crate::bridge::CanvasTool::Select, _)
    );
    if !session_matches {
        edit_state.drawing = None;
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        edit_state.drawing = None;
        crate::bridge::set_canvas_tool(crate::bridge::CanvasTool::Select);
        return;
    }

    match tool {
        crate::bridge::CanvasTool::Pen => {
            if keyboard.just_pressed(KeyCode::Enter)
                || mouse_buttons.just_pressed(MouseButton::Right)
            {
                finish_pen_stroke(edit_state);
                return;
            }
            let mut finish = false;
            match &mut edit_state.drawing {
                Some(DrawingSession::Pen {
                    points,
                    cursor,
                    last_click_s,
                }) => {
                    *cursor = point;
                    if pointer_on_canvas && mouse_buttons.just_pressed(MouseButton::Left) {
                        let close_to_last = points.last().is_some_and(|last| {
                            (last[0] - point[0]).hypot(last[1] - point[1]) <= 10.0
                        });
                        if close_to_last && now - *last_click_s <= 0.36 && points.len() >= 2 {
                            finish = true;
                        } else {
                            points.push(point);
                            *last_click_s = now;
                            if points.len() >= 256 {
                                finish = true;
                            }
                        }
                    }
                }
                _ => {
                    if pointer_on_canvas && mouse_buttons.just_pressed(MouseButton::Left) {
                        edit_state.drawing = Some(DrawingSession::Pen {
                            points: vec![point],
                            cursor: point,
                            last_click_s: now,
                        });
                    }
                }
            }
            if finish {
                finish_pen_stroke(edit_state);
            }
        }
        crate::bridge::CanvasTool::Rectangle => {
            if keyboard.just_pressed(KeyCode::Enter) {
                finish_rectangle(edit_state);
                return;
            }
            match &mut edit_state.drawing {
                Some(DrawingSession::Rectangle { current, .. }) => {
                    *current = point;
                }
                _ => {
                    if pointer_on_canvas && mouse_buttons.just_pressed(MouseButton::Left) {
                        edit_state.drawing = Some(DrawingSession::Rectangle {
                            start: point,
                            current: point,
                        });
                    }
                }
            }
            if mouse_buttons.just_released(MouseButton::Left) {
                finish_rectangle(edit_state);
            }
        }
        crate::bridge::CanvasTool::Text => {
            if pointer_on_canvas && mouse_buttons.just_pressed(MouseButton::Left) {
                match crate::bridge::draw_text_at(point) {
                    Ok(_) => {}
                    Err(error) => {
                        crate::bridge::set_notice(crate::bridge::NoticeLevel::Error, error)
                    }
                }
            }
        }
        crate::bridge::CanvasTool::Select => {
            edit_state.drawing = None;
        }
    }
}

pub(super) fn finish_pen_stroke(edit_state: &mut TwoDEditState) {
    let Some(DrawingSession::Pen { points, .. }) = edit_state.drawing.take() else {
        return;
    };
    if points.len() < 2 {
        edit_state.drawing = None;
        return;
    }
    if let Err(error) = crate::bridge::draw_freehand_stroke(points) {
        crate::bridge::set_notice(crate::bridge::NoticeLevel::Error, error);
    }
}

pub(super) fn finish_rectangle(edit_state: &mut TwoDEditState) {
    let Some(DrawingSession::Rectangle { start, current }) = edit_state.drawing.take() else {
        return;
    };
    if (start[0] - current[0]).abs() < 8.0 && (start[1] - current[1]).abs() < 8.0 {
        return;
    }
    if let Err(error) = crate::bridge::draw_panel_rect(start, current) {
        crate::bridge::set_notice(crate::bridge::NoticeLevel::Error, error);
    }
}
