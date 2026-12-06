use super::*;

#[derive(Debug, Clone)]
pub(super) enum CanvasClipboard {
    TwoD(Vec<UiNode>),
    ThreeD(Vec<DeviceNode>),
}

pub(super) fn prune_selection() {
    let current = project();
    let active = active_screen().unwrap_or_else(|| current.startup_screen.clone());
    let Some(screen) = current.screen(&active) else {
        set_selection_signals(Vec::new());
        return;
    };
    let mut valid = HashSet::new();
    match screen {
        Screen::TwoD { nodes, .. } => valid.extend(nodes.iter().map(|node| node.id.as_str())),
        Screen::ThreeD { nodes, .. } => valid.extend(nodes.iter().map(|node| node.id.as_str())),
    }
    let existing = SELECTED_NODES();
    let mut seen = HashSet::new();
    let filtered: Vec<String> = existing
        .into_iter()
        .filter(|id| valid.contains(id.as_str()) && seen.insert(id.clone()))
        .collect();
    set_selection_signals(filtered);
}

pub(super) fn set_selection_signals(ids: Vec<String>) {
    let primary = ids.last().cloned();
    *SELECTION_REVISION.write() += 1;
    if *SELECTED_NODES.read() != ids {
        *SELECTED_NODES.write() = ids;
    }
    if *SELECTED_NODE.read() != primary {
        *SELECTED_NODE.write() = primary;
    }
}

pub fn select_node(node_id: Option<String>) {
    if let Some(node_id) = node_id.as_deref()
        && let Some(screen_id) = project()
            .screens
            .iter()
            .find(|screen| match screen {
                Screen::TwoD { nodes, .. } => nodes.iter().any(|node| node.id == node_id),
                Screen::ThreeD { nodes, .. } => nodes.iter().any(|node| node.id == node_id),
            })
            .map(|screen| screen.id().to_string())
        && active_screen().as_deref() != Some(screen_id.as_str())
    {
        *ACTIVE_SCREEN.write() = Some(screen_id);
        *CANVAS_TOOL.write() = CanvasTool::Select;
        clear_scene_labels_3d();
    }
    set_selection_signals(node_id.into_iter().collect());
}

pub fn selected_node() -> Option<String> {
    SELECTED_NODE()
}

pub fn selected_nodes() -> Vec<String> {
    SELECTED_NODES()
}

pub fn is_node_selected(node_id: &str) -> bool {
    SELECTED_NODES().iter().any(|id| id == node_id)
}

pub fn set_selected_nodes(ids: Vec<String>) {
    let mut seen = HashSet::new();
    let normalized = ids
        .into_iter()
        .filter(|id| seen.insert(id.clone()))
        .collect();
    set_selection_signals(normalized);
}

pub fn toggle_node_selection(node_id: &str) {
    let mut ids = SELECTED_NODES();
    if let Some(index) = ids.iter().position(|id| id == node_id) {
        ids.remove(index);
    } else {
        ids.push(node_id.to_string());
    }
    set_selection_signals(ids);
}

pub fn add_nodes_to_selection(node_ids: &[String]) {
    let mut ids = SELECTED_NODES();
    for node_id in node_ids {
        if !ids.iter().any(|id| id == node_id) {
            ids.push(node_id.clone());
        }
    }
    set_selection_signals(ids);
}

pub fn select_all_nodes() {
    let Some(screen) = active_screen_snapshot() else {
        set_selection_signals(Vec::new());
        return;
    };
    let ids = match screen {
        Screen::TwoD { nodes, .. } => nodes
            .into_iter()
            .filter(|node| node.visible && node.id != "node.bg")
            .map(|node| node.id)
            .collect(),
        Screen::ThreeD { nodes, .. } => nodes
            .into_iter()
            .filter(|node| node.visible)
            .map(|node| node.id)
            .collect(),
    };
    set_selection_signals(ids);
}

pub fn copy_selection() -> bool {
    let Some(screen) = active_screen_snapshot() else {
        return false;
    };
    let selected = SELECTED_NODES();
    let count = match screen {
        Screen::TwoD { nodes, .. } => {
            let copies = selected
                .iter()
                .filter_map(|id| nodes.iter().find(|node| &node.id == id).cloned())
                .collect::<Vec<_>>();
            let count = copies.len();
            if !copies.is_empty() {
                CLIPBOARD.with(|slot| {
                    *slot.borrow_mut() = Some(CanvasClipboard::TwoD(copies));
                });
            }
            count
        }
        Screen::ThreeD { nodes, .. } => {
            let copies = selected
                .iter()
                .filter_map(|id| nodes.iter().find(|node| &node.id == id).cloned())
                .collect::<Vec<_>>();
            let count = copies.len();
            if !copies.is_empty() {
                CLIPBOARD.with(|slot| {
                    *slot.borrow_mut() = Some(CanvasClipboard::ThreeD(copies));
                });
            }
            count
        }
    };
    if count > 0 {
        PASTE_SERIAL.with(|serial| serial.set(0));
        set_notice(NoticeLevel::Info, format!("已复制 {count} 个节点"));
        true
    } else {
        set_notice(NoticeLevel::Warning, "没有可复制的节点");
        false
    }
}

pub fn cut_selection() -> Result<usize, String> {
    let Some(screen) = active_screen_snapshot() else {
        return Ok(0);
    };
    let screen_id = screen.id().to_string();
    let selected = SELECTED_NODES();
    if selected.is_empty() {
        set_notice(NoticeLevel::Warning, "没有可剪切的节点");
        return Ok(0);
    }
    let (unlocked_ids, locked_count, clipboard) = match screen {
        Screen::TwoD { ref nodes, .. } => {
            let unlocked = nodes
                .iter()
                .filter(|node| selected.contains(&node.id) && !node.locked)
                .cloned()
                .collect::<Vec<_>>();
            let locked_count = nodes
                .iter()
                .filter(|node| selected.contains(&node.id) && node.locked)
                .count();
            let ids: Vec<String> = unlocked.iter().map(|node| node.id.clone()).collect();
            (ids, locked_count, CanvasClipboard::TwoD(unlocked))
        }
        Screen::ThreeD { ref nodes, .. } => {
            let unlocked = nodes
                .iter()
                .filter(|node| selected.contains(&node.id) && !node.locked)
                .cloned()
                .collect::<Vec<_>>();
            let locked_count = nodes
                .iter()
                .filter(|node| selected.contains(&node.id) && node.locked)
                .count();
            let ids: Vec<String> = unlocked.iter().map(|node| node.id.clone()).collect();
            (ids, locked_count, CanvasClipboard::ThreeD(unlocked))
        }
    };
    if unlocked_ids.is_empty() {
        set_notice(NoticeLevel::Warning, "所选节点均已锁定，无法剪切");
        return Ok(0);
    }
    CLIPBOARD.with(|slot| {
        *slot.borrow_mut() = Some(clipboard);
    });
    PASTE_SERIAL.with(|serial| serial.set(0));
    let commands = unlocked_ids
        .iter()
        .map(|node_id| EditorCommand::DeleteNode {
            screen_id: screen_id.clone(),
            node_id: node_id.clone(),
        })
        .collect();
    execute_batch(commands).map_err(|error| error.to_string())?;
    let cut_locked = locked_count > 0;
    set_selection_signals(Vec::new());
    let count = unlocked_ids.len();
    if cut_locked {
        set_notice(
            NoticeLevel::Warning,
            format!("已剪切 {count} 个节点，{locked_count} 个锁定节点未处理"),
        );
    } else {
        set_notice(NoticeLevel::Info, format!("已剪切 {count} 个节点"));
    }
    Ok(count)
}

pub fn paste_clipboard() -> Result<usize, String> {
    let Some(screen) = active_screen_snapshot() else {
        return Ok(0);
    };
    let Some(clipboard) = CLIPBOARD.with(|slot| slot.borrow().clone()) else {
        set_notice(NoticeLevel::Warning, "剪贴板为空");
        return Ok(0);
    };
    let serial = PASTE_SERIAL.with(|value| value.get()).saturating_add(1);
    let screen_id = screen.id().to_string();
    let (commands, selected_ids) = match (screen, clipboard) {
        (Screen::TwoD { nodes, .. }, CanvasClipboard::TwoD(items)) => {
            if items.is_empty() {
                return Ok(0);
            }
            let offset = 24.0 * serial as f32;
            let max_x = items
                .iter()
                .map(|node| node.rect.right())
                .fold(f32::NEG_INFINITY, f32::max);
            let max_y = items
                .iter()
                .map(|node| node.rect.bottom())
                .fold(f32::NEG_INFINITY, f32::max);
            let dx = offset.min((1600.0 - max_x).max(0.0));
            let dy = offset.min((900.0 - max_y).max(0.0));
            let mut ids = nodes.iter().map(|node| node.id.clone()).collect::<Vec<_>>();
            let mut commands = Vec::with_capacity(items.len());
            let mut selected_ids = Vec::with_capacity(items.len());
            for item in items {
                let id = unique_node_id(&item.id, ids.iter().map(String::as_str))
                    .map_err(|error| error.to_string())?;
                ids.push(id.clone());
                let mut node = item;
                node.id = id.clone();
                node.name = format!("{} 副本", node.name);
                node.rect = Rect {
                    x: node.rect.x + dx,
                    y: node.rect.y + dy,
                    ..node.rect
                };
                selected_ids.push(id);
                commands.push(EditorCommand::Add2dNode {
                    screen_id: screen_id.clone(),
                    node,
                });
            }
            (commands, selected_ids)
        }
        (Screen::ThreeD { nodes, .. }, CanvasClipboard::ThreeD(items)) => {
            if items.is_empty() {
                return Ok(0);
            }
            let offset = 0.5 * serial as f32;
            let mut ids = nodes.iter().map(|node| node.id.clone()).collect::<Vec<_>>();
            let mut commands = Vec::with_capacity(items.len());
            let mut selected_ids = Vec::with_capacity(items.len());
            for item in items {
                let id = unique_node_id(&item.id, ids.iter().map(String::as_str))
                    .map_err(|error| error.to_string())?;
                ids.push(id.clone());
                let mut node = item;
                node.id = id.clone();
                node.name = format!("{} 副本", node.name);
                node.position[0] += offset;
                node.position[2] += offset;
                selected_ids.push(id);
                commands.push(EditorCommand::Add3dNode {
                    screen_id: screen_id.clone(),
                    node,
                });
            }
            (commands, selected_ids)
        }
        (Screen::TwoD { .. }, CanvasClipboard::ThreeD(_)) => {
            set_notice(
                NoticeLevel::Warning,
                "剪贴板中是 3D 设备，不能粘贴到 2D 画面",
            );
            return Ok(0);
        }
        (Screen::ThreeD { .. }, CanvasClipboard::TwoD(_)) => {
            set_notice(
                NoticeLevel::Warning,
                "剪贴板中是 2D 节点，不能粘贴到 3D 画面",
            );
            return Ok(0);
        }
    };
    execute_batch(commands).map_err(|error| error.to_string())?;
    PASTE_SERIAL.with(|value| value.set(serial));
    let count = selected_ids.len();
    set_selected_nodes(selected_ids);
    set_notice(NoticeLevel::Info, format!("已粘贴 {count} 个节点"));
    Ok(count)
}

pub fn duplicate_selection() -> Result<usize, String> {
    let (Some(screen_id), selected) = (active_screen(), SELECTED_NODES()) else {
        set_notice(NoticeLevel::Warning, "没有可复制的节点");
        return Ok(0);
    };
    if selected.is_empty() {
        set_notice(NoticeLevel::Warning, "没有可复制的节点");
        return Ok(0);
    }
    let Some(screen) = active_screen_snapshot() else {
        return Ok(0);
    };
    let unlocked = match screen {
        Screen::TwoD { nodes, .. } => nodes
            .iter()
            .filter(|node| selected.contains(&node.id) && !node.locked)
            .map(|node| node.id.clone())
            .collect::<Vec<_>>(),
        Screen::ThreeD { nodes, .. } => nodes
            .iter()
            .filter(|node| selected.contains(&node.id) && !node.locked)
            .map(|node| node.id.clone())
            .collect::<Vec<_>>(),
    };
    if unlocked.is_empty() {
        set_notice(NoticeLevel::Warning, "所选节点均已锁定，无法复制");
        return Ok(0);
    }
    let commands = unlocked
        .iter()
        .map(|node_id| EditorCommand::DuplicateNode {
            screen_id: screen_id.clone(),
            node_id: node_id.clone(),
        })
        .collect();
    let result = execute_batch(commands).map_err(|error| error.to_string())?;
    let count = result.affected_ids.len();
    set_selected_nodes(result.affected_ids);
    set_notice(NoticeLevel::Info, format!("已复制 {count} 个节点"));
    Ok(count)
}

pub fn delete_selection() -> Result<usize, String> {
    let (Some(screen_id), selected) = (active_screen(), SELECTED_NODES()) else {
        return Ok(0);
    };
    if selected.is_empty() {
        set_notice(NoticeLevel::Warning, "没有可删除的节点");
        return Ok(0);
    }
    let Some(screen) = active_screen_snapshot() else {
        return Ok(0);
    };
    let (deletable, locked) = match screen {
        Screen::TwoD { nodes, .. } => nodes
            .iter()
            .filter(|node| selected.contains(&node.id))
            .fold(
                (Vec::new(), Vec::new()),
                |(mut deletable, mut locked), node| {
                    if node.locked {
                        locked.push(node.id.clone());
                    } else {
                        deletable.push(node.id.clone());
                    }
                    (deletable, locked)
                },
            ),
        Screen::ThreeD { nodes, .. } => nodes
            .iter()
            .filter(|node| selected.contains(&node.id))
            .fold(
                (Vec::new(), Vec::new()),
                |(mut deletable, mut locked), node| {
                    if node.locked {
                        locked.push(node.id.clone());
                    } else {
                        deletable.push(node.id.clone());
                    }
                    (deletable, locked)
                },
            ),
    };
    if deletable.is_empty() {
        set_notice(NoticeLevel::Warning, "所选节点均已锁定，无法删除");
        return Ok(0);
    }
    let locked_count = locked.len();
    let commands = deletable
        .iter()
        .map(|node_id| EditorCommand::DeleteNode {
            screen_id: screen_id.clone(),
            node_id: node_id.clone(),
        })
        .collect();
    execute_batch(commands).map_err(|error| error.to_string())?;
    set_selected_nodes(locked);
    let count = deletable.len();
    if locked_count > 0 {
        set_notice(
            NoticeLevel::Warning,
            format!("已删除 {count} 个节点，{locked_count} 个锁定节点未处理"),
        );
    } else {
        set_notice(NoticeLevel::Info, format!("已删除 {count} 个节点"));
    }
    Ok(count)
}
