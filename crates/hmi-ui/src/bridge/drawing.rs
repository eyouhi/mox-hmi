use super::*;

use super::palette::next_palette_node_id;

pub fn draw_freehand_stroke(points: Vec<[f32; 2]>) -> Result<String, String> {
    let mut points = points
        .into_iter()
        .filter(|point| point[0].is_finite() && point[1].is_finite())
        .map(clamp_design_point)
        .collect::<Vec<_>>();
    points.dedup_by(|left, right| {
        (left[0] - right[0]).abs() < 0.5 && (left[1] - right[1]).abs() < 0.5
    });
    if points.len() < 2 {
        return Err("至少需要两个落点才能形成笔画".into());
    }
    if points.len() > 256 {
        return Err("单笔最多 256 个点，请拆成多笔绘制".into());
    }
    let project = project();
    let Some(Screen::TwoD { id, nodes, .. }) = active_screen_snapshot() else {
        return Err("请先打开一个 2D 组态画面".into());
    };
    let max_x = points
        .iter()
        .map(|point| point[0])
        .fold(f32::NEG_INFINITY, f32::max);
    let min_x = points
        .iter()
        .map(|point| point[0])
        .fold(f32::INFINITY, f32::min);
    let max_y = points
        .iter()
        .map(|point| point[1])
        .fold(f32::NEG_INFINITY, f32::max);
    let min_y = points
        .iter()
        .map(|point| point[1])
        .fold(f32::INFINITY, f32::min);
    let pad = 6.0;
    let node_rect = Rect {
        x: min_x - pad,
        y: min_y - pad,
        width: (max_x - min_x + pad * 2.0).max(4.0),
        height: (max_y - min_y + pad * 2.0).max(4.0),
    };
    let local_points = points
        .iter()
        .map(|point| [point[0] - node_rect.x, point[1] - node_rect.y])
        .collect();
    let node_id = next_palette_node_id(&project, "station.stroke");
    let z = nodes.iter().map(|node| node.z).max().unwrap_or(0) + 1;
    let node = UiNode {
        id: node_id.clone(),
        name: format!("手绘线 {}", nodes.len() + 1),
        rect: node_rect,
        rotation_deg: 0.0,
        z,
        visible: true,
        locked: false,
        widget: Widget2D::Pipe {
            points: local_points,
            thickness: 3.0,
            color: HexColor("#46ddff".into()),
        },
        bindings: Vec::new(),
    };
    execute(EditorCommand::Add2dNode {
        screen_id: id,
        node,
    })
    .map_err(|error| error.to_string())?;
    select_node(Some(node_id.clone()));
    set_notice(NoticeLevel::Info, "笔画已写入 HMI 场景");
    Ok(node_id)
}

pub fn draw_panel_rect(start: [f32; 2], end: [f32; 2]) -> Result<String, String> {
    let start = clamp_design_point(start);
    let end = clamp_design_point(end);
    let node_rect = Rect {
        x: start[0].min(end[0]),
        y: start[1].min(end[1]),
        width: (start[0] - end[0]).abs().max(12.0),
        height: (start[1] - end[1]).abs().max(12.0),
    };
    let project = project();
    let Some(Screen::TwoD { id, nodes, .. }) = active_screen_snapshot() else {
        return Err("请先打开一个 2D 组态画面".into());
    };
    let node_id = next_palette_node_id(&project, "station.panel");
    let z = nodes.iter().map(|node| node.z).max().unwrap_or(0) + 1;
    let node = UiNode {
        id: node_id.clone(),
        name: format!("手绘区域 {}", nodes.len() + 1),
        rect: node_rect,
        rotation_deg: 0.0,
        z,
        visible: true,
        locked: false,
        widget: Widget2D::Panel {
            fill: HexColor("#0a2232".into()),
            stroke: HexColor("#46ddff".into()),
            stroke_width: 1.5,
        },
        bindings: Vec::new(),
    };
    execute(EditorCommand::Add2dNode {
        screen_id: id,
        node,
    })
    .map_err(|error| error.to_string())?;
    select_node(Some(node_id.clone()));
    Ok(node_id)
}

pub fn draw_text_at(point: [f32; 2]) -> Result<String, String> {
    let point = clamp_design_point(point);
    let project = project();
    let Some(Screen::TwoD { id, nodes, .. }) = active_screen_snapshot() else {
        return Err("请先打开一个 2D 组态画面".into());
    };
    let node_id = next_palette_node_id(&project, "station.text");
    let z = nodes.iter().map(|node| node.z).max().unwrap_or(0) + 1;
    let node = UiNode {
        id: node_id.clone(),
        name: "画布文本".into(),
        rect: Rect {
            x: (point[0] - 4.0).clamp(0.0, 1280.0),
            y: (point[1] - 18.0).clamp(0.0, 860.0),
            width: 320.0,
            height: 40.0,
        },
        rotation_deg: 0.0,
        z,
        visible: true,
        locked: false,
        widget: Widget2D::Label {
            text: "新文本".into(),
            font_size: 16.0,
            color: HexColor("#d9f6ff".into()),
            align: TextAlign::Left,
        },
        bindings: Vec::new(),
    };
    execute(EditorCommand::Add2dNode {
        screen_id: id,
        node,
    })
    .map_err(|error| error.to_string())?;
    select_node(Some(node_id.clone()));
    Ok(node_id)
}

pub fn apply_backdrop_style(style: BackdropStyle) -> Result<(), String> {
    let project = project();
    let Some(Screen::TwoD { id, nodes, .. }) = active_screen_snapshot() else {
        return Err("请先打开一个 2D 组态画面".into());
    };
    if let Some(existing) = nodes
        .iter()
        .find(|node| matches!(node.widget, Widget2D::Backdrop { .. }))
    {
        let mut node = existing.clone();
        node.widget = Widget2D::Backdrop { style };
        execute(EditorCommand::Update2dNode {
            screen_id: id,
            node,
        })
        .map_err(|error| error.to_string())?;
        set_notice(NoticeLevel::Info, "已切换 HMI 矢量背景层");
        return Ok(());
    }
    let node_id = next_palette_node_id(&project, "station.backdrop");
    let z = nodes.iter().map(|node| node.z).min().unwrap_or(0) - 1;
    let node = UiNode {
        id: node_id.clone(),
        name: "背景底图".into(),
        rect: Rect {
            x: 0.0,
            y: 0.0,
            width: 1600.0,
            height: 900.0,
        },
        rotation_deg: 0.0,
        z,
        visible: true,
        locked: false,
        widget: Widget2D::Backdrop { style },
        bindings: Vec::new(),
    };
    execute(EditorCommand::Add2dNode {
        screen_id: id,
        node,
    })
    .map_err(|error| error.to_string())?;
    select_node(Some(node_id));
    set_notice(NoticeLevel::Info, "已添加 HMI 矢量背景层");
    Ok(())
}

fn clamp_design_point(point: [f32; 2]) -> [f32; 2] {
    [point[0].clamp(0.0, 1600.0), point[1].clamp(0.0, 900.0)]
}
