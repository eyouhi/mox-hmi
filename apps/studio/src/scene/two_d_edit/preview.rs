use super::camera::local_design_to_world;
use super::*;

pub(super) fn apply_rect_preview(
    root_query: &mut TwoDRootQuery<'_, '_>,
    node_id: &str,
    rect: Rect,
) {
    if let Some((_, _, mut node_transform)) = root_query
        .iter_mut()
        .find(|(_, root, _)| root.node_id == node_id)
    {
        let center = [rect.x + rect.width * 0.5, rect.y + rect.height * 0.5];
        let world = design_to_world(center, DESIGN_SIZE);
        node_transform.translation.x = world[0];
        node_transform.translation.y = world[1];
    }
}

pub(super) fn apply_pipe_preview(
    root_query: &mut TwoDRootQuery<'_, '_>,
    child_transforms: &mut TwoDChildTransformQuery<'_, '_>,
    visual_index: &TwoDVisualIndex,
    node: &UiNode,
) {
    let Widget2D::Pipe { points, .. } = &node.widget else {
        return;
    };
    if let Some((_, _, mut root_transform)) = root_query
        .iter_mut()
        .find(|(_, root, _)| root.node_id == node.id)
    {
        let center = [
            node.rect.x + node.rect.width * 0.5,
            node.rect.y + node.rect.height * 0.5,
        ];
        let world = design_to_world(center, DESIGN_SIZE);
        root_transform.translation.x = world[0];
        root_transform.translation.y = world[1];
        root_transform.rotation = Quat::from_rotation_z(-node.rotation_deg.to_radians());
    }
    let Some(pipe) = visual_index
        .nodes
        .get(&node.id)
        .and_then(|visual| visual.pipe.as_ref())
    else {
        return;
    };
    for (segment_visual, segment) in pipe.segments.iter().zip(points.windows(2)) {
        let Ok(mut transform) = child_transforms.get_mut(segment_visual.entity) else {
            continue;
        };
        let start = local_design_to_world(segment[0], node.rect.width, node.rect.height);
        let end = local_design_to_world(segment[1], node.rect.width, node.rect.height);
        let delta = end - start;
        let length = delta.length();
        transform.translation = Vec3::new((start.x + end.x) * 0.5, (start.y + end.y) * 0.5, 0.15);
        transform.rotation = Quat::from_rotation_z(delta.y.atan2(delta.x));
        let scale = (length / segment_visual.base_length).max(0.001);
        transform.scale = Vec3::new(scale, 1.0, 1.0);
    }
    for (entity, point) in pipe.joints.iter().zip(points) {
        let Ok(mut transform) = child_transforms.get_mut(*entity) else {
            continue;
        };
        let local = local_design_to_world(*point, node.rect.width, node.rect.height);
        transform.translation.x = local.x;
        transform.translation.y = local.y;
    }
}

pub(super) fn pipe_preview_node(edit_state: &TwoDEditState, node: &UiNode) -> Option<UiNode> {
    match &edit_state.drag {
        Some(DragState::PipePoint {
            node_id, preview, ..
        }) if node_id == &node.id => Some((**preview).clone()),
        _ => None,
    }
}
