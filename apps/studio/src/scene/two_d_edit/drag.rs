use super::commit::{commit_node, commit_rect, commit_rects};
use super::geometry::{
    clamped_group_move, design_to_node_local, grouped_previews, marquee_rect, node_local_to_design,
    node_rects, nodes_intersecting_marquee, selected_unlocked_nodes, union_rect,
};
use super::pipe::{
    hit_node, normalized_pipe_node, pipe_handle_at, pipe_points, resize_corner_at, snap_pipe_point,
};
use super::preview::{apply_pipe_preview, apply_rect_preview};
use super::snap::drag_activation_reached;
use super::*;

pub(super) fn begin_left_press(
    nodes: &[UiNode],
    point: [f32; 2],
    run_mode: bool,
    additive: bool,
    marquee: bool,
    zoom: f32,
    edit_state: &mut TwoDEditState,
) {
    let selected = crate::bridge::selected_nodes();
    if !run_mode && marquee {
        if !additive {
            crate::bridge::select_node(None);
        }
        edit_state.drag = Some(DragState::Marquee {
            start: point,
            current: point,
            additive,
        });
        return;
    }
    if !run_mode
        && !additive
        && selected.len() == 1
        && let Some(selected_node) = nodes.iter().find(|node| node.id == selected[0])
        && !selected_node.locked
    {
        if matches!(selected_node.widget, Widget2D::Pipe { .. }) {
            if let Some(index) = pipe_handle_at(selected_node, point, PIPE_HANDLE_SCREEN_PX / zoom)
            {
                let targets = CenterSnapTargets::for_nodes(nodes, &selected);
                crate::scene::snap_feedback::prime();
                edit_state.drag = Some(DragState::PipePoint {
                    node_id: selected_node.id.clone(),
                    index,
                    start: point,
                    original: Box::new(selected_node.clone()),
                    preview: Box::new(selected_node.clone()),
                    activated: false,
                    snap: PointSnap {
                        point,
                        x: None,
                        y: None,
                        device_id: None,
                        axis: PipeAxisSnap::default(),
                    },
                    last_snap: PointSnapKey::default(),
                    last_feedback_s: f64::NEG_INFINITY,
                    targets,
                });
                return;
            }
        } else if let Some(corner) = resize_corner_at(
            selected_node.rect,
            selected_node.rotation_deg,
            point,
            12.0 / zoom,
        ) {
            edit_state.drag = Some(DragState::Resize {
                node_id: selected_node.id.clone(),
                corner,
                start: point,
                original: selected_node.rect,
                preview: selected_node.rect,
            });
            return;
        }
    }

    if let Some(node) = hit_node(nodes, point, zoom) {
        handle_node_press(nodes, node, point, run_mode, additive, edit_state);
        return;
    }

    if run_mode {
        crate::bridge::select_node(None);
        return;
    }
    edit_state.drag = Some(DragState::Pan {
        last_world: Vec2::new(point[0], point[1]),
        start_world: Vec2::new(point[0], point[1]),
        clear_on_click: !additive,
    });
}

pub(super) fn handle_node_press(
    nodes: &[UiNode],
    node: &UiNode,
    point: [f32; 2],
    run_mode: bool,
    additive: bool,
    edit_state: &mut TwoDEditState,
) {
    if run_mode {
        crate::bridge::select_node(Some(node.id.clone()));
        if let Widget2D::Button { action, .. } = &node.widget
            && let Err(error) = crate::bridge::invoke_button_action(action)
        {
            crate::bridge::set_notice(crate::bridge::NoticeLevel::Error, error.to_string());
        }
        return;
    }
    if additive {
        crate::bridge::toggle_node_selection(&node.id);
        return;
    }

    if !crate::bridge::is_node_selected(&node.id) {
        crate::bridge::select_node(Some(node.id.clone()));
    }
    let active_selection = crate::bridge::selected_nodes();
    let moving = selected_unlocked_nodes(nodes, &active_selection);
    if moving.is_empty() && !active_selection.is_empty() {
        crate::bridge::set_notice(
            crate::bridge::NoticeLevel::Warning,
            "所选节点均已锁定，无法移动",
        );
    }
    if let Some(bounds_original) = union_rect(moving.iter().map(|node| &node.rect)) {
        let originals = node_rects(&moving);
        let targets = CenterSnapTargets::for_nodes(nodes, &active_selection);
        crate::scene::snap_feedback::prime();
        edit_state.drag = Some(DragState::Move {
            start: point,
            originals,
            bounds_original,
            bounds_preview: bounds_original,
            activated: false,
            snap: CenterSnap {
                rect: bounds_original,
                x: None,
                y: None,
            },
            last_snap: (None, None),
            last_feedback_s: f64::NEG_INFINITY,
            targets,
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_active_drag(
    nodes: &[UiNode],
    edit_state: &mut TwoDEditState,
    root_query: &mut TwoDRootQuery<'_, '_>,
    point: [f32; 2],
    now: f64,
    zoom: f32,
    axis_lock: bool,
    visual_index: &TwoDVisualIndex,
    child_transforms: &mut TwoDChildTransformQuery<'_, '_>,
) -> bool {
    match edit_state.drag.as_mut() {
        Some(DragState::Move {
            start,
            originals,
            bounds_original,
            bounds_preview,
            activated,
            snap,
            last_snap,
            last_feedback_s,
            targets,
        }) => update_move_drag(
            originals,
            *bounds_original,
            bounds_preview,
            activated,
            snap,
            last_snap,
            last_feedback_s,
            targets,
            [point[0] - start[0], point[1] - start[1]],
            now,
            zoom,
            root_query,
        ),
        Some(DragState::Resize {
            start,
            original,
            corner,
            preview,
            ..
        }) => {
            *preview = resize_rect(
                *original,
                *corner,
                [point[0] - start[0], point[1] - start[1]],
                8.0,
            );
            true
        }
        Some(DragState::PipePoint {
            index,
            start,
            original,
            preview,
            activated,
            snap,
            last_snap,
            last_feedback_s,
            targets,
            ..
        }) => {
            let mut delta = [point[0] - start[0], point[1] - start[1]];
            if !*activated {
                if !drag_activation_reached(delta, zoom) {
                    return false;
                }
                *activated = true;
            }
            if axis_lock {
                if delta[0].abs() >= delta[1].abs() {
                    delta[1] = 0.0;
                } else {
                    delta[0] = 0.0;
                }
            }
            let original_points = pipe_points(original).unwrap_or_default();
            let Some(original_point) = original_points.get(*index).copied() else {
                return true;
            };
            let handle = node_local_to_design(original, original_point);
            let raw = [handle[0] + delta[0], handle[1] + delta[1]];
            let is_endpoint = *index == 0 || *index + 1 == original_points.len();
            *snap = snap_pipe_point(
                original,
                *index,
                raw,
                is_endpoint,
                nodes,
                targets,
                zoom,
                !axis_lock,
            );
            if let Widget2D::Pipe { points, .. } = &mut preview.widget
                && let Some(target) = points.get_mut(*index)
            {
                *target = design_to_node_local(original, snap.point);
            }
            let key = snap.key();
            if key != *last_snap
                && key.engaged()
                && now - *last_feedback_s >= SNAP_FEEDBACK_COOLDOWN_SECS
            {
                crate::scene::snap_feedback::trigger();
                *last_feedback_s = now;
            }
            *last_snap = key;
            apply_pipe_preview(root_query, child_transforms, visual_index, preview);
            true
        }
        Some(DragState::Marquee { current, .. }) => {
            *current = point;
            true
        }
        _ => true,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_move_drag(
    originals: &[(String, Rect)],
    bounds_original: Rect,
    bounds_preview: &mut Rect,
    activated: &mut bool,
    snap: &mut CenterSnap,
    last_snap: &mut (Option<f32>, Option<f32>),
    last_feedback_s: &mut f64,
    targets: &CenterSnapTargets,
    delta: [f32; 2],
    now: f64,
    zoom: f32,
    root_query: &mut TwoDRootQuery<'_, '_>,
) -> bool {
    if !*activated {
        if !drag_activation_reached(delta, zoom) {
            return false;
        }
        *activated = true;
    }
    let raw = clamped_group_move(bounds_original, delta);
    *snap = targets.snap(raw, zoom);
    *bounds_preview = snap.rect;
    let engaged = snap.x.is_some_and(|target| last_snap.0 != Some(target))
        || snap.y.is_some_and(|target| last_snap.1 != Some(target));
    if engaged && now - *last_feedback_s >= SNAP_FEEDBACK_COOLDOWN_SECS {
        crate::scene::snap_feedback::trigger();
        *last_feedback_s = now;
    }
    *last_snap = (snap.x, snap.y);
    for (node_id, rect) in grouped_previews(originals, bounds_original, *bounds_preview) {
        apply_rect_preview(root_query, &node_id, rect);
    }
    true
}

pub(super) fn finish_left_release(
    cached: &CachedProject,
    nodes: &[UiNode],
    edit_state: &mut TwoDEditState,
) {
    let drag = edit_state.drag.take();
    match drag {
        Some(DragState::Move {
            originals,
            bounds_preview,
            bounds_original,
            ..
        }) if bounds_preview != bounds_original => {
            commit_rects(
                cached,
                &grouped_previews(&originals, bounds_original, bounds_preview),
            );
        }
        Some(DragState::Resize {
            node_id,
            preview,
            original,
            ..
        }) if preview != original => {
            commit_rect(cached, &node_id, preview);
        }
        Some(DragState::PipePoint {
            node_id: _,
            original,
            preview,
            ..
        }) if preview.widget != original.widget => {
            commit_node(cached, normalized_pipe_node(*preview));
        }
        Some(drag @ DragState::GamepadMove { .. }) => {
            edit_state.drag = Some(drag);
        }
        Some(DragState::Marquee {
            start,
            current,
            additive,
        }) if start != current => {
            finish_marquee_selection(nodes, start, current, additive);
        }
        _ => {}
    }
}

pub(super) fn finish_marquee_selection(
    nodes: &[UiNode],
    start: [f32; 2],
    current: [f32; 2],
    additive: bool,
) {
    let marquee = marquee_rect(start, current);
    let hits = nodes_intersecting_marquee(nodes, marquee);
    let ids = if additive {
        let mut ids = crate::bridge::selected_nodes();
        for id in hits {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    } else {
        hits
    };
    crate::bridge::set_selected_nodes(ids);
}
