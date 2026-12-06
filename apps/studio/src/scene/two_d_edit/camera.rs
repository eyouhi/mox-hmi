use super::geometry::union_rect;
use super::snap::wheel_pan_translation;
use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn apply_wheel_2d(
    wheel_events: &mut MessageReader<'_, '_, MouseWheel>,
    pointer_on_canvas: bool,
    keyboard: &ButtonInput<KeyCode>,
    camera: &Camera,
    camera_transform: &GlobalTransform,
    transform: &mut Transform,
    projection: &mut Projection,
    camera_state: &mut TwoDCameraState,
    cursor: Option<Vec2>,
) {
    for event in wheel_events.read() {
        if !pointer_on_canvas {
            continue;
        }
        if input::wheel_intent(event, keyboard) == input::WheelIntent::Zoom {
            if event.y.abs() < f32::EPSILON {
                continue;
            }
            apply_zoom_2d(
                camera,
                camera_transform,
                transform,
                projection,
                camera_state,
                cursor,
                input::wheel_zoom_factor(event.y, event.unit),
            );
        } else if event.x.abs() > f32::EPSILON || event.y.abs() > f32::EPSILON {
            let offset = wheel_pan_translation(Vec2::new(event.x, event.y), camera_state.zoom);
            transform.translation.x += offset.x;
            transform.translation.y += offset.y;
        }
    }
    clamp_two_d_camera_view(transform);
}

pub(super) fn apply_pinch_2d(
    pinch_events: &mut MessageReader<'_, '_, CanvasPinch>,
    pointer_on_canvas: bool,
    camera: &Camera,
    camera_transform: &GlobalTransform,
    transform: &mut Transform,
    projection: &mut Projection,
    camera_state: &mut TwoDCameraState,
    cursor: Option<Vec2>,
) {
    if !pointer_on_canvas {
        for event in pinch_events.read() {
            let _ = event;
        }
        return;
    }
    for event in pinch_events.read() {
        if event.delta.abs() <= f32::EPSILON {
            continue;
        }
        apply_zoom_2d(
            camera,
            camera_transform,
            transform,
            projection,
            camera_state,
            cursor,
            input::pinch_zoom_factor(event.delta),
        );
    }
}

pub(super) fn apply_zoom_2d(
    camera: &Camera,
    camera_transform: &GlobalTransform,
    transform: &mut Transform,
    projection: &mut Projection,
    camera_state: &mut TwoDCameraState,
    anchor: Option<Vec2>,
    factor: f32,
) {
    let old_zoom = camera_state.zoom;
    let new_zoom = (old_zoom * factor).clamp(0.5, 4.0);
    if (new_zoom - old_zoom).abs() <= f32::EPSILON {
        return;
    }
    if let Some(anchor) = anchor
        && let Ok(world) = camera.viewport_to_world_2d(camera_transform, anchor)
    {
        let old_scale = 1.0 / old_zoom;
        let new_scale = 1.0 / new_zoom;
        let center = transform.translation.truncate();
        let anchor = Vec2::new(world.x, world.y);
        transform.translation.x += (anchor.x - center.x) * (1.0 - new_scale / old_scale);
        transform.translation.y += (anchor.y - center.y) * (1.0 - new_scale / old_scale);
    }
    camera_state.zoom = new_zoom;
    if let Projection::Orthographic(orthographic) = projection {
        orthographic.scale = 1.0 / new_zoom;
    }
    clamp_two_d_camera_view(transform);
}

pub(super) fn frame_selected_2d(
    nodes: &[UiNode],
    transform: &mut Transform,
    projection: &mut Projection,
    camera_state: &mut TwoDCameraState,
) {
    let selected = crate::bridge::selected_nodes();
    let Some(bounds) = union_rect(
        selected
            .iter()
            .filter_map(|id| nodes.iter().find(|node| &node.id == id))
            .map(|node| &node.rect),
    ) else {
        return;
    };
    let target_zoom = (800.0 / bounds.width.max(bounds.height).max(40.0)).clamp(0.5, 4.0);
    camera_state.zoom = target_zoom;
    if let Projection::Orthographic(orthographic) = projection {
        orthographic.scale = 1.0 / target_zoom;
    }
    let center = [
        bounds.x + bounds.width * 0.5,
        bounds.y + bounds.height * 0.5,
    ];
    let world = design_to_world(center, DESIGN_SIZE);
    transform.translation.x = world[0];
    transform.translation.y = world[1];
    clamp_two_d_camera_view(transform);
}

pub(super) fn apply_camera_view_2d(
    center: [f32; 2],
    zoom: f32,
    transform: &mut Transform,
    projection: &mut Projection,
    camera_state: &mut TwoDCameraState,
) {
    let zoom = zoom.clamp(0.5, 4.0);
    camera_state.zoom = zoom;
    if let Projection::Orthographic(orthographic) = projection {
        orthographic.scale = 1.0 / zoom;
    }
    let world = design_to_world(center, DESIGN_SIZE);
    transform.translation.x = world[0];
    transform.translation.y = world[1];
    clamp_two_d_camera_view(transform);
}

pub(super) fn reset_two_d_camera(
    transform: &mut Transform,
    projection: &mut Projection,
    camera_state: &mut TwoDCameraState,
) {
    camera_state.zoom = 1.0;
    if let Projection::Orthographic(orthographic) = projection {
        orthographic.scale = 1.0;
    }
    transform.translation.x = 0.0;
    transform.translation.y = 0.0;
    clamp_two_d_camera_view(transform);
}

pub(super) fn clamp_two_d_camera_view(transform: &mut Transform) {
    let limit = Vec2::new(DESIGN_SIZE[0] as f32, DESIGN_SIZE[1] as f32) * 0.5;
    transform.translation.x = transform.translation.x.clamp(-limit.x, limit.x);
    transform.translation.y = transform.translation.y.clamp(-limit.y, limit.y);
}

pub(super) fn local_design_to_world(point: [f32; 2], width: f32, height: f32) -> Vec2 {
    Vec2::new(point[0] - width * 0.5, height * 0.5 - point[1])
}

pub(super) fn view_center_design(camera: &Camera, transform: &GlobalTransform) -> Option<[f32; 2]> {
    let viewport_center = camera.logical_viewport_size()? * 0.5;
    let world = camera
        .viewport_to_world_2d(transform, viewport_center)
        .ok()?;
    let design = world_to_design([world.x, world.y], DESIGN_SIZE);
    Some([design[0].clamp(0.0, 1600.0), design[1].clamp(0.0, 900.0)])
}
