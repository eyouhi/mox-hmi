use super::*;

pub(super) fn union_rect<'a>(rects: impl Iterator<Item = &'a Rect>) -> Option<Rect> {
    let mut bounds: Option<Rect> = None;
    for rect in rects {
        bounds = Some(match bounds {
            Some(current) => {
                let left = current.x.min(rect.x);
                let top = current.y.min(rect.y);
                let right = current.right().max(rect.right());
                let bottom = current.bottom().max(rect.bottom());
                Rect {
                    x: left,
                    y: top,
                    width: right - left,
                    height: bottom - top,
                }
            }
            None => *rect,
        });
    }
    bounds
}

pub(super) fn rect_intersects(left: Rect, right: Rect) -> bool {
    left.x <= right.right()
        && left.right() >= right.x
        && left.y <= right.bottom()
        && left.bottom() >= right.y
}

pub(super) fn rotated_bounds(node: &UiNode) -> Rect {
    let corners = rotated_corners(node.rect, node.rotation_deg);
    let left = corners
        .iter()
        .map(|corner| corner[0])
        .fold(f32::INFINITY, f32::min);
    let right = corners
        .iter()
        .map(|corner| corner[0])
        .fold(f32::NEG_INFINITY, f32::max);
    let top = corners
        .iter()
        .map(|corner| corner[1])
        .fold(f32::INFINITY, f32::min);
    let bottom = corners
        .iter()
        .map(|corner| corner[1])
        .fold(f32::NEG_INFINITY, f32::max);
    Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

pub(super) fn editor_modifier_pressed(keyboard: &ButtonInput<KeyCode>) -> bool {
    input::shift_pressed(keyboard)
        || keyboard.pressed(KeyCode::SuperLeft)
        || keyboard.pressed(KeyCode::SuperRight)
        || keyboard.pressed(KeyCode::ControlLeft)
        || keyboard.pressed(KeyCode::ControlRight)
}

pub(super) fn selected_unlocked_nodes<'a>(
    nodes: &'a [UiNode],
    selected: &[String],
) -> Vec<&'a UiNode> {
    selected
        .iter()
        .filter_map(|id| nodes.iter().find(|node| &node.id == id))
        .filter(|node| !node.locked && node.visible)
        .collect()
}

pub(super) fn node_rects(nodes: &[&UiNode]) -> Vec<(String, Rect)> {
    nodes
        .iter()
        .map(|node| (node.id.clone(), node.rect))
        .collect()
}

pub(super) fn grouped_previews(
    originals: &[(String, Rect)],
    original_bounds: Rect,
    preview_bounds: Rect,
) -> Vec<(String, Rect)> {
    let delta = [
        preview_bounds.x - original_bounds.x,
        preview_bounds.y - original_bounds.y,
    ];
    originals
        .iter()
        .map(|(id, rect)| {
            (
                id.clone(),
                Rect {
                    x: rect.x + delta[0],
                    y: rect.y + delta[1],
                    ..*rect
                },
            )
        })
        .collect()
}

pub(super) fn clamped_group_move(bounds: Rect, delta: [f32; 2]) -> Rect {
    let min_dx = -bounds.x;
    let max_dx = (DESIGN_SIZE[0] as f32 - bounds.right()).max(min_dx);
    let min_dy = -bounds.y;
    let max_dy = (DESIGN_SIZE[1] as f32 - bounds.bottom()).max(min_dy);
    Rect {
        x: bounds.x + delta[0].clamp(min_dx, max_dx),
        y: bounds.y + delta[1].clamp(min_dy, max_dy),
        ..bounds
    }
}

pub(super) fn marquee_rect(start: [f32; 2], current: [f32; 2]) -> Rect {
    Rect {
        x: start[0].min(current[0]),
        y: start[1].min(current[1]),
        width: (current[0] - start[0]).abs(),
        height: (current[1] - start[1]).abs(),
    }
}

pub(super) fn nodes_intersecting_marquee(nodes: &[UiNode], marquee: Rect) -> Vec<String> {
    nodes
        .iter()
        .filter(|node| node.visible && canvas_pickable(node))
        .filter(|node| rect_intersects(rotated_bounds(node), marquee))
        .map(|node| node.id.clone())
        .collect()
}

pub(super) fn canvas_pickable(node: &UiNode) -> bool {
    node.id != "node.bg" && !matches!(node.widget, Widget2D::Backdrop { .. })
}

pub(super) fn active_nodes(cached: &CachedProject) -> Option<&[UiNode]> {
    let project = cached.project.as_ref()?;
    let screen_id = cached.screen_id.as_ref()?;
    match project.screen(screen_id)? {
        Screen::TwoD { nodes, .. } => Some(nodes),
        Screen::ThreeD { .. } => None,
    }
}

pub(super) fn cursor_design(
    camera: &Camera,
    camera_transform: &GlobalTransform,
    cursor: Vec2,
) -> Option<[f32; 2]> {
    let world = camera.viewport_to_world_2d(camera_transform, cursor).ok()?;
    Some(world_to_design([world.x, world.y], DESIGN_SIZE))
}

pub(super) fn rotated_corners(rect: Rect, rotation_deg: f32) -> [[f32; 2]; 4] {
    let center = [rect.x + rect.width * 0.5, rect.y + rect.height * 0.5];
    let angle = rotation_deg.to_radians();
    let (sin, cos) = angle.sin_cos();
    [
        [-rect.width * 0.5, -rect.height * 0.5],
        [rect.width * 0.5, -rect.height * 0.5],
        [rect.width * 0.5, rect.height * 0.5],
        [-rect.width * 0.5, rect.height * 0.5],
    ]
    .map(|corner| {
        [
            center[0] + corner[0] * cos - corner[1] * sin,
            center[1] + corner[0] * sin + corner[1] * cos,
        ]
    })
}

pub(super) fn node_local_to_design(node: &UiNode, local: [f32; 2]) -> [f32; 2] {
    let center = [
        node.rect.x + node.rect.width * 0.5,
        node.rect.y + node.rect.height * 0.5,
    ];
    let offset = [
        local[0] - node.rect.width * 0.5,
        local[1] - node.rect.height * 0.5,
    ];
    let angle = node.rotation_deg.to_radians();
    let (sin, cos) = angle.sin_cos();
    [
        center[0] + offset[0] * cos - offset[1] * sin,
        center[1] + offset[0] * sin + offset[1] * cos,
    ]
}

pub(super) fn design_to_node_local(node: &UiNode, point: [f32; 2]) -> [f32; 2] {
    design_to_rect_local(node.rect, node.rotation_deg, point)
}

pub(super) fn design_to_rect_local(rect: Rect, rotation_deg: f32, point: [f32; 2]) -> [f32; 2] {
    let center = [rect.x + rect.width * 0.5, rect.y + rect.height * 0.5];
    let offset = [point[0] - center[0], point[1] - center[1]];
    let angle = -rotation_deg.to_radians();
    let (sin, cos) = angle.sin_cos();
    let local = [
        offset[0] * cos - offset[1] * sin,
        offset[0] * sin + offset[1] * cos,
    ];
    [local[0] + rect.width * 0.5, local[1] + rect.height * 0.5]
}
