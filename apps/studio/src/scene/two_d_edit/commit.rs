use super::*;

pub(super) fn commit_rect(cached: &CachedProject, node_id: &str, rect: Rect) {
    commit_rects(cached, &[(node_id.to_string(), rect)]);
}

pub(super) fn commit_node(cached: &CachedProject, node: UiNode) {
    let Some(screen_id) = cached.screen_id.clone() else {
        return;
    };
    let Some(project) = cached.project.as_ref() else {
        return;
    };
    let Some(Screen::TwoD { nodes, .. }) = project.screen(&screen_id) else {
        return;
    };
    let Some(current) = nodes.iter().find(|current| current.id == node.id) else {
        return;
    };
    if *current == node {
        return;
    }
    if let Err(error) = crate::bridge::execute(EditorCommand::Update2dNode { screen_id, node }) {
        crate::bridge::set_notice(crate::bridge::NoticeLevel::Error, error.to_string());
    }
}

pub(super) fn commit_rects(cached: &CachedProject, rects: &[(String, Rect)]) {
    let Some(screen_id) = cached.screen_id.as_ref() else {
        return;
    };
    commit_rects_for_screen(cached, screen_id, rects);
}

pub(super) fn commit_rects_for_screen(
    cached: &CachedProject,
    screen_id: &str,
    rects: &[(String, Rect)],
) {
    let Some(project) = cached.project.as_ref() else {
        return;
    };
    let Some(Screen::TwoD { nodes, .. }) = project.screen(screen_id) else {
        return;
    };
    let commands = rects
        .iter()
        .filter_map(|(node_id, rect)| {
            let node = nodes.iter().find(|node| &node.id == node_id)?;
            if node.rect == *rect {
                return None;
            }
            let mut updated = node.clone();
            updated.rect = *rect;
            Some(EditorCommand::Update2dNode {
                screen_id: screen_id.to_string(),
                node: updated,
            })
        })
        .collect::<Vec<_>>();
    if let Err(error) = crate::bridge::execute_batch(commands) {
        crate::bridge::set_notice(crate::bridge::NoticeLevel::Error, error.to_string());
    }
}
