use super::geometry::{
    canvas_pickable, design_to_node_local, design_to_rect_local, node_local_to_design,
    rotated_corners,
};
use super::*;

pub(super) fn pipe_points(node: &UiNode) -> Option<&[[f32; 2]]> {
    match &node.widget {
        Widget2D::Pipe { points, .. } => Some(points),
        _ => None,
    }
}

pub(super) fn pipe_handle_at(node: &UiNode, point: [f32; 2], radius: f32) -> Option<usize> {
    let points = pipe_points(node)?;
    points
        .iter()
        .enumerate()
        .filter_map(|(index, local)| {
            let position = node_local_to_design(node, *local);
            let distance = (point[0] - position[0]).hypot(point[1] - position[1]);
            (distance <= radius).then_some((index, distance))
        })
        .min_by(|left, right| left.1.total_cmp(&right.1))
        .map(|(index, _)| index)
}

pub(super) fn nearest_axis(value: f32, targets: &[f32], tolerance: f32) -> Option<f32> {
    targets
        .iter()
        .copied()
        .filter(|target| target.is_finite())
        .filter_map(|target| {
            let distance = (target - value).abs();
            (distance <= tolerance).then_some((distance, target))
        })
        .min_by(|left, right| left.0.total_cmp(&right.0))
        .map(|(_, target)| target)
}

pub(super) fn pipe_axis_snap(
    node: &UiNode,
    index: usize,
    raw: [f32; 2],
    min_segment_length: f32,
) -> PipeAxisSnap {
    let Some(points) = pipe_points(node) else {
        return PipeAxisSnap::default();
    };
    let angle_tolerance = PIPE_AXIS_SNAP_DEGREES.to_radians();
    let mut horizontal: Option<(f32, [f32; 2])> = None;
    let mut vertical: Option<(f32, [f32; 2])> = None;
    for neighbor in [
        index.checked_sub(1),
        (index + 1 < points.len()).then_some(index + 1),
    ]
    .into_iter()
    .flatten()
    {
        let anchor = node_local_to_design(node, points[neighbor]);
        let delta = [raw[0] - anchor[0], raw[1] - anchor[1]];
        if delta[0].hypot(delta[1]) < min_segment_length {
            continue;
        }
        let angle = delta[1].atan2(delta[0]).abs();
        let horizontal_deviation = angle.min(std::f32::consts::PI - angle);
        let vertical_deviation = (std::f32::consts::FRAC_PI_2 - angle).abs();
        if horizontal_deviation <= angle_tolerance
            && horizontal.is_none_or(|(current, _)| horizontal_deviation < current)
        {
            horizontal = Some((horizontal_deviation, anchor));
        }
        if vertical_deviation <= angle_tolerance
            && vertical.is_none_or(|(current, _)| vertical_deviation < current)
        {
            vertical = Some((vertical_deviation, anchor));
        }
    }
    PipeAxisSnap {
        horizontal_from: horizontal.map(|(_, anchor)| anchor),
        vertical_from: vertical.map(|(_, anchor)| anchor),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn snap_pipe_point(
    node: &UiNode,
    index: usize,
    raw: [f32; 2],
    is_endpoint: bool,
    nodes: &[UiNode],
    targets: &CenterSnapTargets,
    zoom: f32,
    allow_axis_snap: bool,
) -> PointSnap {
    let zoom = zoom.max(f32::EPSILON);
    let tolerance = POINT_SNAP_SCREEN_PX / zoom;
    let raw = [
        raw[0].clamp(0.0, DESIGN_SIZE[0] as f32),
        raw[1].clamp(0.0, DESIGN_SIZE[1] as f32),
    ];
    if is_endpoint {
        let mut best: Option<(f32, [f32; 2], String)> = None;
        for device in nodes.iter().filter(|candidate| {
            candidate.visible
                && candidate.id != node.id
                && matches!(candidate.widget, Widget2D::EquipmentSymbol { .. })
        }) {
            let Some(boundary) =
                nearest_point_on_rect_boundary(raw, device.rect, device.rotation_deg)
            else {
                continue;
            };
            let distance = (raw[0] - boundary[0]).hypot(raw[1] - boundary[1]);
            let inside = point_in_rotated_rect(raw, device.rect, device.rotation_deg);
            if (inside || distance <= tolerance)
                && best
                    .as_ref()
                    .is_none_or(|(current, _, _)| distance < *current)
            {
                best = Some((distance, boundary, device.id.clone()));
            }
        }
        if let Some((_, point, device_id)) = best {
            return PointSnap {
                point,
                x: None,
                y: None,
                device_id: Some(device_id),
                axis: PipeAxisSnap::default(),
            };
        }
    }

    let axis = if allow_axis_snap {
        pipe_axis_snap(node, index, raw, PIPE_AXIS_SNAP_MIN_SCREEN_PX / zoom)
    } else {
        PipeAxisSnap::default()
    };
    let mut point = axis.apply(raw);
    let x = if axis.vertical_from.is_some() {
        None
    } else {
        nearest_axis(raw[0], &targets.x, tolerance)
    };
    let y = if axis.horizontal_from.is_some() {
        None
    } else {
        nearest_axis(raw[1], &targets.y, tolerance)
    };
    if let Some(x) = x {
        point[0] = x;
    }
    if let Some(y) = y {
        point[1] = y;
    }
    PointSnap {
        point,
        x,
        y,
        device_id: None,
        axis,
    }
}

pub(super) fn normalized_pipe_node(mut node: UiNode) -> UiNode {
    let original = node.clone();
    let Widget2D::Pipe {
        points, thickness, ..
    } = &original.widget
    else {
        return node;
    };
    if points.is_empty() {
        return node;
    }
    let pad = (*thickness * 0.5).max(1.0);
    let min_x = points
        .iter()
        .map(|point| point[0])
        .fold(f32::INFINITY, f32::min);
    let max_x = points
        .iter()
        .map(|point| point[0])
        .fold(f32::NEG_INFINITY, f32::max);
    let min_y = points
        .iter()
        .map(|point| point[1])
        .fold(f32::INFINITY, f32::min);
    let max_y = points
        .iter()
        .map(|point| point[1])
        .fold(f32::NEG_INFINITY, f32::max);
    let offset = [node.rect.x + min_x - pad, node.rect.y + min_y - pad];
    let rect = Rect {
        x: offset[0],
        y: offset[1],
        width: (max_x - min_x + pad * 2.0).max(1.0),
        height: (max_y - min_y + pad * 2.0).max(1.0),
    };
    let points = points
        .iter()
        .map(|point| {
            let design = node_local_to_design(&original, *point);
            design_to_rect_local(rect, original.rotation_deg, design)
        })
        .collect();
    node.rect = rect;
    if let Widget2D::Pipe {
        points: current, ..
    } = &mut node.widget
    {
        *current = points;
    }
    node
}

pub(super) fn resize_corner_at(
    rect: Rect,
    rotation_deg: f32,
    point: [f32; 2],
    radius: f32,
) -> Option<ResizeCorner> {
    let corners = rotated_corners(rect, rotation_deg);
    let mut best: Option<(ResizeCorner, f32)> = None;
    for (corner, position) in [
        ResizeCorner::TopLeft,
        ResizeCorner::TopRight,
        ResizeCorner::BottomRight,
        ResizeCorner::BottomLeft,
    ]
    .into_iter()
    .zip(corners)
    {
        let dx = point[0] - position[0];
        let dy = point[1] - position[1];
        let distance = (dx * dx + dy * dy).sqrt();
        if distance <= radius && best.is_none_or(|(_, current)| distance < current) {
            best = Some((corner, distance));
        }
    }
    best.map(|(corner, _)| corner)
}

pub fn hit_test_2d_node(node: &UiNode, point: [f32; 2], zoom: f32) -> bool {
    if !canvas_pickable(node) {
        return false;
    }
    match &node.widget {
        Widget2D::Pipe {
            points, thickness, ..
        } => {
            let local = design_to_node_local(node, point);
            point_near_polyline(local, points, (thickness * 0.5).max(8.0 / zoom))
        }
        _ => point_in_rotated_rect(point, node.rect, node.rotation_deg),
    }
}

pub(super) fn hit_node(nodes: &[UiNode], point: [f32; 2], zoom: f32) -> Option<&UiNode> {
    let mut candidates: Vec<&UiNode> = nodes
        .iter()
        .filter(|node| node.visible && hit_test_2d_node(node, point, zoom))
        .collect();
    candidates.sort_by_key(|node| std::cmp::Reverse(node.z));
    candidates.into_iter().next()
}
