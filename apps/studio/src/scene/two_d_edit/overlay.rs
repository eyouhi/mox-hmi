use super::geometry::{
    active_nodes, cursor_design, grouped_previews, marquee_rect, node_local_to_design,
    rotated_corners, union_rect,
};
use super::pipe::{hit_node, pipe_points};
use super::preview::pipe_preview_node;
use super::snap::active_center_snap;
use super::*;

pub fn draw_two_d_overlay(
    cached: Res<CachedProject>,
    edit_state: Res<TwoDEditState>,
    camera_state: Res<TwoDCameraState>,
    time: Res<Time>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<
        (&Camera, &GlobalTransform),
        (With<Camera2d>, Without<DeleteFxOverlayCamera>),
    >,
    mut gizmos: Gizmos,
) {
    if !cached.is_two_d() || crate::bridge::WORKSPACE_MODE() == crate::bridge::WorkspaceMode::Run {
        return;
    }
    draw_grid(&mut gizmos);

    let Some(nodes) = active_nodes(&cached) else {
        return;
    };
    let selected = crate::bridge::selected_nodes();
    if !matches!(
        edit_state.drag,
        Some(DragState::Move { .. })
            | Some(DragState::Resize { .. })
            | Some(DragState::PipePoint { .. })
            | Some(DragState::Marquee { .. })
            | Some(DragState::Pan { .. })
            | Some(DragState::GamepadMove { .. })
    ) && let Ok(window) = window_query.single()
        && let Some(cursor) = window.cursor_position()
        && input::pointer_over_canvas(cursor)
        && let Ok((camera, camera_transform)) = camera_query.single()
        && let Some(point) = cursor_design(camera, camera_transform, cursor)
        && let Some(hovered) = hit_node(nodes, point, camera_state.zoom)
        && !selected.contains(&hovered.id)
    {
        draw_hover_glow(&mut gizmos, hovered, camera_state.zoom);
    }
    let selected_nodes = selected
        .iter()
        .filter_map(|id| nodes.iter().find(|node| &node.id == id))
        .collect::<Vec<_>>();
    let previews = selection_previews(&edit_state, &selected_nodes);
    let preview_rects = previews.iter().map(|(_, rect)| rect).collect::<Vec<_>>();
    let preview_bounds = union_rect(preview_rects.into_iter());
    let selection_center = preview_bounds.map(|rect| {
        design_to_world(
            [rect.x + rect.width * 0.5, rect.y + rect.height * 0.5],
            DESIGN_SIZE,
        )
    });
    draw_selection(
        &mut gizmos,
        &selected_nodes,
        &previews,
        preview_bounds,
        camera_state.zoom,
        &edit_state,
    );

    let snap = active_center_snap(&edit_state, time.elapsed_secs_f64(), preview_bounds);
    if let Some(snap) = snap {
        draw_center_snap(&mut gizmos, snap, selection_center, camera_state.zoom);
    }
    draw_pipe_snap(&mut gizmos, &edit_state, nodes, camera_state.zoom);
    draw_marquee(&mut gizmos, edit_state.drag.as_ref());
    draw_drawing_preview(&mut gizmos, edit_state.drawing.as_ref());
}

pub(super) fn draw_drawing_preview(gizmos: &mut Gizmos, drawing: Option<&DrawingSession>) {
    let Some(drawing) = drawing else {
        return;
    };
    let color = Color::srgb(0.27, 0.87, 1.0);
    match drawing {
        DrawingSession::Pen { points, cursor, .. } => {
            let world_points = points
                .iter()
                .map(|point| design_to_world(*point, DESIGN_SIZE))
                .collect::<Vec<_>>();
            for segment in world_points.windows(2) {
                gizmos.line_2d(
                    Vec2::new(segment[0][0], segment[0][1]),
                    Vec2::new(segment[1][0], segment[1][1]),
                    color,
                );
            }
            if let Some(last) = world_points.last() {
                let cursor = design_to_world(*cursor, DESIGN_SIZE);
                gizmos.line_2d(
                    Vec2::new(last[0], last[1]),
                    Vec2::new(cursor[0], cursor[1]),
                    Color::srgba(0.27, 0.87, 1.0, 0.55),
                );
            }
            for point in &world_points {
                gizmos.circle_2d(
                    Vec2::new(point[0], point[1]),
                    4.0,
                    Color::srgb(0.8, 0.98, 1.0),
                );
            }
        }
        DrawingSession::Rectangle { start, current } => {
            let rect = Rect {
                x: start[0].min(current[0]),
                y: start[1].min(current[1]),
                width: (start[0] - current[0]).abs(),
                height: (start[1] - current[1]).abs(),
            };
            let center = design_to_world(
                [rect.x + rect.width * 0.5, rect.y + rect.height * 0.5],
                DESIGN_SIZE,
            );
            gizmos.rect_2d(
                Isometry2d::new(Vec2::new(center[0], center[1]), Rot2::IDENTITY),
                Vec2::new(rect.width, rect.height),
                color,
            );
        }
    }
}

pub(super) fn draw_grid(gizmos: &mut Gizmos) {
    let grid_minor = Color::srgba(0.12, 0.25, 0.29, 0.18);
    let grid_major = Color::srgba(0.18, 0.38, 0.42, 0.25);
    for x in (0..=1600).step_by(50) {
        let world = design_to_world([x as f32, 0.0], DESIGN_SIZE);
        let bottom = design_to_world([x as f32, 900.0], DESIGN_SIZE);
        let color = if x % 200 == 0 { grid_major } else { grid_minor };
        gizmos.line_2d(
            Vec2::new(world[0], world[1]),
            Vec2::new(bottom[0], bottom[1]),
            color,
        );
    }
    for y in (0..=900).step_by(50) {
        let world = design_to_world([0.0, y as f32], DESIGN_SIZE);
        let right = design_to_world([1600.0, y as f32], DESIGN_SIZE);
        let color = if y % 200 == 0 { grid_major } else { grid_minor };
        gizmos.line_2d(
            Vec2::new(world[0], world[1]),
            Vec2::new(right[0], right[1]),
            color,
        );
    }
}

pub(super) fn selection_previews(
    edit_state: &TwoDEditState,
    selected_nodes: &[&UiNode],
) -> Vec<(String, Rect)> {
    match &edit_state.drag {
        Some(DragState::Move {
            originals,
            bounds_original,
            bounds_preview,
            ..
        })
        | Some(DragState::GamepadMove {
            originals,
            bounds_original,
            bounds_preview,
            ..
        }) => grouped_previews(originals, *bounds_original, *bounds_preview),
        Some(DragState::Resize {
            node_id, preview, ..
        }) => vec![(node_id.clone(), *preview)],
        _ => selected_nodes
            .iter()
            .map(|node| (node.id.clone(), node.rect))
            .collect(),
    }
}

pub(super) fn draw_selection(
    gizmos: &mut Gizmos,
    selected_nodes: &[&UiNode],
    previews: &[(String, Rect)],
    preview_bounds: Option<Rect>,
    zoom: f32,
    edit_state: &TwoDEditState,
) {
    for node in selected_nodes {
        if pipe_points(node).is_some() {
            let preview = pipe_preview_node(edit_state, node).unwrap_or_else(|| (*node).clone());
            draw_pipe_selection(gizmos, &preview, zoom);
            continue;
        }
        let rect = previews
            .iter()
            .find(|(id, _)| id == &node.id)
            .map(|(_, rect)| *rect)
            .unwrap_or(node.rect);
        let center = design_to_world(
            [rect.x + rect.width * 0.5, rect.y + rect.height * 0.5],
            DESIGN_SIZE,
        );
        let rotation = Rot2::radians(-node.rotation_deg.to_radians());
        let primary = crate::bridge::selected_node().as_deref() == Some(node.id.as_str());
        gizmos.rect_2d(
            Isometry2d::new(Vec2::new(center[0], center[1]), rotation),
            Vec2::new(rect.width, rect.height),
            if primary {
                Color::srgb(0.22, 0.9, 0.83)
            } else {
                Color::srgba(0.22, 0.9, 0.83, 0.62)
            },
        );
    }
    if selected_nodes.len() == 1 {
        let node = selected_nodes[0];
        if pipe_points(node).is_some() {
            return;
        }
        let rect = previews
            .iter()
            .find(|(id, _)| id == &node.id)
            .map(|(_, rect)| *rect)
            .unwrap_or(node.rect);
        for corner in rotated_corners(rect, node.rotation_deg) {
            let world = design_to_world(corner, DESIGN_SIZE);
            gizmos.circle_2d(
                Vec2::new(world[0], world[1]),
                5.0 / zoom,
                Color::srgb(0.8, 1.0, 0.97),
            );
        }
    } else if let Some(bounds) = preview_bounds {
        let center = design_to_world(
            [
                bounds.x + bounds.width * 0.5,
                bounds.y + bounds.height * 0.5,
            ],
            DESIGN_SIZE,
        );
        gizmos.rect_2d(
            Isometry2d::new(Vec2::new(center[0], center[1]), Rot2::IDENTITY),
            Vec2::new(bounds.width, bounds.height),
            Color::srgba(0.22, 0.9, 0.83, 0.32),
        );
    }
}

pub(super) fn draw_pipe_selection(gizmos: &mut Gizmos, node: &UiNode, zoom: f32) {
    let Some(points) = pipe_points(node) else {
        return;
    };
    let color = Color::srgb(0.36, 0.95, 0.88);
    let world_points = points
        .iter()
        .map(|point| {
            let design = node_local_to_design(node, *point);
            design_to_world(design, DESIGN_SIZE)
        })
        .collect::<Vec<_>>();
    for segment in world_points.windows(2) {
        gizmos.line_2d(
            Vec2::new(segment[0][0], segment[0][1]),
            Vec2::new(segment[1][0], segment[1][1]),
            Color::srgba(0.36, 0.95, 0.88, 0.45),
        );
    }
    for (index, point) in world_points.iter().enumerate() {
        let endpoint = index == 0 || index + 1 == world_points.len();
        gizmos.circle_2d(
            Vec2::new(point[0], point[1]),
            (if endpoint { 7.0 } else { 5.5 }) / zoom.max(f32::EPSILON),
            color,
        );
    }
}

pub(super) fn draw_pipe_snap(
    gizmos: &mut Gizmos,
    edit_state: &TwoDEditState,
    nodes: &[UiNode],
    zoom: f32,
) {
    let Some(DragState::PipePoint { snap, .. }) = &edit_state.drag else {
        return;
    };
    let guide = Color::srgba(0.95, 0.72, 0.29, 0.92);
    if let Some(x) = snap.x {
        let top = design_to_world([x, 0.0], DESIGN_SIZE);
        let bottom = design_to_world([x, DESIGN_SIZE[1] as f32], DESIGN_SIZE);
        gizmos.line_2d(
            Vec2::new(top[0], top[1]),
            Vec2::new(bottom[0], bottom[1]),
            guide,
        );
    }
    if let Some(y) = snap.y {
        let left = design_to_world([0.0, y], DESIGN_SIZE);
        let right = design_to_world([DESIGN_SIZE[0] as f32, y], DESIGN_SIZE);
        gizmos.line_2d(
            Vec2::new(left[0], left[1]),
            Vec2::new(right[0], right[1]),
            guide,
        );
    }
    let point = design_to_world(snap.point, DESIGN_SIZE);
    if let Some(anchor) = snap.axis.horizontal_from {
        let anchor = design_to_world(anchor, DESIGN_SIZE);
        gizmos.line_2d(
            Vec2::new(anchor[0], anchor[1]),
            Vec2::new(point[0], point[1]),
            guide,
        );
    }
    if let Some(anchor) = snap.axis.vertical_from {
        let anchor = design_to_world(anchor, DESIGN_SIZE);
        gizmos.line_2d(
            Vec2::new(anchor[0], anchor[1]),
            Vec2::new(point[0], point[1]),
            guide,
        );
    }
    if snap.engaged() {
        gizmos.circle_2d(
            Vec2::new(point[0], point[1]),
            9.0 / zoom.max(f32::EPSILON),
            guide,
        );
    }
    if let Some(device_id) = snap.device_id.as_deref()
        && let Some(device) = nodes.iter().find(|node| node.id == device_id)
    {
        let center = design_to_world(
            [
                device.rect.x + device.rect.width * 0.5,
                device.rect.y + device.rect.height * 0.5,
            ],
            DESIGN_SIZE,
        );
        gizmos.rect_2d(
            Isometry2d::new(
                Vec2::new(center[0], center[1]),
                Rot2::radians(-device.rotation_deg.to_radians()),
            ),
            Vec2::new(
                device.rect.width + 8.0 / zoom,
                device.rect.height + 8.0 / zoom,
            ),
            guide,
        );
    }
}

pub(super) fn draw_center_snap(
    gizmos: &mut Gizmos,
    snap: CenterSnap,
    selection_center: Option<[f32; 3]>,
    zoom: f32,
) {
    let guide = Color::srgba(0.95, 0.72, 0.29, 0.92);
    if let Some(x) = snap.x {
        let top = design_to_world([x, 0.0], DESIGN_SIZE);
        let bottom = design_to_world([x, DESIGN_SIZE[1] as f32], DESIGN_SIZE);
        gizmos.line_2d(
            Vec2::new(top[0], top[1]),
            Vec2::new(bottom[0], bottom[1]),
            guide,
        );
    }
    if let Some(y) = snap.y {
        let left = design_to_world([0.0, y], DESIGN_SIZE);
        let right = design_to_world([DESIGN_SIZE[0] as f32, y], DESIGN_SIZE);
        gizmos.line_2d(
            Vec2::new(left[0], left[1]),
            Vec2::new(right[0], right[1]),
            guide,
        );
    }
    if (snap.x.is_some() || snap.y.is_some())
        && let Some(center) = selection_center
    {
        gizmos.circle_2d(Vec2::new(center[0], center[1]), 4.0 / zoom, guide);
    }
}

pub(super) fn draw_marquee(gizmos: &mut Gizmos, drag: Option<&DragState>) {
    let Some(DragState::Marquee { start, current, .. }) = drag else {
        return;
    };
    let marquee = marquee_rect(*start, *current);
    let corners = [
        design_to_world([marquee.x, marquee.y], DESIGN_SIZE),
        design_to_world([marquee.right(), marquee.y], DESIGN_SIZE),
        design_to_world([marquee.right(), marquee.bottom()], DESIGN_SIZE),
        design_to_world([marquee.x, marquee.bottom()], DESIGN_SIZE),
    ];
    let color = Color::srgba(0.35, 0.88, 0.98, 0.95);
    for index in 0..4 {
        let from = corners[index];
        let to = corners[(index + 1) % 4];
        gizmos.line_2d(Vec2::new(from[0], from[1]), Vec2::new(to[0], to[1]), color);
    }
}

pub(super) fn draw_hover_glow(gizmos: &mut Gizmos, node: &UiNode, zoom: f32) {
    let center = [
        node.rect.x + node.rect.width * 0.5,
        node.rect.y + node.rect.height * 0.5,
    ];
    let world = design_to_world(center, DESIGN_SIZE);
    let rotation = Rot2::radians(-node.rotation_deg.to_radians());
    for (expand_px, alpha) in [(6.0, 0.06), (3.0, 0.13), (0.0, 0.34)] {
        let expand = expand_px / zoom.max(f32::EPSILON);
        gizmos.rect_2d(
            Isometry2d::new(Vec2::new(world[0], world[1]), rotation),
            Vec2::new(
                node.rect.width + expand * 2.0,
                node.rect.height + expand * 2.0,
            ),
            Color::srgba(0.35, 0.88, 0.98, alpha),
        );
    }
}
