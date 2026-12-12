use super::*;

use super::palette::next_palette_node_id;

pub fn create_screen(three_d: bool) -> Result<String, String> {
    let project = project();
    let screen_number = project
        .screens
        .iter()
        .filter(|screen| {
            if three_d {
                matches!(screen, Screen::ThreeD { .. })
            } else {
                matches!(screen, Screen::TwoD { .. })
            }
        })
        .count()
        + 1;
    let screen_id = next_screen_id(&project);
    let screen = if three_d {
        Screen::ThreeD {
            id: screen_id.clone(),
            name: format!("3D 机房 {screen_number}"),
            background: HexColor("#071217".to_string()),
            nodes: Vec::new(),
        }
    } else {
        Screen::TwoD {
            id: screen_id.clone(),
            name: format!("新画面 {screen_number}"),
            background: HexColor("#071217".to_string()),
            nodes: vec![UiNode {
                id: next_palette_node_id(&project, "screen.backdrop"),
                name: "画面背景".to_string(),
                rect: Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 1600.0,
                    height: 900.0,
                },
                rotation_deg: 0.0,
                z: 0,
                visible: true,
                locked: true,
                widget: Widget2D::Backdrop {
                    style: BackdropStyle::TechnicalGrid,
                },
                bindings: Vec::new(),
            }],
        }
    };
    execute(EditorCommand::AddScreen { screen }).map_err(|error| error.to_string())?;
    select_screen(&screen_id);
    Ok(screen_id)
}

pub fn ensure_station_pages() -> Result<String, String> {
    let mut project = project();
    let mut commands = Vec::new();
    let mut created = 0usize;
    // 页面模板按站点点位绑定，先补点位再生成画面，生成的画面才带上绑定。
    for tag in station_tags() {
        if project.tags.len() >= MAX_TAGS {
            break;
        }
        if project.tag(&tag.id).is_none() {
            commands.push(EditorCommand::AddTag { tag: tag.clone() });
            project.tags.push(tag);
        }
    }
    for screen in station_screen_pairs(&project) {
        if project.screen(screen.id()).is_none() {
            commands.push(EditorCommand::AddScreen { screen });
            created += 1;
        }
    }
    const LEGACY_OVERVIEW_ID: &str = "screen.station_overview";
    if project.screen(LEGACY_OVERVIEW_ID).is_some() {
        commands.push(EditorCommand::DeleteScreen {
            screen_id: LEGACY_OVERVIEW_ID.to_string(),
            new_startup: (project.startup_screen == LEGACY_OVERVIEW_ID)
                .then(|| FIRST_STATION_PAGE_ID.to_string()),
        });
    }
    if !commands.is_empty() {
        execute_batch(commands).map_err(|error| error.to_string())?;
    }
    select_screen(FIRST_STATION_PAGE_ID);
    if created > 0 {
        set_notice(
            NoticeLevel::Info,
            format!("已补齐 {created} 张画面：{STATION_PAGE_COUNT} 个专业，每页配套一张 3D 机房。"),
        );
    } else {
        set_notice(
            NoticeLevel::Info,
            format!("已打开专业画面集：{STATION_PAGE_COUNT} 个专业均含 2D 工艺页和配套 3D 机房。"),
        );
    }
    Ok(FIRST_STATION_PAGE_ID.to_string())
}

pub fn open_station_pages() -> Result<(), String> {
    ensure_station_pages()?;
    *CANVAS_TOOL.write() = CanvasTool::Select;
    Ok(())
}

fn next_screen_id(project: &ProjectDocument) -> String {
    for index in 1..=10_000 {
        let candidate = format!("screen.new.{index}");
        if project
            .screens
            .iter()
            .all(|screen| screen.id() != candidate)
        {
            return candidate;
        }
    }
    format!("screen.new.{}", now_ms() as u64)
}
