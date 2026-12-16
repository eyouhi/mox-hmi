use super::assets::{HmiFont, color_material, hex_color, panel_border};
use bevy::prelude::*;
use bevy::sprite::Anchor;
use hmi_core::{
    BackdropStyle, BarDirection, EquipmentKind, HexColor, Screen, TextAlign, UiNode, Widget2D,
    design_to_world,
};
use std::collections::{HashMap, HashSet};

pub const DESIGN_SIZE: [u32; 2] = [1600, 900];

#[derive(Component)]
pub struct HmiScreenContent;

#[derive(Component, Debug, Clone)]
pub struct HmiNodeRoot {
    pub node_id: String,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotorAxis {
    #[allow(dead_code)]
    LocalX,
    LocalY,
    LocalZ,
}

impl RotorAxis {
    pub fn direction(self) -> Dir3 {
        match self {
            RotorAxis::LocalX => Dir3::X,
            RotorAxis::LocalY => Dir3::Y,
            RotorAxis::LocalZ => Dir3::Z,
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct HmiRotor {
    pub axis: RotorAxis,
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct HmiSpin {
    pub rad_per_sec: f32,
}

#[derive(Debug, Clone)]
pub struct GaugeVisual {
    pub entity: Entity,
    pub base_size: Vec2,
    pub direction: BarDirection,
}

#[derive(Debug, Clone)]
pub struct NodeVisual {
    pub root: Entity,
    pub materials: Vec<Handle<ColorMaterial>>,
    pub text: Option<Entity>,
    pub gauge: Option<GaugeVisual>,
    pub rotors: Vec<Entity>,
    pub pipe: Option<PipeVisual>,
}

#[derive(Debug, Clone)]
pub struct PipeVisual {
    pub segments: Vec<PipeSegmentVisual>,
    pub joints: Vec<Entity>,
}

#[derive(Debug, Clone, Copy)]
pub struct PipeSegmentVisual {
    pub entity: Entity,
    pub base_length: f32,
}

#[derive(Resource, Default)]
pub struct TwoDVisualIndex {
    pub nodes: HashMap<String, NodeVisual>,
}

pub fn spawn_two_d_screen(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    font: &HmiFont,
    screen: &Screen,
    index: &mut TwoDVisualIndex,
) {
    let Screen::TwoD { nodes, .. } = screen else {
        return;
    };
    for node in nodes {
        let visual = spawn_node(commands, meshes, materials, font, node);
        index.nodes.insert(node.id.clone(), visual);
    }
}

/// 增量同步 2D 画面：只重建新增或内容发生变化的节点，并清理已删除的节点。
///
/// 返回被重建或删除的节点数，`0` 表示画面内容没有变化。节点的层级由 `node.z`
/// 决定而不是生成顺序，因此局部重建不会改变遮挡关系。
pub fn patch_two_d_screen(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    font: &HmiFont,
    previous: &[UiNode],
    next: &[UiNode],
    index: &mut TwoDVisualIndex,
) -> usize {
    let previous_by_id: HashMap<&str, &UiNode> = previous
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let next_ids: HashSet<&str> = next.iter().map(|node| node.id.as_str()).collect();
    let mut changed = 0;

    for node in previous {
        if !next_ids.contains(node.id.as_str())
            && let Some(visual) = index.nodes.remove(&node.id)
        {
            commands.entity(visual.root).despawn();
            changed += 1;
        }
    }

    for node in next {
        let unchanged = previous_by_id
            .get(node.id.as_str())
            .is_some_and(|old| *old == node)
            && index.nodes.contains_key(&node.id);
        if unchanged {
            continue;
        }
        if let Some(visual) = index.nodes.remove(&node.id) {
            commands.entity(visual.root).despawn();
        }
        let visual = spawn_node(commands, meshes, materials, font, node);
        index.nodes.insert(node.id.clone(), visual);
        changed += 1;
    }
    changed
}

pub(crate) fn spawn_node(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    font: &HmiFont,
    node: &UiNode,
) -> NodeVisual {
    let center = [
        node.rect.x + node.rect.width * 0.5,
        node.rect.y + node.rect.height * 0.5,
    ];
    let translation = design_to_world(center, DESIGN_SIZE);
    let root = commands
        .spawn((
            HmiScreenContent,
            HmiNodeRoot {
                node_id: node.id.clone(),
            },
            Transform::from_xyz(translation[0], translation[1], f32::from(node.z as i16))
                .with_rotation(Quat::from_rotation_z(-node.rotation_deg.to_radians())),
            Visibility::Visible,
        ))
        .id();

    let mut visual = NodeVisual {
        root,
        materials: Vec::new(),
        text: None,
        gauge: None,
        rotors: Vec::new(),
        pipe: None,
    };

    let width = node.rect.width;
    let height = node.rect.height;
    commands
        .entity(root)
        .with_children(|parent| match &node.widget {
            Widget2D::Panel {
                fill,
                stroke,
                stroke_width,
            } => {
                spawn_rect(
                    parent,
                    meshes,
                    materials,
                    width,
                    height,
                    Vec2::ZERO,
                    hex_color(fill),
                    0.0,
                    &mut visual.materials,
                );
                if *stroke_width > 0.0 {
                    panel_border(
                        parent,
                        meshes,
                        materials,
                        width,
                        height,
                        *stroke_width,
                        hex_color(stroke),
                    );
                }
            }
            Widget2D::Label {
                text,
                font_size,
                color,
                align,
            } => {
                let (anchor, x) = match align {
                    TextAlign::Left => (Anchor::CENTER_LEFT, -width * 0.5 + 4.0),
                    TextAlign::Center => (Anchor::CENTER, 0.0),
                    TextAlign::Right => (Anchor::CENTER_RIGHT, width * 0.5 - 4.0),
                };
                visual.text = Some(spawn_text(
                    parent,
                    font,
                    text,
                    *font_size,
                    hex_color(color),
                    anchor,
                    Vec2::new(x, 0.0),
                    0.2,
                ));
            }
            Widget2D::ValueCard { label } => {
                spawn_card_surface(parent, meshes, materials, width, height);
                spawn_text(
                    parent,
                    font,
                    label,
                    14.0,
                    Color::srgb(0.53, 0.63, 0.67),
                    Anchor::TOP_LEFT,
                    Vec2::new(-width * 0.5 + 16.0, height * 0.5 - 14.0),
                    0.2,
                );
                visual.text = Some(spawn_text(
                    parent,
                    font,
                    "--",
                    30.0,
                    Color::srgb(0.91, 0.96, 0.96),
                    Anchor::CENTER_LEFT,
                    Vec2::new(-width * 0.5 + 16.0, -height * 0.5 + 30.0),
                    0.2,
                ));
            }
            Widget2D::StatusLamp { label } => {
                spawn_card_surface(parent, meshes, materials, width, height);
                let radius = (height * 0.22).clamp(8.0, 16.0);
                let lamp_handle = color_material(materials, Color::srgb(0.19, 0.26, 0.29));
                visual.materials.push(lamp_handle.clone());
                parent.spawn((
                    Mesh2d(meshes.add(Circle::new(radius))),
                    MeshMaterial2d(lamp_handle),
                    Transform::from_xyz(-width * 0.5 + 24.0, 0.0, 0.2),
                ));
                spawn_text(
                    parent,
                    font,
                    label,
                    17.0,
                    Color::srgb(0.86, 0.92, 0.92),
                    Anchor::CENTER_LEFT,
                    Vec2::new(-width * 0.5 + 46.0, 0.0),
                    0.2,
                );
            }
            Widget2D::BarGauge {
                min,
                max,
                direction,
            } => {
                spawn_card_surface(parent, meshes, materials, width, height);
                spawn_text(
                    parent,
                    font,
                    &node.name,
                    14.0,
                    Color::srgb(0.53, 0.63, 0.67),
                    Anchor::TOP_LEFT,
                    Vec2::new(-width * 0.5 + 14.0, height * 0.5 - 12.0),
                    0.2,
                );
                let track_color = color_material(materials, Color::srgb(0.07, 0.13, 0.16));
                let fill_color = color_material(materials, Color::srgb(0.22, 0.9, 0.83));
                let track_size = Vec2::new(width - 28.0, 16.0);
                let track_pos = Vec2::new(0.0, -height * 0.5 + 22.0);
                parent.spawn((
                    Mesh2d(meshes.add(Rectangle::new(track_size.x, track_size.y))),
                    MeshMaterial2d(track_color),
                    Transform::from_xyz(track_pos.x, track_pos.y, 0.2),
                ));
                // 初始按 0 进度摆放，与 apply_gauge_progress(0.0) 一致：
                // 未绑定点位的仪表条只显示空槽，不会有一半填充悬在卡片外。
                let fill_size = Vec2::new(track_size.x, track_size.y - 4.0);
                let fill_transform = match direction {
                    BarDirection::Horizontal => Transform::from_xyz(
                        track_pos.x - fill_size.x * 0.5 + fill_size.x * 0.0005,
                        track_pos.y,
                        0.3,
                    )
                    .with_scale(Vec3::new(0.001, 1.0, 1.0)),
                    BarDirection::Vertical => Transform::from_xyz(
                        track_pos.x - track_size.x * 0.5,
                        -fill_size.y * 0.5 + fill_size.y * 0.0005,
                        0.3,
                    )
                    .with_scale(Vec3::new(1.0, 0.001, 1.0)),
                };
                let fill = parent
                    .spawn((
                        Mesh2d(meshes.add(Rectangle::new(fill_size.x, fill_size.y))),
                        MeshMaterial2d(fill_color.clone()),
                        fill_transform,
                    ))
                    .id();
                visual.materials.push(fill_color);
                visual.gauge = Some(GaugeVisual {
                    entity: fill,
                    base_size: Vec2::new(track_size.x, track_size.y - 4.0),
                    direction: *direction,
                });
                let value_text = spawn_text(
                    parent,
                    font,
                    "--",
                    13.0,
                    Color::srgb(0.78, 0.9, 0.9),
                    Anchor::CENTER_RIGHT,
                    Vec2::new(width * 0.5 - 14.0, height * 0.5 - 12.0),
                    0.2,
                );
                visual.text = Some(value_text);
                let range = spawn_text(
                    parent,
                    font,
                    &format!("{min:.0} – {max:.0}"),
                    11.0,
                    Color::srgb(0.42, 0.53, 0.57),
                    Anchor::CENTER_LEFT,
                    Vec2::new(-width * 0.5 + 14.0, -height * 0.5 + 7.0),
                    0.2,
                );
                let _ = range;
            }
            Widget2D::Button { label, .. } => {
                let button_material = color_material(materials, Color::srgb(0.055, 0.25, 0.27));
                visual.materials.push(button_material.clone());
                parent.spawn((
                    Mesh2d(meshes.add(Rectangle::new(width, height))),
                    MeshMaterial2d(button_material),
                    Transform::from_xyz(0.0, 0.0, 0.05),
                ));
                panel_border(
                    parent,
                    meshes,
                    materials,
                    width,
                    height,
                    1.5,
                    Color::srgb(0.22, 0.9, 0.83),
                );
                spawn_text(
                    parent,
                    font,
                    label,
                    18.0,
                    Color::srgb(0.8, 0.98, 0.95),
                    Anchor::CENTER,
                    Vec2::ZERO,
                    0.2,
                );
            }
            Widget2D::Pipe {
                points,
                thickness,
                color,
            } => {
                visual.pipe = Some(spawn_pipe(
                    parent,
                    meshes,
                    materials,
                    width,
                    height,
                    points,
                    *thickness,
                    hex_color(color),
                    &mut visual.materials,
                ));
            }
            Widget2D::EquipmentSymbol { equipment, label } => {
                spawn_equipment(
                    parent,
                    meshes,
                    materials,
                    font,
                    width,
                    height,
                    *equipment,
                    label,
                    &mut visual.materials,
                    &mut visual.rotors,
                );
            }
            Widget2D::Backdrop { style } => {
                spawn_backdrop(parent, meshes, materials, font, width, height, *style);
            }
        });

    visual
}

fn spawn_card_surface(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    width: f32,
    height: f32,
) {
    let surface = color_material(materials, Color::srgb(0.045, 0.086, 0.122));
    parent.spawn((
        Mesh2d(meshes.add(Rectangle::new(width, height))),
        MeshMaterial2d(surface),
        Transform::from_xyz(0.0, 0.0, 0.05),
    ));
    let highlight = color_material(materials, Color::srgba(0.66, 0.88, 0.96, 0.08));
    parent.spawn((
        Mesh2d(meshes.add(Rectangle::new((width - 4.0).max(1.0), 1.0))),
        MeshMaterial2d(highlight),
        Transform::from_xyz(0.0, height * 0.5 - 2.0, 0.07),
    ));
    panel_border(
        parent,
        meshes,
        materials,
        width,
        height,
        1.0,
        Color::srgb(0.16, 0.3, 0.4),
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_backdrop(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    font: &HmiFont,
    width: f32,
    height: f32,
    style: BackdropStyle,
) {
    let (fill, minor, major, accent) = match style {
        BackdropStyle::TechnicalGrid => (
            Color::srgb(0.018, 0.043, 0.064),
            Color::srgba(0.08, 0.29, 0.38, 0.22),
            Color::srgba(0.1, 0.38, 0.48, 0.36),
            Color::srgb(0.18, 0.65, 0.78),
        ),
        BackdropStyle::StationSection => (
            Color::srgb(0.014, 0.04, 0.07),
            Color::srgba(0.07, 0.27, 0.44, 0.2),
            Color::srgba(0.1, 0.39, 0.58, 0.34),
            Color::srgb(0.15, 0.58, 0.84),
        ),
        BackdropStyle::HvacSchematic => (
            Color::srgb(0.016, 0.042, 0.055),
            Color::srgba(0.08, 0.31, 0.32, 0.2),
            Color::srgba(0.1, 0.42, 0.4, 0.32),
            Color::srgb(0.18, 0.72, 0.64),
        ),
        BackdropStyle::EquipmentPlan => (
            Color::srgb(0.022, 0.036, 0.055),
            Color::srgba(0.1, 0.24, 0.37, 0.2),
            Color::srgba(0.14, 0.34, 0.52, 0.34),
            Color::srgb(0.25, 0.54, 0.82),
        ),
    };

    let base = color_material(materials, fill);
    parent.spawn((
        Mesh2d(meshes.add(Rectangle::new(width, height))),
        MeshMaterial2d(base),
        Transform::from_xyz(0.0, 0.0, -2.0),
    ));

    let left = -width * 0.5;
    let right = width * 0.5;
    let top = height * 0.5;
    let bottom = -height * 0.5;
    let minor_material = color_material(materials, minor);
    let major_material = color_material(materials, major);
    let accent_material = color_material(materials, accent);

    for index in 0..=40 {
        let x = left + width * index as f32 / 40.0;
        let material = if index % 5 == 0 {
            major_material.clone()
        } else {
            minor_material.clone()
        };
        spawn_flat_line(
            parent,
            meshes,
            material,
            Vec2::new(x, bottom),
            Vec2::new(x, top),
            if index % 5 == 0 { 1.0 } else { 0.55 },
            -1.9,
        );
    }
    for index in 0..=24 {
        let y = bottom + height * index as f32 / 24.0;
        let material = if index % 4 == 0 {
            major_material.clone()
        } else {
            minor_material.clone()
        };
        spawn_flat_line(
            parent,
            meshes,
            material,
            Vec2::new(left, y),
            Vec2::new(right, y),
            if index % 4 == 0 { 1.0 } else { 0.55 },
            -1.9,
        );
    }

    let inset = 18.0;
    for (from, to) in [
        (
            Vec2::new(left + inset, top - inset),
            Vec2::new(right - inset, top - inset),
        ),
        (
            Vec2::new(left + inset, bottom + inset),
            Vec2::new(right - inset, bottom + inset),
        ),
        (
            Vec2::new(left + inset, bottom + inset),
            Vec2::new(left + inset, top - inset),
        ),
        (
            Vec2::new(right - inset, bottom + inset),
            Vec2::new(right - inset, top - inset),
        ),
    ] {
        spawn_flat_line(parent, meshes, accent_material.clone(), from, to, 0.7, -1.8);
    }

    let mut corner = |x: f32, y: f32, dx: f32, dy: f32| {
        spawn_flat_line(
            parent,
            meshes,
            accent_material.clone(),
            Vec2::new(x, y),
            Vec2::new(x + dx, y),
            2.0,
            -1.7,
        );
        spawn_flat_line(
            parent,
            meshes,
            accent_material.clone(),
            Vec2::new(x, y),
            Vec2::new(x, y + dy),
            2.0,
            -1.7,
        );
    };
    corner(left + inset, top - inset, 42.0, -42.0);
    corner(right - inset, top - inset, -42.0, -42.0);
    corner(left + inset, bottom + inset, 42.0, 42.0);
    corner(right - inset, bottom + inset, -42.0, 42.0);

    match style {
        BackdropStyle::TechnicalGrid => {
            spawn_flat_line(
                parent,
                meshes,
                accent_material.clone(),
                Vec2::new(0.0, bottom + inset),
                Vec2::new(0.0, top - inset),
                0.8,
                -1.75,
            );
            spawn_flat_line(
                parent,
                meshes,
                accent_material.clone(),
                Vec2::new(left + inset, 0.0),
                Vec2::new(right - inset, 0.0),
                0.8,
                -1.75,
            );
        }
        BackdropStyle::StationSection => {
            for design_y in [176.0, 420.0, 530.0, 720.0] {
                let y = height * 0.5 - design_y;
                spawn_flat_line(
                    parent,
                    meshes,
                    accent_material.clone(),
                    Vec2::new(left + 84.0, y),
                    Vec2::new(right - 84.0, y),
                    1.2,
                    -1.7,
                );
            }
            for index in 0..=12 {
                let x = left + 96.0 + (width - 192.0) * index as f32 / 12.0;
                spawn_flat_line(
                    parent,
                    meshes,
                    major_material.clone(),
                    Vec2::new(x, height * 0.5 - 176.0),
                    Vec2::new(x, height * 0.5 - 420.0),
                    0.65,
                    -1.72,
                );
            }
        }
        BackdropStyle::HvacSchematic => {
            for design_y in [188.0, 390.0, 560.0, 760.0] {
                let y = height * 0.5 - design_y;
                spawn_flat_line(
                    parent,
                    meshes,
                    major_material.clone(),
                    Vec2::new(left + 80.0, y),
                    Vec2::new(right - 80.0, y),
                    0.9,
                    -1.72,
                );
            }
            for (from, to) in [
                ([-760.0, 180.0], [-120.0, -110.0]),
                ([120.0, 180.0], [760.0, -110.0]),
                ([-480.0, -270.0], [480.0, 140.0]),
            ] {
                spawn_flat_line(
                    parent,
                    meshes,
                    accent_material.clone(),
                    Vec2::new(from[0], from[1]),
                    Vec2::new(to[0], to[1]),
                    0.8,
                    -1.72,
                );
            }
        }
        BackdropStyle::EquipmentPlan => {
            for design_y in [210.0, 430.0, 650.0] {
                let y = height * 0.5 - design_y;
                spawn_flat_line(
                    parent,
                    meshes,
                    accent_material.clone(),
                    Vec2::new(left + 70.0, y),
                    Vec2::new(right - 70.0, y),
                    1.0,
                    -1.7,
                );
            }
            for design_x in [230.0, 560.0, 980.0, 1320.0] {
                let x = design_x - width * 0.5;
                spawn_flat_line(
                    parent,
                    meshes,
                    major_material.clone(),
                    Vec2::new(x, bottom + 64.0),
                    Vec2::new(x, top - 64.0),
                    0.75,
                    -1.72,
                );
            }
        }
    }

    let label = match style {
        BackdropStyle::TechnicalGrid => "TECHNICAL GRID / LIVE TOPOLOGY",
        BackdropStyle::StationSection => "STATION SECTION / LINE 22 / YU'AN",
        BackdropStyle::HvacSchematic => "HVAC SCHEMATIC / AIR & WATER NETWORK",
        BackdropStyle::EquipmentPlan => "EQUIPMENT PLAN / ROOM & SHAFT MATRIX",
    };
    spawn_text(
        parent,
        font,
        label,
        10.0,
        Color::srgba(0.32, 0.7, 0.8, 0.55),
        Anchor::TOP_RIGHT,
        Vec2::new(right - 28.0, top - 22.0),
        -1.6,
    );
}

fn spawn_flat_line(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    material: Handle<ColorMaterial>,
    from: Vec2,
    to: Vec2,
    thickness: f32,
    z: f32,
) {
    let delta = to - from;
    let length = delta.length();
    if length <= 0.001 {
        return;
    }
    parent.spawn((
        Mesh2d(meshes.add(Rectangle::new(length, thickness.max(0.4)))),
        MeshMaterial2d(material),
        Transform::from_xyz((from.x + to.x) * 0.5, (from.y + to.y) * 0.5, z)
            .with_rotation(Quat::from_rotation_z(delta.y.atan2(delta.x))),
    ));
}

#[allow(clippy::too_many_arguments)]
fn spawn_rect(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    width: f32,
    height: f32,
    position: Vec2,
    color: Color,
    z: f32,
    material_list: &mut Vec<Handle<ColorMaterial>>,
) -> Entity {
    let material = color_material(materials, color);
    material_list.push(material.clone());
    parent
        .spawn((
            Mesh2d(meshes.add(Rectangle::new(width, height))),
            MeshMaterial2d(material),
            Transform::from_xyz(position.x, position.y, z),
        ))
        .id()
}

#[allow(clippy::too_many_arguments)]
fn spawn_text(
    parent: &mut ChildSpawnerCommands,
    font: &HmiFont,
    text: &str,
    size: f32,
    color: Color,
    anchor: Anchor,
    position: Vec2,
    z: f32,
) -> Entity {
    parent
        .spawn((
            Text2d::new(text.to_string()),
            font.text_font(size),
            TextColor(color),
            anchor,
            Transform::from_xyz(position.x, position.y, z),
        ))
        .id()
}

#[allow(clippy::too_many_arguments)]
fn spawn_pipe(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    width: f32,
    height: f32,
    points: &[[f32; 2]],
    thickness: f32,
    color: Color,
    material_list: &mut Vec<Handle<ColorMaterial>>,
) -> PipeVisual {
    let material = color_material(materials, color);
    material_list.push(material.clone());
    let casing = color_material(materials, Color::srgb(0.025, 0.06, 0.09));
    let highlight = color_material(materials, Color::srgb(0.48, 0.78, 0.88));
    let mut segments = Vec::with_capacity(points.len().saturating_sub(1));
    for segment in points.windows(2) {
        let start = local_design_to_world(segment[0], width, height);
        let end = local_design_to_world(segment[1], width, height);
        let delta = end - start;
        let base_length = delta.length().max(0.001);
        let entity = parent
            .spawn((
                Transform::from_xyz((start.x + end.x) * 0.5, (start.y + end.y) * 0.5, 0.15)
                    .with_rotation(Quat::from_rotation_z(delta.y.atan2(delta.x))),
                Visibility::Inherited,
            ))
            .id();
        parent
            .commands()
            .entity(entity)
            .with_children(|segment_parent| {
                segment_parent.spawn((
                    Mesh2d(meshes.add(Rectangle::new(base_length, thickness * 1.36))),
                    MeshMaterial2d(casing.clone()),
                    Transform::from_xyz(0.0, 0.0, -0.004),
                ));
                segment_parent.spawn((
                    Mesh2d(meshes.add(Rectangle::new(base_length, thickness))),
                    MeshMaterial2d(material.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                ));
                segment_parent.spawn((
                    Mesh2d(meshes.add(Rectangle::new(
                        base_length * 0.96,
                        (thickness * 0.16).max(1.2),
                    ))),
                    MeshMaterial2d(highlight.clone()),
                    Transform::from_xyz(0.0, thickness * 0.22, 0.006),
                ));
            });
        segments.push(PipeSegmentVisual {
            entity,
            base_length,
        });
    }
    let mut joints = Vec::with_capacity(points.len());
    for point in points {
        let local = local_design_to_world(*point, width, height);
        let entity = parent
            .spawn((
                Transform::from_xyz(local.x, local.y, 0.16),
                Visibility::Inherited,
            ))
            .id();
        parent
            .commands()
            .entity(entity)
            .with_children(|joint_parent| {
                joint_parent.spawn((
                    Mesh2d(meshes.add(Circle::new(thickness * 0.78))),
                    MeshMaterial2d(casing.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                ));
                joint_parent.spawn((
                    Mesh2d(meshes.add(Circle::new(thickness * 0.55))),
                    MeshMaterial2d(material.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.005),
                ));
                joint_parent.spawn((
                    Mesh2d(meshes.add(Circle::new((thickness * 0.16).max(1.2)))),
                    MeshMaterial2d(highlight.clone()),
                    Transform::from_xyz(0.0, thickness * 0.16, 0.01),
                ));
            });
        joints.push(entity);
    }
    PipeVisual { segments, joints }
}

fn local_design_to_world(point: [f32; 2], width: f32, height: f32) -> Vec2 {
    Vec2::new(point[0] - width * 0.5, height * 0.5 - point[1])
}

#[allow(clippy::too_many_arguments)]
/// 2D 设备符号的绘制笔：统一调色板与常用图元，避免每个零件重复写生成代码。
struct SymbolPen<'a, 'w> {
    parent: &'a mut ChildSpawnerCommands<'w>,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<ColorMaterial>,
}

impl<'a, 'w> SymbolPen<'a, 'w> {
    fn rect(&mut self, width: f32, height: f32, x: f32, y: f32, z: f32, color: Color) {
        self.parent.spawn((
            Mesh2d(self.meshes.add(Rectangle::new(width, height))),
            MeshMaterial2d(color_material(self.materials, color)),
            Transform::from_xyz(x, y, z),
        ));
    }

    fn circle(&mut self, radius: f32, x: f32, y: f32, z: f32, color: Color) {
        self.parent.spawn((
            Mesh2d(self.meshes.add(Circle::new(radius))),
            MeshMaterial2d(color_material(self.materials, color)),
            Transform::from_xyz(x, y, z),
        ));
    }

    fn ring(&mut self, inner: f32, outer: f32, x: f32, y: f32, z: f32, color: Color) {
        self.parent.spawn((
            Mesh2d(self.meshes.add(Annulus::new(inner, outer))),
            MeshMaterial2d(color_material(self.materials, color)),
            Transform::from_xyz(x, y, z),
        ));
    }

    fn rot(
        &mut self,
        width: f32,
        height: f32,
        x: f32,
        y: f32,
        z: f32,
        color: Color,
        rotation: f32,
    ) {
        self.parent.spawn((
            Mesh2d(self.meshes.add(Rectangle::new(width, height))),
            MeshMaterial2d(color_material(self.materials, color)),
            Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_z(rotation)),
        ));
    }

    /// 圆角矩形：两片矩形加四个圆角。
    fn rounded_with(
        &mut self,
        material: &Handle<ColorMaterial>,
        width: f32,
        height: f32,
        radius: f32,
        x: f32,
        y: f32,
        z: f32,
    ) {
        let radius = radius.max(0.0).min(width * 0.5).min(height * 0.5);
        if radius < 0.5 {
            self.parent.spawn((
                Mesh2d(self.meshes.add(Rectangle::new(width, height))),
                MeshMaterial2d(material.clone()),
                Transform::from_xyz(x, y, z),
            ));
            return;
        }
        self.parent.spawn((
            Mesh2d(
                self.meshes
                    .add(Rectangle::new(width, height - radius * 2.0)),
            ),
            MeshMaterial2d(material.clone()),
            Transform::from_xyz(x, y, z),
        ));
        self.parent.spawn((
            Mesh2d(
                self.meshes
                    .add(Rectangle::new(width - radius * 2.0, height)),
            ),
            MeshMaterial2d(material.clone()),
            Transform::from_xyz(x, y, z),
        ));
        for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            self.parent.spawn((
                Mesh2d(self.meshes.add(Circle::new(radius))),
                MeshMaterial2d(material.clone()),
                Transform::from_xyz(
                    x + sx * (width * 0.5 - radius),
                    y + sy * (height * 0.5 - radius),
                    z,
                ),
            ));
        }
    }

    fn rounded(
        &mut self,
        width: f32,
        height: f32,
        radius: f32,
        x: f32,
        y: f32,
        z: f32,
        color: Color,
    ) {
        let material = color_material(self.materials, color);
        self.rounded_with(&material, width, height, radius, x, y, z);
    }

    /// 指示灯：外圈光晕加灯芯。
    fn led(&mut self, x: f32, y: f32, z: f32, color: Color, radius: f32) {
        self.ring(
            radius * 1.25,
            radius * 2.1,
            x,
            y,
            z - 0.004,
            color.with_alpha(0.25),
        );
        self.circle(radius, x, y, z, color);
        self.circle(
            radius * 0.34,
            x - radius * 0.18,
            y + radius * 0.2,
            z + 0.004,
            Color::srgb(0.96, 1.0, 1.0),
        );
    }

    /// 压力表：表壳、表盘和指针。
    fn gauge(
        &mut self,
        x: f32,
        y: f32,
        z: f32,
        radius: f32,
        rim: Color,
        face: Color,
        needle: Color,
    ) {
        self.ring(radius * 0.7, radius, x, y, z, rim);
        self.circle(radius * 0.7, x, y, z - 0.005, face);
        self.rot(
            radius * 0.62,
            0.8,
            x + radius * 0.14,
            y + radius * 0.14,
            z + 0.005,
            needle,
            -0.8,
        );
        for angle in [-2.35_f32, -1.57, -0.8] {
            self.rot(
                radius * 0.2,
                0.65,
                x + angle.cos() * radius * 0.48,
                y + angle.sin() * radius * 0.48,
                z + 0.006,
                needle,
                angle + std::f32::consts::FRAC_PI_2,
            );
        }
        self.circle(radius * 0.12, x, y, z + 0.008, rim);
    }

    /// 指向 +X 的人字箭头。
    fn chevron(&mut self, x: f32, y: f32, z: f32, size: f32, color: Color) {
        let stroke = (size * 0.24).max(1.2);
        self.rot(size, stroke, x, y + size * 0.27, z, color, -0.57);
        self.rot(size, stroke, x, y - size * 0.27, z, color, 0.57);
    }

    fn line(&mut self, from: Vec2, to: Vec2, thickness: f32, z: f32, color: Color) {
        spawn_flat_line(
            self.parent,
            self.meshes,
            color_material(self.materials, color),
            from,
            to,
            thickness,
            z,
        );
    }

    /// 可转动的叶轮：六片后掠叶片加轮毂。
    fn rotor(&mut self, center: Vec2, radius: f32, rotors: &mut Vec<Entity>) {
        let rotor = self
            .parent
            .spawn((
                Transform::from_xyz(center.x, center.y, 0.2),
                HmiRotor {
                    axis: RotorAxis::LocalZ,
                },
                HmiSpin::default(),
                Visibility::Inherited,
            ))
            .id();
        rotors.push(rotor);
        self.parent
            .commands()
            .entity(rotor)
            .with_children(|rotor_parent| {
                let blade = color_material(self.materials, Color::srgb(0.25, 0.7, 0.77));
                for index in 0..6 {
                    let angle = index as f32 / 6.0 * std::f32::consts::TAU;
                    let reach = radius * 0.58;
                    rotor_parent.spawn((
                        Mesh2d(
                            self.meshes
                                .add(Rectangle::new(radius * 0.62, (radius * 0.28).max(2.5))),
                        ),
                        MeshMaterial2d(blade.clone()),
                        Transform::from_xyz(reach * angle.cos(), reach * angle.sin(), 0.0)
                            .with_rotation(Quat::from_rotation_z(angle + 0.4)),
                    ));
                    rotor_parent.spawn((
                        Mesh2d(
                            self.meshes
                                .add(Rectangle::new(radius * 0.18, (radius * 0.08).max(1.0))),
                        ),
                        MeshMaterial2d(color_material(
                            self.materials,
                            Color::srgb(0.68, 0.94, 0.97),
                        )),
                        Transform::from_xyz(
                            (reach + radius * 0.16) * angle.cos(),
                            (reach + radius * 0.16) * angle.sin(),
                            0.01,
                        )
                        .with_rotation(Quat::from_rotation_z(angle + 0.4)),
                    ));
                }
                rotor_parent.spawn((
                    Mesh2d(self.meshes.add(Circle::new(radius * 0.25))),
                    MeshMaterial2d(color_material(self.materials, Color::srgb(0.34, 0.9, 0.86))),
                    Transform::from_xyz(0.0, 0.0, 0.02),
                ));
                rotor_parent.spawn((
                    Mesh2d(self.meshes.add(Circle::new(radius * 0.1))),
                    MeshMaterial2d(color_material(
                        self.materials,
                        Color::srgb(0.88, 0.98, 0.98),
                    )),
                    Transform::from_xyz(0.0, 0.0, 0.025),
                ));
            });
    }
}

#[derive(Clone, Copy)]
struct SymbolTheme {
    shadow: Color,
    recess: Color,
    panel: Color,
    line: Color,
    steel: Color,
    accent: Color,
    copper: Color,
    water: Color,
    warning: Color,
    face: Color,
    green: Color,
    amber: Color,
    blue: Color,
    red: Color,
    glass: Color,
    ceramic: Color,
    family: Color,
}

fn equipment_family_accent(equipment: EquipmentKind) -> Color {
    match equipment {
        EquipmentKind::Fan
        | EquipmentKind::Ahu
        | EquipmentKind::AirCurtain
        | EquipmentKind::PrecisionAc
        | EquipmentKind::Chiller
        | EquipmentKind::CoolingTower
        | EquipmentKind::HeatExchanger => Color::srgb(0.28, 0.88, 0.82),
        EquipmentKind::Pump | EquipmentKind::Valve | EquipmentKind::WaterTank => {
            Color::srgb(0.3, 0.66, 0.98)
        }
        EquipmentKind::ControlCabinet | EquipmentKind::Transformer => Color::srgb(0.55, 0.68, 1.0),
        EquipmentKind::SmokeDetector
        | EquipmentKind::ManualCallPoint
        | EquipmentKind::FireHydrant => Color::srgb(1.0, 0.44, 0.4),
        EquipmentKind::Turnstile => Color::srgb(0.32, 0.9, 0.68),
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_equipment(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    font: &HmiFont,
    width: f32,
    height: f32,
    equipment: EquipmentKind,
    label: &str,
    material_list: &mut Vec<Handle<ColorMaterial>>,
    rotors: &mut Vec<Entity>,
) {
    let shadow = Color::srgb(0.018, 0.04, 0.06);
    let stroke = Color::srgb(0.24, 0.4, 0.54);
    let recess = Color::srgb(0.045, 0.095, 0.135);
    let panel = Color::srgb(0.125, 0.25, 0.325);
    let line = Color::srgb(0.22, 0.42, 0.54);
    let steel = Color::srgb(0.66, 0.78, 0.84);
    let accent = Color::srgb(0.32, 0.86, 0.82);
    let copper = Color::srgb(0.88, 0.56, 0.32);
    let water = Color::srgb(0.22, 0.64, 0.9);
    let warning = Color::srgb(0.98, 0.72, 0.22);
    let face = Color::srgb(0.87, 0.94, 0.96);
    let green = Color::srgb(0.26, 0.96, 0.8);
    let amber = Color::srgb(1.0, 0.72, 0.25);
    let blue = Color::srgb(0.36, 0.78, 1.0);
    let red = Color::srgb(1.0, 0.36, 0.36);
    let glass = Color::srgba(0.34, 0.72, 0.95, 0.48);
    let ceramic = Color::srgb(0.86, 0.92, 0.95);
    let family = equipment_family_accent(equipment);
    let theme = SymbolTheme {
        shadow,
        recess,
        panel,
        line,
        steel,
        accent,
        copper,
        water,
        warning,
        face,
        green,
        amber,
        blue,
        red,
        glass,
        ceramic,
        family,
    };
    let tau = std::f32::consts::TAU;
    let quarter = std::f32::consts::FRAC_PI_4;
    let third = std::f32::consts::FRAC_PI_3;

    // 卡片：投影、描边、随状态变色的机身；下方留给标签，上方是设备图形区。
    let unit = width.min(height);
    let radius = (unit * 0.09).clamp(3.0, 9.0);
    let label_band = (height * 0.2).clamp(18.0, 28.0);
    let label_size = if height < 64.0 { 11.0 } else { 14.0 };
    let bottom = -height * 0.5 + label_band;
    let top = height * 0.5 - 5.0;
    let art_height = (top - bottom).max(8.0);
    let art_center = (top + bottom) * 0.5;
    let left = -width * 0.5 + 6.0;
    let right = width * 0.5 - 6.0;
    let inner_width = right - left;

    let body = color_material(materials, Color::srgb(0.07, 0.15, 0.195));
    material_list.push(body.clone());
    let mut pen = SymbolPen {
        parent,
        meshes,
        materials,
    };
    pen.rounded(
        width + 4.0,
        height + 4.0,
        radius + 2.0,
        0.0,
        0.0,
        0.02,
        shadow,
    );
    pen.rounded(width, height, radius, 0.0, 0.0, 0.03, stroke);
    pen.rounded_with(
        &body,
        width - 3.0,
        height - 3.0,
        radius - 1.5,
        0.0,
        0.0,
        0.04,
    );
    let label_center_y = -height * 0.5 + label_band * 0.5;
    pen.rounded(
        (width - 8.0).max(4.0),
        (label_band - 3.0).max(2.0),
        2.5,
        0.0,
        label_center_y,
        0.055,
        Color::srgb(0.035, 0.064, 0.094),
    );
    let top_accent_width = (width * 0.2).clamp(24.0, 64.0);
    pen.rounded(
        top_accent_width,
        3.0,
        1.5,
        -width * 0.5 + 10.0 + top_accent_width * 0.5,
        height * 0.5 - 1.5,
        0.065,
        family,
    );
    pen.rounded(
        2.5,
        (label_band * 0.42).max(4.0),
        1.25,
        -width * 0.5 + 8.5,
        label_center_y,
        0.065,
        family,
    );
    pen.rect(
        (width - 3.0 - radius * 2.0).max(4.0),
        1.0,
        0.0,
        height * 0.5 - 3.5,
        0.045,
        Color::srgba(1.0, 1.0, 1.0, 0.07),
    );
    pen.rect((width - 22.0).max(8.0), 1.0, 0.0, bottom - 2.0, 0.25, line);

    match equipment {
        EquipmentKind::Fan => {
            let housing_width = inner_width - 2.0;
            let housing_height = art_height - 2.0;
            let center = Vec2::new(0.0, art_center);
            let radius = (housing_height.min(housing_width) * 0.5 - 7.5).clamp(6.0, 48.0);
            pen.rounded(
                housing_width + 4.0,
                housing_height + 4.0,
                5.0,
                0.0,
                center.y,
                0.05,
                shadow,
            );
            pen.rounded(
                housing_width,
                housing_height,
                4.0,
                0.0,
                center.y,
                0.06,
                panel,
            );
            pen.rounded(
                housing_width - 6.0,
                housing_height - 6.0,
                3.0,
                0.0,
                center.y,
                0.07,
                recess,
            );
            for (sx, sy) in [(-1.0_f32, 1.0_f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                pen.circle(
                    1.7,
                    sx * (housing_width * 0.5 - 4.5),
                    center.y + sy * (housing_height * 0.5 - 4.5),
                    0.11,
                    steel,
                );
            }
            // 进风口与叶轮。
            pen.ring(radius + 1.5, radius + 5.5, center.x, center.y, 0.1, accent);
            pen.circle(radius + 1.5, center.x, center.y, 0.105, shadow);
            pen.rotor(center, radius, rotors);
            // 防护网。
            pen.ring(
                radius * 0.45,
                radius * 0.45 + 1.0,
                center.x,
                center.y,
                0.225,
                line,
            );
            pen.ring(
                radius * 0.8,
                radius * 0.8 + 1.0,
                center.x,
                center.y,
                0.225,
                line,
            );
            for index in 0..4 {
                pen.rot(
                    radius * 2.1,
                    0.9,
                    center.x,
                    center.y,
                    0.235,
                    line,
                    index as f32 * quarter,
                );
            }
            pen.circle(radius * 0.14, center.x, center.y, 0.24, steel);
            // 空间足够时补上就地控制箱和气流箭头。
            let side_space = housing_width * 0.5 - radius - 8.0;
            if side_space > 12.0 {
                let box_width = side_space - 6.0;
                let box_x = housing_width * 0.5 - side_space * 0.5 - 5.0;
                pen.rounded(
                    box_width,
                    housing_height * 0.36,
                    2.0,
                    box_x,
                    center.y + housing_height * 0.2,
                    0.12,
                    panel,
                );
                pen.led(box_x, center.y + housing_height * 0.29, 0.14, green, 1.6);
                pen.led(box_x, center.y + housing_height * 0.2, 0.14, amber, 1.6);
                pen.rect(
                    box_width * 0.6,
                    1.2,
                    box_x,
                    center.y + housing_height * 0.1,
                    0.14,
                    line,
                );
                for index in 0..2 {
                    pen.chevron(
                        box_x,
                        center.y - housing_height * 0.22 - index as f32 * 8.0,
                        0.13,
                        7.0,
                        accent,
                    );
                }
            }
        }
        EquipmentKind::Pump => {
            let base_h = (art_height * 0.08).clamp(4.0, 8.0);
            let base_y = bottom + base_h * 0.5;
            let base_top = bottom + base_h;
            let axis_y = base_top + (art_height - base_h) * 0.42;
            let radius = ((art_height - base_h) * 0.5 - 9.0).clamp(7.0, 40.0);
            let volute_x = left + radius + (inner_width * 0.08).max(4.0);
            let motor_width = (inner_width * 0.36).clamp(16.0, 72.0);
            let motor_height = (radius * 1.5).min(art_height - base_h - 14.0).max(8.0);
            let motor_x = right - motor_width * 0.5 - 2.0;

            // 底座。
            pen.rect(inner_width, base_h, 0.0, base_y, 0.07, shadow);
            pen.rect(inner_width - 4.0, 1.0, 0.0, base_top - 0.5, 0.08, line);
            for x in [-inner_width * 0.44, inner_width * 0.44] {
                pen.circle(1.3, x, base_y, 0.09, steel);
            }

            // 吸入口。
            let stub_width = (volute_x - left).max(2.0);
            pen.rect(
                stub_width,
                radius * 0.5,
                left + stub_width * 0.5,
                axis_y,
                0.085,
                panel,
            );
            pen.rect(3.5, radius, left + 1.75, axis_y, 0.11, steel);
            for dy in [-0.36, 0.36] {
                pen.circle(0.9, left + 1.75, axis_y + dy * radius, 0.13, shadow);
            }

            // 泵脚与蜗壳。
            let foot_top = axis_y - radius;
            if foot_top - base_top > 1.0 {
                pen.rect(
                    radius * 0.9,
                    foot_top - base_top,
                    volute_x,
                    (foot_top + base_top) * 0.5,
                    0.08,
                    panel,
                );
            }
            pen.ring(radius, radius + 4.0, volute_x, axis_y, 0.1, accent);
            pen.circle(radius, volute_x, axis_y, 0.105, recess);
            for index in 0..6 {
                let angle = index as f32 / 6.0 * tau;
                pen.circle(
                    1.0,
                    volute_x + (radius + 2.0) * angle.cos(),
                    axis_y + (radius + 2.0) * angle.sin(),
                    0.12,
                    steel,
                );
            }
            pen.rotor(Vec2::new(volute_x, axis_y), radius * 0.8, rotors);
            pen.ring(
                radius * 0.42,
                radius * 0.42 + 1.0,
                volute_x,
                axis_y,
                0.225,
                line,
            );
            pen.circle(radius * 0.13, volute_x, axis_y, 0.24, steel);

            // 吐出管与压力表。
            let nozzle_bottom = axis_y + radius * 0.8;
            let nozzle_height = (top - 3.0 - nozzle_bottom).max(0.0);
            if nozzle_height > 2.0 {
                pen.rect(
                    radius * 0.42,
                    nozzle_height,
                    volute_x,
                    nozzle_bottom + nozzle_height * 0.5,
                    0.09,
                    panel,
                );
                pen.rect(radius * 0.72, 3.0, volute_x, top - 1.5, 0.11, steel);
            }
            let gauge_radius = (radius * 0.2).clamp(2.6, 5.5);
            let gauge_y = nozzle_bottom + nozzle_height * 0.5 + 2.0;
            pen.gauge(
                volute_x + radius * 0.62,
                gauge_y,
                0.14,
                gauge_radius,
                steel,
                face,
                red,
            );
            pen.line(
                Vec2::new(volute_x + radius * 0.21, axis_y + radius * 0.55),
                Vec2::new(volute_x + radius * 0.62, gauge_y - gauge_radius),
                1.0,
                0.12,
                copper,
            );

            // 联轴器护罩。
            let gap_start = volute_x + radius + 2.0;
            let gap_end = motor_x - motor_width * 0.5;
            if gap_end - gap_start > 3.0 {
                let guard_x = (gap_start + gap_end) * 0.5;
                pen.rect(
                    gap_end - gap_start + 2.0,
                    radius * 0.8,
                    guard_x,
                    axis_y,
                    0.088,
                    warning,
                );
                for dy in [-0.2, 0.2] {
                    pen.rect(
                        gap_end - gap_start - 1.0,
                        1.0,
                        guard_x,
                        axis_y + dy * radius,
                        0.09,
                        shadow,
                    );
                }
            }

            // 电机：机座、散热筋、风罩和接线盒。
            let motor_bottom = axis_y - motor_height * 0.5;
            if motor_bottom - base_top > 1.0 {
                pen.rect(
                    motor_width * 0.7,
                    motor_bottom - base_top,
                    motor_x,
                    (motor_bottom + base_top) * 0.5,
                    0.08,
                    panel,
                );
            }
            pen.rounded(motor_width, motor_height, 3.0, motor_x, axis_y, 0.09, panel);
            let fin_count = (motor_width / 7.0).clamp(2.0, 7.0) as usize;
            for index in 0..fin_count {
                let x = motor_x - motor_width * 0.36
                    + index as f32 * (motor_width * 0.56) / fin_count as f32;
                pen.rect(1.1, motor_height * 0.78, x, axis_y, 0.1, line);
            }
            pen.rounded(
                motor_width * 0.2,
                motor_height * 0.9,
                2.0,
                motor_x + motor_width * 0.38,
                axis_y,
                0.105,
                shadow,
            );
            for index in 0..3 {
                pen.rect(
                    0.9,
                    motor_height * 0.6,
                    motor_x + motor_width * (0.31 + index as f32 * 0.07),
                    axis_y,
                    0.11,
                    accent,
                );
            }
            let head_room = top - (axis_y + motor_height * 0.5);
            if head_room > 7.0 {
                pen.rect(
                    motor_width * 0.36,
                    head_room * 0.55,
                    motor_x - motor_width * 0.12,
                    axis_y + motor_height * 0.5 + head_room * 0.275,
                    0.1,
                    shadow,
                );
                pen.rect(
                    motor_width * 0.1,
                    1.2,
                    motor_x - motor_width * 0.12,
                    axis_y + motor_height * 0.5 + head_room * 0.3,
                    0.11,
                    accent,
                );
            }
        }
        EquipmentKind::Ahu => {
            let unit_width = inner_width - 8.0;
            let unit_height = art_height - 9.0;
            let unit_y = art_center - 3.0;
            let top_y = unit_y + unit_height * 0.5;
            let bottom_y = unit_y - unit_height * 0.5;
            let split_y = unit_y - unit_height * 0.14;

            // 压顶、底座、箱体和分段线。
            pen.rect(unit_width + 6.0, 3.0, 0.0, top_y + 1.0, 0.06, shadow);
            pen.rect(unit_width + 4.0, 3.0, 0.0, bottom_y - 1.0, 0.06, shadow);
            pen.rounded(unit_width, unit_height, 4.0, 0.0, unit_y, 0.065, panel);
            pen.rounded(
                unit_width - 4.0,
                unit_height - 4.0,
                3.0,
                0.0,
                unit_y,
                0.07,
                recess,
            );
            pen.rect(unit_width - 4.0, 1.3, 0.0, split_y, 0.08, line);
            for x in [-unit_width * 0.34, 0.0, unit_width * 0.34] {
                pen.rect(1.3, unit_height - 4.0, x, unit_y, 0.08, line);
            }

            // 风机段：两台送风机。
            let fan_y = (split_y + top_y) * 0.5;
            let radius = ((top_y - split_y) * 0.5 - 8.0)
                .min(unit_width * 0.17 - 8.0)
                .max(5.0);
            for x in [-unit_width * 0.17, unit_width * 0.17] {
                pen.ring(radius + 1.5, radius + 5.0, x, fan_y, 0.1, accent);
                pen.circle(radius + 1.5, x, fan_y, 0.105, shadow);
                pen.rotor(Vec2::new(x, fan_y), radius, rotors);
                pen.ring(radius * 0.5, radius * 0.5 + 1.0, x, fan_y, 0.225, line);
                pen.circle(radius * 0.14, x, fan_y, 0.24, steel);
                for (sx, sy) in [(-1.0_f32, 1.0_f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                    pen.circle(
                        1.2,
                        x + sx * (radius + 7.5),
                        fan_y + sy * (radius + 7.5),
                        0.12,
                        steel,
                    );
                }
            }

            // 滤网段与控制面板。
            for index in 0..5 {
                let y = split_y + 5.0 + index as f32 * (top_y - split_y - 10.0) / 4.0;
                pen.rect(unit_width * 0.11, 1.2, -unit_width * 0.42, y, 0.1, accent);
            }
            let panel_x = unit_width * 0.42;
            let panel_h = (top_y - split_y) * 0.5;
            pen.rounded(unit_width * 0.12, panel_h, 2.0, panel_x, fan_y, 0.1, shadow);
            pen.rect(
                unit_width * 0.08,
                panel_h * 0.34,
                panel_x,
                fan_y + panel_h * 0.18,
                0.11,
                accent,
            );
            for (index, color) in [green, amber, blue].into_iter().enumerate() {
                pen.led(
                    panel_x + (index as f32 - 1.0) * unit_width * 0.032,
                    fan_y - panel_h * 0.24,
                    0.12,
                    color,
                    1.3,
                );
            }

            // 下排：表冷器与检修门。
            let lower_y = (bottom_y + split_y) * 0.5;
            let lower_h = (split_y - bottom_y) - 6.0;
            pen.rect(unit_width * 0.3, lower_h, 0.0, lower_y, 0.09, shadow);
            for index in 0..5 {
                pen.rect(
                    unit_width * 0.26,
                    1.1,
                    0.0,
                    lower_y - lower_h * 0.34 + index as f32 * lower_h * 0.17,
                    0.1,
                    accent,
                );
            }
            for sign in [-1.0_f32, 1.0] {
                let door_x = sign * unit_width * 0.25;
                pen.rounded(
                    unit_width * 0.24,
                    lower_h,
                    2.0,
                    door_x,
                    lower_y,
                    0.09,
                    panel,
                );
                pen.circle(lower_h * 0.2, door_x, lower_y, 0.105, water);
                pen.ring(lower_h * 0.2, lower_h * 0.27, door_x, lower_y, 0.11, steel);
                pen.rect(
                    2.0,
                    lower_h * 0.36,
                    door_x - sign * unit_width * 0.09,
                    lower_y,
                    0.12,
                    steel,
                );
            }

            // 顶部检修盖与出风接口。
            for x in [-unit_width * 0.25, unit_width * 0.25] {
                pen.rect(unit_width * 0.16, 4.0, x, top_y + 4.5, 0.08, panel);
                pen.rect(unit_width * 0.1, 1.2, x, top_y + 4.5, 0.09, recess);
            }
            pen.rect(
                3.0,
                unit_height * 0.5,
                right - 1.5,
                unit_y + unit_height * 0.08,
                0.12,
                steel,
            );
        }
        EquipmentKind::Valve => {
            let axis_y = bottom + art_height * 0.36;
            let body_size = (art_height * 0.46).clamp(9.0, 46.0).min(inner_width * 0.44);
            let pipe_height = body_size * 0.42;
            let pipe_start = body_size * 0.38;
            let pipe_width = (right - pipe_start).max(2.0);
            for sign in [-1.0_f32, 1.0] {
                pen.rect(
                    pipe_width,
                    pipe_height,
                    sign * (pipe_start + pipe_width * 0.5),
                    axis_y,
                    0.08,
                    panel,
                );
                pen.rect(
                    3.5,
                    body_size * 0.86,
                    sign * (right - 1.75),
                    axis_y,
                    0.11,
                    steel,
                );
                for dy in [-0.3, 0.3] {
                    pen.circle(
                        0.9,
                        sign * (right - 1.75),
                        axis_y + dy * body_size,
                        0.13,
                        shadow,
                    );
                }
            }
            // 阀体、阀盖、阀杆和手轮。
            pen.ring(body_size * 0.52, body_size * 0.64, 0.0, axis_y, 0.1, line);
            pen.rot(
                body_size * 0.78,
                body_size * 0.78,
                0.0,
                axis_y,
                0.12,
                panel,
                quarter,
            );
            pen.rot(
                body_size * 0.44,
                body_size * 0.44,
                0.0,
                axis_y,
                0.135,
                accent,
                quarter,
            );
            let bonnet_y = axis_y + body_size * 0.56;
            pen.rect(
                body_size * 0.5,
                body_size * 0.12 + 1.0,
                0.0,
                bonnet_y,
                0.14,
                steel,
            );
            let wheel_outer = (body_size * 0.3).clamp(4.0, 13.0);
            let wheel_y = (top - wheel_outer).max(bonnet_y + wheel_outer + 1.0);
            pen.rect(
                2.0,
                wheel_y - bonnet_y,
                0.0,
                (wheel_y + bonnet_y) * 0.5,
                0.14,
                steel,
            );
            pen.ring(wheel_outer * 0.62, wheel_outer, 0.0, wheel_y, 0.16, accent);
            for index in 0..3 {
                pen.rot(
                    wheel_outer * 1.9,
                    1.3,
                    0.0,
                    wheel_y,
                    0.155,
                    line,
                    index as f32 * third,
                );
            }
            pen.circle(wheel_outer * 0.3, 0.0, wheel_y, 0.17, steel);
            // 开度标尺。
            if right - wheel_outer > 12.0 {
                let scale_x = wheel_outer + 6.0;
                for index in 0..4 {
                    let y = bonnet_y + 2.0 + index as f32 * (wheel_y - bonnet_y - 2.0) / 3.0;
                    pen.rect(4.0, 1.0, scale_x, y, 0.15, line);
                }
                pen.rect(
                    5.0,
                    1.6,
                    scale_x - 1.0,
                    (bonnet_y + wheel_y) * 0.5 + 1.0,
                    0.16,
                    red,
                );
            }
        }
        EquipmentKind::Chiller => {
            let base_h = 3.0;
            let body_w = inner_width - 10.0;
            let body_h = art_height * 0.64;
            let body_y = bottom + base_h + body_h * 0.5;
            let body_top = body_y + body_h * 0.5;

            // 底座与机体。
            pen.rect(
                body_w + 8.0,
                base_h,
                0.0,
                bottom + base_h * 0.5,
                0.07,
                shadow,
            );
            for x in [-body_w * 0.4, 0.0, body_w * 0.4] {
                pen.circle(1.1, x, bottom + base_h * 0.5, 0.09, steel);
            }
            pen.rounded(body_w, body_h, 4.0, 0.0, body_y, 0.08, panel);
            pen.rounded(body_w - 4.0, body_h - 4.0, 3.0, 0.0, body_y, 0.09, recess);

            // 冷凝风机。
            let radius = (body_h * 0.3 - 2.0).min(body_w * 0.17 - 6.0).max(4.0);
            let fan_y = body_y + body_h * 0.14;
            for x in [-body_w * 0.2, body_w * 0.2] {
                pen.ring(radius + 1.2, radius + 4.0, x, fan_y, 0.1, accent);
                pen.circle(radius + 1.2, x, fan_y, 0.105, shadow);
                pen.rotor(Vec2::new(x, fan_y), radius, rotors);
                pen.ring(radius * 0.5, radius * 0.5 + 1.0, x, fan_y, 0.225, line);
                pen.circle(radius * 0.14, x, fan_y, 0.24, steel);
            }

            // 冷凝盘管与控制面板。
            let coil_h = body_h * 0.3;
            let coil_y = body_y - body_h * 0.27;
            let fin_count = ((body_w * 0.5) / 4.5).clamp(4.0, 14.0) as usize;
            let fin_span = body_w * 0.5;
            let fin_start = -body_w * 0.44;
            for index in 0..fin_count {
                let x = fin_start + index as f32 * fin_span / (fin_count - 1) as f32;
                pen.rect(1.0, coil_h, x, coil_y, 0.11, line);
            }
            pen.rect(
                fin_span + 4.0,
                1.2,
                fin_start + fin_span * 0.5,
                coil_y + coil_h * 0.5 + 1.0,
                0.115,
                accent,
            );
            pen.rect(
                fin_span + 4.0,
                1.2,
                fin_start + fin_span * 0.5,
                coil_y - coil_h * 0.5 - 1.0,
                0.115,
                accent,
            );
            let panel_x = body_w * 0.32;
            pen.rounded(
                body_w * 0.24,
                body_h * 0.34,
                2.0,
                panel_x,
                coil_y,
                0.12,
                shadow,
            );
            pen.rect(
                body_w * 0.16,
                body_h * 0.12,
                panel_x,
                coil_y + body_h * 0.06,
                0.13,
                accent,
            );
            for (index, color) in [green, amber, blue].into_iter().enumerate() {
                pen.led(
                    panel_x + (index as f32 - 1.0) * body_w * 0.055,
                    coil_y - body_h * 0.09,
                    0.14,
                    color,
                    1.2,
                );
            }

            // 两侧水接口。
            let nozzle_r = (body_h * 0.09).clamp(2.4, 6.0);
            for sign in [-1.0_f32, 1.0] {
                let x = sign * body_w * 0.5;
                pen.circle(nozzle_r, x, coil_y, 0.13, steel);
                pen.circle(nozzle_r * 0.55, x, coil_y, 0.14, shadow);
            }

            // 顶部压缩机与冷媒总管。
            let head_room = top - body_top;
            if head_room > 7.0 {
                let unit_h = (head_room * 0.55).min(12.0);
                let unit_y = body_top + unit_h * 0.5 + 1.0;
                for x in [-body_w * 0.2, body_w * 0.2] {
                    pen.rounded(body_w * 0.26, unit_h, unit_h * 0.45, x, unit_y, 0.1, panel);
                    for index in 0..3 {
                        pen.rect(
                            1.0,
                            unit_h * 0.6,
                            x + (index as f32 - 1.0) * body_w * 0.05,
                            unit_y,
                            0.11,
                            line,
                        );
                    }
                    pen.rect(1.3, 2.0, x, body_top + unit_h + 1.0, 0.095, copper);
                }
                pen.rect(
                    body_w * 0.4,
                    1.3,
                    0.0,
                    body_top + unit_h + 2.2,
                    0.095,
                    copper,
                );
            }
        }
        EquipmentKind::CoolingTower => {
            let base_h = 3.0;
            let legs_h = (art_height * 0.1).clamp(4.0, 14.0);
            let basin_h = (art_height * 0.07).clamp(4.0, 10.0);
            let shell_h = art_height - base_h - legs_h - basin_h - (art_height * 0.24).max(16.0);
            let legs_y = bottom + base_h + legs_h * 0.5;
            let basin_y = bottom + base_h + legs_h + basin_h * 0.5;
            let shell_bottom = bottom + base_h + legs_h + basin_h;
            let shell_top = shell_bottom + shell_h;

            // 底座、支腿和集水盘。
            pen.rect(
                inner_width * 0.78,
                base_h,
                0.0,
                bottom + base_h * 0.5,
                0.07,
                shadow,
            );
            for sign in [-1.0_f32, 1.0] {
                pen.rect(
                    inner_width * 0.06,
                    legs_h,
                    sign * inner_width * 0.3,
                    legs_y,
                    0.08,
                    panel,
                );
            }
            if legs_h > 8.0 {
                let brace = (legs_h / (inner_width * 0.6)).atan();
                pen.rot(inner_width * 0.6, 1.0, 0.0, legs_y, 0.085, line, brace);
                pen.rot(inner_width * 0.6, 1.0, 0.0, legs_y, 0.085, line, -brace);
            }
            pen.rect(inner_width * 0.84, basin_h, 0.0, basin_y, 0.09, panel);
            pen.rect(
                inner_width * 0.74,
                basin_h * 0.36,
                0.0,
                basin_y - basin_h * 0.12,
                0.1,
                water,
            );

            // 塔体：三层收分。
            let tiers = [(0.72_f32, 0.42_f32), (0.6, 0.33), (0.48, 0.25)];
            let mut tier_bottom = shell_bottom;
            for (index, (width_ratio, height_ratio)) in tiers.into_iter().enumerate() {
                let tier_h = shell_h * height_ratio;
                pen.rect(
                    inner_width * width_ratio,
                    tier_h + 0.5,
                    0.0,
                    tier_bottom + tier_h * 0.5,
                    0.1 + index as f32 * 0.005,
                    panel,
                );
                tier_bottom += tier_h;
            }
            let tier1_h = shell_h * 0.42;
            for index in 0..5 {
                let y = shell_bottom + tier1_h * (0.14 + index as f32 * 0.18);
                pen.rect(inner_width * 0.62, 1.1, 0.0, y, 0.12, accent);
            }
            let tier2_h = shell_h * 0.33;
            let tier2_y = shell_bottom + shell_h * 0.42 + tier2_h * 0.5;
            for x in [-inner_width * 0.2, inner_width * 0.2] {
                pen.rect(1.0, tier2_h - 2.0, x, tier2_y, 0.12, line);
            }
            pen.rect(
                inner_width * 0.16,
                tier2_h * 0.62,
                0.0,
                tier2_y,
                0.125,
                recess,
            );
            pen.rect(
                1.6,
                tier2_h * 0.22,
                inner_width * 0.05,
                tier2_y,
                0.13,
                steel,
            );
            let tier3_y = shell_bottom + shell_h * 0.75 + shell_h * 0.125;
            pen.rect(
                inner_width * 0.2,
                2.2,
                -inner_width * 0.06,
                tier3_y,
                0.125,
                steel,
            );

            // 顶部平台、风机与护栏。
            pen.rect(inner_width * 0.54, 2.0, 0.0, shell_top + 1.0, 0.115, line);
            let fan_y = (top + shell_top) * 0.5;
            let radius = ((top - shell_top) * 0.5 - 6.0)
                .min(inner_width * 0.17)
                .max(5.0);
            pen.ring(radius + 1.2, radius + 4.0, 0.0, fan_y, 0.13, accent);
            pen.circle(radius + 1.2, 0.0, fan_y, 0.135, shadow);
            pen.rotor(Vec2::new(0.0, fan_y), radius, rotors);
            pen.ring(radius * 0.5, radius * 0.5 + 1.0, 0.0, fan_y, 0.225, line);
            pen.circle(radius * 0.14, 0.0, fan_y, 0.24, steel);
            for x in [-inner_width * 0.26, inner_width * 0.26] {
                pen.rect(
                    1.2,
                    top - shell_top - 2.0,
                    x,
                    (top + shell_top) * 0.5 + 1.0,
                    0.12,
                    steel,
                );
            }
            pen.rect(inner_width * 0.54, 1.2, 0.0, top - 1.0, 0.12, accent);
            pen.rect(
                inner_width * 0.54,
                1.0,
                0.0,
                (top + shell_top) * 0.5 + 1.0,
                0.12,
                line,
            );

            // 爬梯与出水口。
            let ladder_x = -inner_width * 0.4;
            pen.rect(
                1.6,
                shell_h + 2.0,
                ladder_x,
                shell_bottom + shell_h * 0.5,
                0.13,
                accent,
            );
            let rung_count = (shell_h / 9.0).clamp(3.0, 8.0) as usize;
            for index in 0..rung_count {
                let y =
                    shell_bottom + 3.0 + index as f32 * (shell_h - 6.0) / (rung_count - 1) as f32;
                pen.rect(
                    inner_width * 0.06,
                    1.1,
                    ladder_x + inner_width * 0.02,
                    y,
                    0.135,
                    accent,
                );
            }
            pen.rect(
                inner_width * 0.1,
                basin_h * 0.5,
                inner_width * 0.44,
                basin_y,
                0.095,
                panel,
            );
            pen.rect(2.4, basin_h * 0.9, right - 1.2, basin_y, 0.11, steel);
        }
        EquipmentKind::HeatExchanger => {
            let base_h = 3.0;
            let frame_h = art_height - base_h - 7.0;
            let frame_y = bottom + base_h + frame_h * 0.5;
            let frame_w = inner_width - 10.0;

            // 底座与两端压紧板。
            pen.rect(
                frame_w + 8.0,
                base_h,
                0.0,
                bottom + base_h * 0.5,
                0.07,
                shadow,
            );
            for sign in [-1.0_f32, 1.0] {
                pen.rounded(
                    6.0,
                    frame_h,
                    1.5,
                    sign * (frame_w * 0.5 - 3.0),
                    frame_y,
                    0.09,
                    panel,
                );
                pen.rect(
                    1.2,
                    1.2,
                    sign * (frame_w * 0.5 - 3.0),
                    bottom + base_h * 0.5,
                    0.1,
                    steel,
                );
            }

            // 板片束、上下导杆和拉紧螺栓。
            let plate_count = ((frame_w - 18.0) / 5.0).clamp(5.0, 18.0) as usize;
            let plate_step = (frame_w - 20.0) / (plate_count - 1) as f32;
            let plate_width = (plate_step * 0.55).clamp(2.0, 5.0);
            for index in 0..plate_count {
                let x = -frame_w * 0.5 + 10.0 + index as f32 * plate_step;
                pen.rect(
                    plate_width,
                    frame_h * 0.84,
                    x,
                    frame_y,
                    0.1,
                    if index % 2 == 0 { steel } else { line },
                );
            }
            pen.rect(
                frame_w - 4.0,
                2.0,
                0.0,
                frame_y + frame_h * 0.46,
                0.11,
                steel,
            );
            pen.rect(
                frame_w - 4.0,
                2.0,
                0.0,
                frame_y - frame_h * 0.46,
                0.11,
                steel,
            );
            for y in [frame_y + frame_h * 0.3, frame_y - frame_h * 0.3] {
                pen.rect(frame_w + 6.0, 1.4, 0.0, y, 0.12, accent);
                for sign in [-1.0_f32, 1.0] {
                    pen.rect(3.2, 3.2, sign * (frame_w * 0.5 + 1.5), y, 0.125, steel);
                }
            }

            // 四个水接口、压力表、吊环和排污阀。
            let nozzle_r = (frame_h * 0.085).clamp(2.6, 6.0);
            for sx in [-1.0_f32, 1.0] {
                for sy in [-1.0_f32, 1.0] {
                    let x = sx * frame_w * 0.27;
                    let y = frame_y + sy * frame_h * 0.17;
                    pen.circle(nozzle_r, x, y, 0.14, steel);
                    pen.circle(nozzle_r * 0.56, x, y, 0.15, recess);
                }
            }
            pen.gauge(
                frame_w * 0.36,
                frame_y + frame_h * 0.38,
                0.15,
                nozzle_r * 0.8,
                steel,
                face,
                red,
            );
            pen.gauge(
                -frame_w * 0.36,
                frame_y + frame_h * 0.38,
                0.15,
                nozzle_r * 0.8,
                steel,
                face,
                red,
            );
            pen.ring(
                1.6,
                2.8,
                frame_w * 0.5 - 3.0,
                frame_y + frame_h * 0.5 + 3.0,
                0.13,
                steel,
            );
            pen.rect(1.4, 5.0, frame_w * 0.3, bottom + base_h + 2.5, 0.13, copper);
            pen.circle(1.6, frame_w * 0.3, bottom + base_h + 5.5, 0.14, red);
        }
        EquipmentKind::ControlCabinet => {
            let plinth_h = 4.0;
            let cap_h = 3.0;
            let body_w = (inner_width * 0.74).min(art_height * 0.56);
            let body_h = (art_height - plinth_h - cap_h - 11.0).max(12.0);
            let body_y = bottom + plinth_h + body_h * 0.5;
            let body_top = body_y + body_h * 0.5;

            // 底座、线缆管和柜体。
            pen.rect(
                body_w + 8.0,
                plinth_h,
                0.0,
                bottom + plinth_h * 0.5,
                0.07,
                shadow,
            );
            pen.rect(
                3.0,
                body_h + plinth_h,
                -body_w * 0.5 - 4.5,
                body_y - plinth_h * 0.5,
                0.075,
                steel,
            );
            pen.rounded(body_w, body_h, 3.0, 0.0, body_y, 0.08, recess);

            // 双开门：门板、拉手、铰链和散热百叶。
            let door_w = body_w * 0.5 - 3.0;
            for sign in [-1.0_f32, 1.0] {
                let door_x = sign * (door_w * 0.5 + 1.0);
                pen.rounded(door_w, body_h - 6.0, 2.0, door_x, body_y, 0.09, panel);
                pen.rect(
                    2.0,
                    body_h * 0.12,
                    sign * 4.0,
                    body_y - body_h * 0.05,
                    0.12,
                    steel,
                );
                for hy in [0.32, 0.0, -0.32] {
                    pen.rect(
                        2.0,
                        body_h * 0.06,
                        sign * (body_w * 0.5 - 1.0),
                        body_y + hy * body_h,
                        0.12,
                        steel,
                    );
                }
                for index in 0..3 {
                    pen.rect(
                        door_w * 0.56,
                        1.0,
                        door_x,
                        body_y - body_h * 0.42 + index as f32 * 3.0,
                        0.12,
                        accent,
                    );
                }
            }

            // 触摸屏：边框、屏幕和按键。
            pen.rounded(
                body_w * 0.56,
                body_h * 0.18,
                2.0,
                0.0,
                body_y + body_h * 0.3,
                0.13,
                recess,
            );
            pen.rect(
                body_w * 0.4,
                body_h * 0.1,
                0.0,
                body_y + body_h * 0.315,
                0.14,
                accent,
            );
            for index in 0..4 {
                pen.circle(
                    1.0,
                    (index as f32 - 1.5) * body_w * 0.1,
                    body_y + body_h * 0.245,
                    0.15,
                    steel,
                );
            }

            // 指示灯、急停、旋钮、警示牌和铭牌。
            let led_r = (body_h * 0.016).clamp(1.4, 2.6);
            for (index, color) in [green, amber, blue].into_iter().enumerate() {
                pen.led(
                    (index as f32 - 1.0) * body_w * 0.17,
                    body_y + body_h * 0.12,
                    0.15,
                    color,
                    led_r,
                );
            }
            pen.circle(
                led_r * 2.0,
                body_w * 0.3,
                body_y + body_h * 0.12,
                0.15,
                warning,
            );
            pen.circle(
                led_r * 1.25,
                body_w * 0.3,
                body_y + body_h * 0.12,
                0.16,
                red,
            );
            pen.circle(
                led_r * 1.4,
                -body_w * 0.3,
                body_y + body_h * 0.12,
                0.15,
                steel,
            );
            pen.rect(
                body_w * 0.14,
                body_h * 0.06,
                body_w * 0.2,
                body_y - body_h * 0.14,
                0.14,
                warning,
            );
            pen.rect(
                body_w * 0.16,
                body_h * 0.04,
                -body_w * 0.2,
                body_y - body_h * 0.14,
                0.14,
                steel,
            );

            // 顶盖、信号灯和桥架。
            let cap_top = body_top + cap_h;
            pen.rect(body_w + 6.0, cap_h, 0.0, body_top + cap_h * 0.5, 0.1, line);
            pen.rect(3.0, 3.0, body_w * 0.3, cap_top + 1.5, 0.1, steel);
            pen.led(body_w * 0.3, cap_top + 5.5, 0.12, amber, 2.4);
            pen.rect(
                body_w * 0.5,
                2.0,
                -body_w * 0.15,
                cap_top + 1.0,
                0.1,
                shadow,
            );
            for index in 0..3 {
                pen.circle(
                    1.4,
                    -body_w * 0.3 + index as f32 * body_w * 0.15,
                    cap_top + 3.2,
                    0.12,
                    accent,
                );
            }
        }
        EquipmentKind::SmokeDetector => {
            let housing = Color::srgb(0.74, 0.8, 0.81);
            let shade = Color::srgb(0.5, 0.58, 0.6);
            let radius = (art_height.min(inner_width) * 0.36).clamp(6.0, 40.0);
            let base_h = (art_height * 0.16).clamp(2.5, 8.0);
            let base_w = radius * 1.7;
            let plate_y = top - 1.5;
            let base_y = plate_y - 1.5 - base_h * 0.5;
            let center_y = plate_y - 3.0 - base_h - radius * 0.5;

            // 吊顶线、安装底座和探头外壳。
            pen.rect(inner_width * 0.86, 3.0, 0.0, plate_y, 0.07, line);
            pen.rect(base_w, base_h, 0.0, base_y, 0.08, shade);
            pen.rect(
                base_w * 0.3,
                1.0,
                0.0,
                base_y - base_h * 0.5 + 0.5,
                0.09,
                line,
            );
            pen.circle(radius + 1.5, 0.0, center_y, 0.1, shadow);
            pen.circle(radius, 0.0, center_y, 0.11, housing);

            // 迷宫腔、防护网和报警灯。
            pen.circle(radius * 0.62, 0.0, center_y, 0.115, recess);
            pen.ring(radius * 0.52, radius * 0.62, 0.0, center_y, 0.12, shade);
            for index in 0..4 {
                pen.rot(
                    radius * 1.04,
                    0.9,
                    0.0,
                    center_y,
                    0.13,
                    line,
                    index as f32 * quarter,
                );
            }
            pen.circle(radius * 0.16, 0.0, center_y, 0.14, steel);
            pen.led(
                radius * 0.62,
                center_y + radius * 0.56,
                0.15,
                red,
                (radius * 0.11).clamp(1.0, 2.2),
            );

            // 下方空间足够时补上上升的烟气。
            let free = (center_y - radius) - bottom;
            if free > 5.0 {
                let wisp_y = bottom + free * 0.45;
                for (dx, dy, wisp) in [
                    (-radius * 0.5, 0.0, radius * 0.16),
                    (0.0, free * 0.2, radius * 0.2),
                    (radius * 0.5, 0.0, radius * 0.14),
                ] {
                    pen.circle(
                        wisp,
                        dx,
                        wisp_y + dy,
                        0.09,
                        Color::srgba(0.82, 0.9, 0.9, 0.35),
                    );
                }
            }
        }
        EquipmentKind::ManualCallPoint => {
            let housing = Color::srgb(0.68, 0.17, 0.16);
            let housing_dark = Color::srgb(0.42, 0.1, 0.1);
            let unit = art_height.min(inner_width) * 0.9;
            let center = Vec2::new(0.0, art_center);
            let corner = (unit * 0.12).clamp(2.0, 7.0);
            let press_y = center.y - unit * 0.04;
            let press = unit * 0.27;

            // 壳体、面板和按压片。
            pen.rounded(
                unit + 4.0,
                unit + 4.0,
                corner + 2.0,
                0.0,
                center.y,
                0.05,
                shadow,
            );
            pen.rounded(unit, unit, corner, 0.0, center.y, 0.06, housing);
            pen.rounded(
                unit - 4.0,
                unit - 4.0,
                (corner - 1.0).max(0.0),
                0.0,
                center.y,
                0.07,
                housing_dark,
            );
            pen.ring(
                press,
                press + (unit * 0.07).max(1.2),
                0.0,
                press_y,
                0.09,
                face,
            );
            pen.circle(press, 0.0, press_y, 0.085, recess);
            pen.circle(press * 0.45, 0.0, press_y, 0.1, housing);

            // 标识条、报警灯和进线管。
            pen.rect(unit * 0.5, 1.0, 0.0, center.y + unit * 0.3, 0.1, face);
            pen.led(
                unit * 0.3,
                center.y + unit * 0.3,
                0.11,
                red,
                (unit * 0.045).clamp(1.0, 2.4),
            );
            let conduit_h = (top - (center.y + unit * 0.5)).max(0.0);
            if conduit_h > 1.0 {
                pen.rect(
                    (unit * 0.1).max(2.0),
                    conduit_h,
                    -unit * 0.25,
                    center.y + unit * 0.5 + conduit_h * 0.5,
                    0.055,
                    steel,
                );
            }
        }
        EquipmentKind::FireHydrant => {
            let housing = Color::srgb(0.62, 0.15, 0.14);
            let housing_dark = Color::srgb(0.36, 0.09, 0.09);
            let hose = Color::srgb(0.86, 0.32, 0.26);
            let cab_w = (inner_width * 0.74).min(art_height * 0.62);
            let cab_h = art_height * 0.92;
            let cab_y = bottom + cab_h * 0.5;
            let top_y = cab_y + cab_h * 0.5;
            let reel_r = (cab_w * 0.3).min(cab_h * 0.2).max(4.0);
            let reel_y = cab_y + cab_h * 0.14;
            let plate_y = cab_y - cab_h * 0.24;

            // 箱体与门框。
            pen.rect(cab_w + 8.0, 3.0, 0.0, bottom + 1.5, 0.06, shadow);
            pen.rounded(cab_w, cab_h, 4.0, 0.0, cab_y, 0.07, housing);
            pen.rounded(
                cab_w - 4.0,
                cab_h - 4.0,
                3.0,
                0.0,
                cab_y,
                0.08,
                housing_dark,
            );

            // 水带盘。
            pen.circle(reel_r + 3.0, 0.0, reel_y, 0.09, recess);
            pen.ring(reel_r * 0.45, reel_r, 0.0, reel_y, 0.1, hose);
            pen.circle(reel_r * 0.3, 0.0, reel_y, 0.11, steel);
            for index in 0..6 {
                let angle = index as f32 / 6.0 * tau;
                pen.circle(
                    0.9,
                    reel_r * 0.72 * angle.cos(),
                    reel_y + reel_r * 0.72 * angle.sin(),
                    0.105,
                    housing_dark,
                );
            }

            // 铭牌、门把手和铰链。
            pen.rect(
                cab_w * 0.46,
                cab_h * 0.12,
                -cab_w * 0.08,
                plate_y,
                0.1,
                face,
            );
            pen.rect(
                cab_w * 0.3,
                1.0,
                -cab_w * 0.08,
                plate_y + cab_h * 0.02,
                0.11,
                housing_dark,
            );
            pen.rect(
                cab_w * 0.2,
                1.0,
                -cab_w * 0.13,
                plate_y - cab_h * 0.025,
                0.11,
                housing_dark,
            );
            pen.rect(3.0, cab_h * 0.14, cab_w * 0.32, plate_y, 0.11, steel);
            for dy in [-0.36, 0.0, 0.36] {
                pen.circle(1.3, -cab_w * 0.5 + 2.0, cab_y + dy * cab_h, 0.12, steel);
            }

            // 顶部出水接口与警铃。
            let head = top - top_y;
            if head > 3.0 {
                pen.rect(
                    cab_w * 0.2,
                    head,
                    -cab_w * 0.22,
                    top_y + head * 0.5,
                    0.065,
                    steel,
                );
                pen.rect(cab_w * 0.26, 2.0, -cab_w * 0.22, top - 1.0, 0.07, steel);
                pen.circle(
                    (cab_w * 0.1).clamp(2.0, 6.0),
                    cab_w * 0.22,
                    top_y + head * 0.5,
                    0.07,
                    red,
                );
            }
        }
        EquipmentKind::Turnstile => {
            let glass = Color::srgba(0.3, 0.74, 0.95, 0.5);
            let cab_w = (inner_width * 0.26).clamp(8.0, 60.0);
            let cab_h = art_height * 0.78;
            let cab_y = bottom + cab_h * 0.5;
            let lane = (inner_width - cab_w * 2.0).max(4.0);
            let flap_w = (lane * 0.46).max(2.0);
            let flap_y = cab_y - cab_h * 0.04;

            // 地面线、两侧机箱、读卡窗、通行灯和扇门。
            pen.rect(inner_width, 1.2, 0.0, bottom + 0.6, 0.06, line);
            for sign in [-1.0_f32, 1.0] {
                let x = sign * (inner_width * 0.5 - cab_w * 0.5);
                pen.rounded(cab_w + 3.0, cab_h + 3.0, 3.0, x, cab_y - 1.0, 0.065, shadow);
                pen.rounded(cab_w, cab_h, 3.0, x, cab_y, 0.07, panel);
                pen.rounded(cab_w - 3.0, cab_h - 3.0, 2.0, x, cab_y, 0.075, recess);
                pen.rect(cab_w + 2.0, 3.0, x, cab_y + cab_h * 0.5 + 1.0, 0.09, steel);
                pen.rect(cab_w * 0.6, cab_h * 0.16, x, cab_y + cab_h * 0.3, 0.1, blue);
                pen.led(
                    x,
                    cab_y + cab_h * 0.02,
                    0.11,
                    green,
                    (cab_w * 0.1).clamp(1.0, 2.6),
                );
                pen.rect(cab_w * 0.5, 1.2, x, cab_y - cab_h * 0.28, 0.1, line);
                pen.rect(
                    flap_w,
                    cab_h * 0.46,
                    sign * (lane * 0.5 - flap_w * 0.5 + 0.5),
                    flap_y,
                    0.085,
                    glass,
                );
                pen.rect(
                    1.2,
                    cab_h * 0.46,
                    sign * (lane * 0.5 - flap_w + 0.6),
                    flap_y,
                    0.09,
                    accent,
                );
            }

            // 顶部空间足够时补上通行方向箭头。
            let head = top - (cab_y + cab_h * 0.5 + 3.0);
            if head > 6.0 {
                pen.chevron(
                    0.0,
                    top - head * 0.5,
                    0.12,
                    (head * 0.6).clamp(5.0, 10.0),
                    green,
                );
            }
        }
        EquipmentKind::AirCurtain => {
            draw_air_curtain(&mut pen, left, right, bottom, top, &theme, rotors);
        }
        EquipmentKind::PrecisionAc => {
            draw_precision_ac(&mut pen, left, right, bottom, top, &theme, rotors);
        }
        EquipmentKind::WaterTank => {
            draw_water_tank(&mut pen, left, right, bottom, top, &theme);
        }
        EquipmentKind::Transformer => {
            draw_transformer(&mut pen, left, right, bottom, top, &theme, rotors);
        }
    }

    spawn_text(
        pen.parent,
        font,
        label,
        label_size,
        Color::srgb(0.92, 0.97, 0.99),
        Anchor::CENTER,
        Vec2::new(0.0, label_center_y),
        0.3,
    );
}

fn draw_air_curtain(
    pen: &mut SymbolPen<'_, '_>,
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    theme: &SymbolTheme,
    rotors: &mut Vec<Entity>,
) {
    let width = (right - left).max(24.0);
    let art_height = (top - bottom).max(20.0);
    let center_x = (left + right) * 0.5;
    let body_width = (width - 4.0).max(18.0);
    let body_height = (art_height * 0.34).clamp(18.0, 50.0);
    let body_y = top - art_height * 0.36;
    let ceiling_y = top - 1.0;

    // 吊顶导轨、吊杆和减振挂件。
    pen.rect(width * 0.92, 1.6, center_x, ceiling_y, 0.06, theme.line);
    for offset in [-0.3_f32, 0.3] {
        let x = center_x + width * offset;
        let rod_top = ceiling_y - 2.0;
        let rod_bottom = body_y + body_height * 0.5 + 1.0;
        pen.rect(
            2.2,
            (rod_top - rod_bottom).max(2.0),
            x,
            (rod_top + rod_bottom) * 0.5,
            0.065,
            theme.steel,
        );
        pen.circle(1.9, x, rod_top - 1.0, 0.07, theme.steel);
        pen.rect(7.0, 2.0, x, rod_bottom, 0.075, theme.steel);
    }

    // 金属机壳、顶盖与正面面板。
    pen.rounded(
        body_width + 3.0,
        body_height + 3.0,
        5.0,
        center_x,
        body_y - 1.0,
        0.06,
        theme.shadow,
    );
    pen.rounded(
        body_width,
        body_height,
        5.0,
        center_x,
        body_y,
        0.07,
        theme.panel,
    );
    pen.rect(
        body_width - 6.0,
        2.2,
        center_x,
        body_y + body_height * 0.5 - 2.0,
        0.08,
        theme.steel,
    );
    pen.rounded(
        body_width - 10.0,
        body_height * 0.28,
        2.0,
        center_x,
        body_y + body_height * 0.15,
        0.08,
        theme.recess,
    );

    // 中央显示屏、状态灯与两侧贯流风轮。
    let display_width = (body_width * 0.2).clamp(18.0, 48.0);
    let display_height = (body_height * 0.12).clamp(3.5, 8.0);
    pen.rounded(
        display_width,
        display_height,
        1.5,
        center_x,
        body_y + body_height * 0.16,
        0.09,
        theme.shadow,
    );
    pen.rect(
        display_width * 0.72,
        display_height * 0.42,
        center_x,
        body_y + body_height * 0.16,
        0.1,
        theme.accent,
    );
    for (index, color) in [theme.green, theme.amber, theme.blue]
        .into_iter()
        .enumerate()
    {
        pen.circle(
            (body_height * 0.032).clamp(1.1, 2.1),
            center_x + (index as f32 - 1.0) * display_width * 0.22,
            body_y + body_height * 0.07,
            0.105,
            color,
        );
    }
    let fan_radius = (body_height * 0.22).clamp(4.2, 11.0);
    for sign in [-1.0_f32, 1.0] {
        let x = center_x + sign * body_width * 0.35;
        pen.ring(fan_radius, fan_radius + 2.7, x, body_y, 0.09, theme.family);
        pen.circle(fan_radius, x, body_y, 0.095, theme.shadow);
        pen.rotor(Vec2::new(x, body_y), fan_radius, rotors);
        pen.ring(
            fan_radius * 0.48,
            fan_radius * 0.48 + 0.8,
            x,
            body_y,
            0.235,
            theme.line,
        );
    }

    // 出风槽、导风栅格与青色风帘。
    let slot_y = body_y - body_height * 0.36;
    pen.rounded(
        body_width * 0.88,
        body_height * 0.13,
        2.0,
        center_x,
        slot_y,
        0.085,
        theme.shadow,
    );
    for index in 0..9 {
        pen.rect(
            (body_width * 0.045).max(1.2),
            body_height * 0.09,
            center_x + (index as f32 - 4.0) * body_width * 0.082,
            slot_y,
            0.095,
            theme.steel,
        );
    }
    pen.rect(
        body_width * 0.82,
        1.4,
        center_x,
        slot_y - body_height * 0.08,
        0.095,
        theme.accent,
    );

    // 向下的风帘流线和箭头。
    let flow_top = slot_y - body_height * 0.14;
    let flow_bottom = bottom + 2.0;
    let flow_height = flow_top - flow_bottom;
    if flow_height > 8.0 {
        for (column, offset) in [-0.28_f32, 0.0, 0.28].into_iter().enumerate() {
            let x = center_x + width * offset;
            for layer in 0..2 {
                let y = flow_top - flow_height * (0.24 + layer as f32 * 0.42);
                let stream = (flow_height * 0.2).clamp(4.0, 13.0);
                pen.rect(
                    1.3,
                    stream,
                    x,
                    y + 2.0,
                    0.09,
                    theme
                        .accent
                        .with_alpha(if layer == 0 { 0.75 } else { 0.45 }),
                );
                if layer == 1 || column == 1 {
                    pen.rot(
                        7.0,
                        1.1,
                        x - 2.4,
                        y - stream * 0.5 + 0.4,
                        0.1,
                        theme.accent,
                        -0.66,
                    );
                    pen.rot(
                        7.0,
                        1.1,
                        x + 2.4,
                        y - stream * 0.5 + 0.4,
                        0.1,
                        theme.accent,
                        0.66,
                    );
                }
            }
        }
    }
}

fn draw_precision_ac(
    pen: &mut SymbolPen<'_, '_>,
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    theme: &SymbolTheme,
    rotors: &mut Vec<Entity>,
) {
    let width = (right - left).max(32.0);
    let art_height = (top - bottom).max(36.0);
    let cab_width = (width * 0.43).clamp(28.0, 86.0);
    let cab_height = (art_height * 0.9).clamp(36.0, 178.0);
    let cab_x = left + cab_width * 0.5 + 1.0;
    let cab_y = bottom + cab_height * 0.5 + 1.0;
    let cab_top = cab_y + cab_height * 0.5;
    let cab_bottom = cab_y - cab_height * 0.5;

    // 底座、减振垫与立式机柜。
    pen.rect(
        cab_width + 8.0,
        3.4,
        cab_x,
        bottom + 1.7,
        0.065,
        theme.shadow,
    );
    for offset in [-0.32_f32, 0.32] {
        pen.rect(
            5.0,
            2.4,
            cab_x + cab_width * offset,
            bottom + 3.4,
            0.07,
            theme.steel,
        );
    }
    pen.rounded(
        cab_width + 3.0,
        cab_height + 3.0,
        4.5,
        cab_x,
        cab_y - 1.0,
        0.065,
        theme.shadow,
    );
    pen.rounded(cab_width, cab_height, 4.0, cab_x, cab_y, 0.075, theme.panel);
    pen.rounded(
        cab_width - 5.0,
        cab_height - 5.0,
        3.0,
        cab_x,
        cab_y,
        0.08,
        theme.recess,
    );
    pen.rounded(
        cab_width - 10.0,
        cab_height * 0.64,
        2.5,
        cab_x,
        cab_y - cab_height * 0.09,
        0.085,
        theme.panel,
    );

    // 顶部风机与保护网。
    let fan_radius = (cab_width * 0.22).clamp(4.2, 12.0);
    let fan_y = cab_top - cab_height * 0.16;
    pen.ring(
        fan_radius + 1.0,
        fan_radius + 3.6,
        cab_x,
        fan_y,
        0.095,
        theme.family,
    );
    pen.circle(fan_radius + 1.0, cab_x, fan_y, 0.1, theme.shadow);
    pen.rotor(Vec2::new(cab_x, fan_y), fan_radius, rotors);
    pen.ring(
        fan_radius * 0.46,
        fan_radius * 0.46 + 0.9,
        cab_x,
        fan_y,
        0.235,
        theme.line,
    );
    pen.rect(fan_radius * 2.0, 0.85, cab_x, fan_y, 0.236, theme.line);

    // 显示屏与三色状态灯。
    let screen_y = cab_top - cab_height * 0.34;
    pen.rounded(
        cab_width * 0.46,
        cab_height * 0.085,
        2.0,
        cab_x - cab_width * 0.1,
        screen_y,
        0.095,
        theme.shadow,
    );
    pen.rect(
        cab_width * 0.34,
        cab_height * 0.045,
        cab_x - cab_width * 0.1,
        screen_y,
        0.105,
        theme.accent,
    );
    for (index, color) in [theme.green, theme.blue, theme.amber]
        .into_iter()
        .enumerate()
    {
        pen.circle(
            (cab_width * 0.025).clamp(1.1, 2.2),
            cab_x + cab_width * (0.16 + index as f32 * 0.075),
            screen_y,
            0.11,
            color,
        );
    }

    // 下回风格栅与门把手。
    let louver_height = cab_height * 0.25;
    let louver_y = cab_bottom + cab_height * 0.18;
    pen.rounded(
        cab_width * 0.66,
        louver_height,
        2.0,
        cab_x,
        louver_y,
        0.095,
        theme.shadow,
    );
    for index in 0..8 {
        pen.rounded(
            cab_width * 0.58,
            1.25,
            0.6,
            cab_x,
            louver_y - louver_height * 0.37 + index as f32 * louver_height * 0.105,
            0.105,
            theme.steel,
        );
    }
    pen.rounded(
        3.0,
        cab_height * 0.18,
        1.5,
        cab_x + cab_width * 0.32,
        cab_y - cab_height * 0.03,
        0.11,
        theme.steel,
    );

    // 右侧冷媒管、冷凝水管、压力表与实时负载条。
    let pipe_x = right - 6.0;
    let pipe_start = cab_x + cab_width * 0.42;
    for (index, color) in [theme.water, theme.copper].into_iter().enumerate() {
        let pipe_y = cab_y + cab_height * (0.24 - index as f32 * 0.1);
        let drop_y = bottom + art_height * (0.28 - index as f32 * 0.1);
        pen.line(
            Vec2::new(pipe_start, pipe_y),
            Vec2::new(pipe_x, pipe_y),
            3.4,
            0.085,
            theme.shadow,
        );
        pen.line(
            Vec2::new(pipe_start, pipe_y),
            Vec2::new(pipe_x, pipe_y),
            1.5,
            0.09,
            color,
        );
        pen.line(
            Vec2::new(pipe_x, pipe_y),
            Vec2::new(pipe_x, drop_y),
            3.4,
            0.085,
            theme.shadow,
        );
        pen.line(
            Vec2::new(pipe_x, pipe_y),
            Vec2::new(pipe_x, drop_y),
            1.5,
            0.09,
            color,
        );
        pen.circle(2.0, pipe_x, pipe_y, 0.1, theme.steel);
    }

    let side_x = left + cab_width + (width - cab_width) * 0.46;
    let side_width = (right - side_x - 8.0).max(12.0);
    pen.gauge(
        side_x + side_width * 0.48,
        cab_y + cab_height * 0.11,
        0.14,
        (side_width * 0.24).clamp(3.0, 9.0),
        theme.steel,
        theme.face,
        theme.red,
    );
    for (index, (fraction, color)) in [
        (0.82_f32, theme.accent),
        (0.58, theme.blue),
        (0.34, theme.water),
    ]
    .into_iter()
    .enumerate()
    {
        let y = cab_y - cab_height * (0.12 + index as f32 * 0.09);
        pen.rounded(
            side_width,
            4.5,
            2.0,
            side_x + side_width * 0.5,
            y,
            0.1,
            theme.shadow,
        );
        pen.rounded(
            (side_width * fraction).max(2.0),
            2.6,
            1.2,
            side_x + side_width * fraction * 0.5,
            y,
            0.11,
            color,
        );
    }
    pen.ring(
        (side_width * 0.14).clamp(2.2, 4.5),
        (side_width * 0.2).clamp(2.8, 5.5),
        side_x + side_width * 0.5,
        cab_bottom + cab_height * 0.12,
        0.105,
        theme.accent,
    );
    for angle in [
        0.0_f32,
        std::f32::consts::FRAC_PI_3,
        std::f32::consts::TAU / 3.0,
    ] {
        let radius = (side_width * 0.11).clamp(1.8, 3.6);
        pen.rot(
            radius * 2.0,
            0.9,
            side_x + side_width * 0.5,
            cab_bottom + cab_height * 0.12,
            0.11,
            theme.blue,
            angle,
        );
    }
}

fn draw_water_tank(
    pen: &mut SymbolPen<'_, '_>,
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    theme: &SymbolTheme,
) {
    let width = (right - left).max(40.0);
    let art_height = (top - bottom).max(32.0);
    let center_x = (left + right) * 0.5;
    let tank_width = (width * 0.84).max(36.0);
    let tank_height = (art_height * 0.54).clamp(22.0, 92.0);
    let tank_radius = tank_height * 0.48;
    let tank_y = bottom + art_height * 0.55;
    let tank_top = tank_y + tank_height * 0.5;
    let shell = Color::srgb(0.19, 0.34, 0.43);
    let shell_light = Color::srgb(0.3, 0.48, 0.57);

    // 地脚、鞍座与撬装底梁。
    pen.rect(
        tank_width + 10.0,
        3.4,
        center_x,
        bottom + 1.7,
        0.065,
        theme.shadow,
    );
    pen.rect(
        tank_width + 4.0,
        1.3,
        center_x,
        bottom + 3.4,
        0.07,
        theme.line,
    );
    for offset in [-0.27_f32, 0.27] {
        let x = center_x + tank_width * offset;
        pen.rounded(
            (tank_width * 0.055).clamp(5.0, 12.0),
            art_height * 0.24,
            2.0,
            x,
            bottom + 3.0 + art_height * 0.12,
            0.07,
            theme.panel,
        );
        pen.rect(2.0, 1.2, x, bottom + 4.0, 0.075, theme.steel);
    }

    // 卧式筒体、高光、封头与三道加强箍。
    pen.rounded(
        tank_width + 3.0,
        tank_height + 3.0,
        tank_radius,
        center_x,
        tank_y - 1.0,
        0.07,
        theme.shadow,
    );
    pen.rounded(
        tank_width,
        tank_height,
        tank_radius,
        center_x,
        tank_y,
        0.08,
        theme.panel,
    );
    pen.rounded(
        tank_width - 5.0,
        tank_height - 5.0,
        (tank_radius - 2.0).max(4.0),
        center_x,
        tank_y,
        0.085,
        shell,
    );
    pen.rounded(
        tank_width * 0.74,
        (tank_height * 0.08).clamp(2.5, 6.0),
        1.8,
        center_x,
        tank_y + tank_height * 0.31,
        0.09,
        shell_light,
    );
    for offset in [-0.27_f32, 0.0, 0.27] {
        let x = center_x + tank_width * offset;
        pen.rounded(
            (tank_width * 0.016).clamp(2.0, 4.0),
            tank_height - 4.0,
            1.4,
            x,
            tank_y,
            0.095,
            theme.steel,
        );
        pen.rect(
            (tank_width * 0.008).max(1.0),
            tank_height - 5.0,
            x,
            tank_y,
            0.1,
            theme.line,
        );
    }
    for sign in [-1.0_f32, 1.0] {
        pen.rounded(
            (tank_width * 0.035).clamp(3.0, 7.0),
            tank_height * 0.72,
            2.0,
            center_x + sign * tank_width * 0.455,
            tank_y,
            0.095,
            theme.steel,
        );
        pen.circle(
            (tank_height * 0.09).clamp(3.0, 8.0),
            center_x + sign * tank_width * 0.5,
            tank_y,
            0.105,
            theme.steel,
        );
        pen.circle(
            (tank_height * 0.05).clamp(1.8, 4.8),
            center_x + sign * tank_width * 0.5,
            tank_y,
            0.11,
            theme.recess,
        );
    }

    // 顶部人孔、螺栓与通气帽。
    let hatch_width = (tank_width * 0.18).clamp(15.0, 40.0);
    pen.rounded(
        hatch_width,
        4.4,
        2.0,
        center_x + tank_width * 0.07,
        tank_top + 2.2,
        0.1,
        theme.steel,
    );
    for offset in [-0.34_f32, 0.0, 0.34] {
        pen.circle(
            1.2,
            center_x + tank_width * 0.07 + hatch_width * offset,
            tank_top + 2.2,
            0.11,
            theme.accent,
        );
    }
    let vent_x = center_x - tank_width * 0.26;
    let vent_h = (top - tank_top - 3.0).max(0.0);
    if vent_h > 4.0 {
        pen.rect(
            3.4,
            vent_h,
            vent_x,
            tank_top + vent_h * 0.5,
            0.09,
            theme.steel,
        );
        pen.rounded(10.0, 2.4, 1.2, vent_x, top - 1.5, 0.1, theme.accent);
    }

    // 前面液位计：深色槽、蓝色液柱和刻度。
    let gauge_x = center_x - tank_width * 0.35;
    let gauge_h = tank_height * 0.54;
    pen.rounded(7.0, gauge_h, 3.0, gauge_x, tank_y, 0.105, theme.shadow);
    pen.rounded(
        4.2,
        gauge_h * 0.66,
        2.0,
        gauge_x,
        tank_y - gauge_h * 0.14,
        0.11,
        theme.water,
    );
    pen.rect(
        1.3,
        gauge_h * 0.26,
        gauge_x - 1.1,
        tank_y + gauge_h * 0.28,
        0.115,
        theme.glass,
    );
    for index in 0..4 {
        pen.rect(
            3.4,
            0.9,
            gauge_x + 5.8,
            tank_y - gauge_h * 0.32 + index as f32 * gauge_h * 0.21,
            0.11,
            theme.steel,
        );
    }

    // 正面铭牌与底部排污阀。
    pen.rounded(
        tank_width * 0.19,
        tank_height * 0.13,
        1.5,
        center_x + tank_width * 0.2,
        tank_y + tank_height * 0.08,
        0.11,
        theme.recess,
    );
    for index in 0..2 {
        pen.rect(
            tank_width * (0.1 - index as f32 * 0.025),
            1.0,
            center_x + tank_width * 0.2,
            tank_y + tank_height * (0.11 - index as f32 * 0.04),
            0.115,
            if index == 0 { theme.face } else { theme.accent },
        );
    }
    pen.rect(
        3.0,
        5.0,
        center_x,
        tank_y - tank_height * 0.5 - 2.5,
        0.09,
        theme.copper,
    );
    pen.circle(
        2.6,
        center_x,
        tank_y - tank_height * 0.5 - 5.0,
        0.11,
        theme.warning,
    );
    pen.circle(
        1.2,
        center_x,
        tank_y - tank_height * 0.5 - 5.0,
        0.12,
        theme.recess,
    );
}

fn draw_transformer(
    pen: &mut SymbolPen<'_, '_>,
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    theme: &SymbolTheme,
    rotors: &mut Vec<Entity>,
) {
    let width = (right - left).max(42.0);
    let art_height = (top - bottom).max(40.0);
    let center_x = (left + right) * 0.5;
    let frame_width = (width * 0.84).max(38.0);
    let frame_height = (art_height * 0.68).max(32.0);
    let frame_y = bottom + 5.0 + frame_height * 0.5;
    let frame_top = frame_y + frame_height * 0.5;

    // 底座、吊装梁和三相铁芯外框。
    pen.rect(
        frame_width + 8.0,
        3.8,
        center_x,
        bottom + 1.9,
        0.065,
        theme.shadow,
    );
    pen.rounded(
        frame_width + 3.0,
        frame_height + 3.0,
        4.0,
        center_x,
        frame_y,
        0.07,
        theme.shadow,
    );
    pen.rounded(
        frame_width,
        frame_height,
        3.0,
        center_x,
        frame_y,
        0.075,
        theme.recess,
    );

    // 四角拉杆、夹件与上下铁轭。
    for sign_x in [-1.0_f32, 1.0] {
        let x = center_x + sign_x * frame_width * 0.455;
        pen.rounded(3.6, frame_height - 4.0, 1.6, x, frame_y, 0.09, theme.steel);
        for sign_y in [-1.0_f32, 0.0, 1.0] {
            pen.circle(
                1.7,
                x,
                frame_y + sign_y * frame_height * 0.39,
                0.105,
                theme.accent,
            );
        }
    }
    for y in [frame_y - frame_height * 0.39, frame_y + frame_height * 0.39] {
        pen.rounded(
            frame_width * 0.86,
            frame_height * 0.085,
            2.0,
            center_x,
            y,
            0.095,
            theme.steel,
        );
        pen.rect(
            frame_width * 0.72,
            1.0,
            center_x,
            y + 1.1,
            0.1,
            theme.recess,
        );
    }

    // 三相绕组：外绝缘筒、内铁芯和铜色层间散热环。
    let spacing = frame_width * 0.265;
    let coil_width = frame_width * 0.2;
    let coil_height = frame_height * 0.6;
    for phase in [-1.0_f32, 0.0, 1.0] {
        let x = center_x + phase * spacing;
        pen.rounded(
            coil_width + 2.0,
            coil_height + 2.0,
            coil_width * 0.24,
            x,
            frame_y,
            0.09,
            theme.shadow,
        );
        pen.rounded(
            coil_width,
            coil_height,
            coil_width * 0.22,
            x,
            frame_y,
            0.1,
            theme.panel,
        );
        pen.rounded(
            coil_width * 0.56,
            coil_height * 0.86,
            coil_width * 0.14,
            x,
            frame_y,
            0.105,
            theme.recess,
        );
        for ring in 0..5 {
            let y = frame_y - coil_height * 0.32 + ring as f32 * coil_height * 0.16;
            pen.rounded(coil_width * 0.72, 2.0, 1.0, x, y, 0.11, theme.copper);
        }
        pen.rounded(
            1.8,
            coil_height * 0.7,
            0.9,
            x,
            frame_y,
            0.115,
            Color::srgb(0.48, 0.7, 0.82),
        );
    }

    // 顶部高压绝缘子、瓷盘与铜排。
    let insulator_base = frame_top + 2.0;
    let insulator_height = (top - insulator_base - 2.0).max(7.0);
    for phase in [-1.0_f32, 0.0, 1.0] {
        let x = center_x + phase * spacing;
        pen.rounded(
            4.4,
            insulator_height * 0.56,
            1.5,
            x,
            insulator_base + insulator_height * 0.28,
            0.11,
            theme.steel,
        );
        for disc in 0..2 {
            pen.rounded(
                8.0 - disc as f32 * 1.1,
                (insulator_height * 0.11).clamp(1.8, 3.4),
                1.3,
                x,
                insulator_base + insulator_height * (0.31 + disc as f32 * 0.25),
                0.12,
                theme.ceramic,
            );
        }
        pen.rect(
            1.8,
            insulator_height * 0.24,
            x,
            top - insulator_height * 0.12 - 1.0,
            0.125,
            theme.copper,
        );
        pen.circle(1.8, x, top - 1.0, 0.13, theme.copper);
    }

    // 正面双冷却风机与防护环。
    let fan_radius = (frame_width * 0.075).clamp(4.5, 11.0);
    let fan_y = frame_y - frame_height * 0.25;
    for sign in [-1.0_f32, 1.0] {
        let x = center_x + sign * frame_width * 0.24;
        pen.ring(fan_radius, fan_radius + 2.6, x, fan_y, 0.12, theme.family);
        pen.circle(fan_radius, x, fan_y, 0.125, theme.shadow);
        pen.rotor(Vec2::new(x, fan_y), fan_radius, rotors);
        pen.ring(
            fan_radius * 0.46,
            fan_radius * 0.46 + 0.8,
            x,
            fan_y,
            0.235,
            theme.line,
        );
    }

    // 底部警示条、状态灯与母排。
    let stripe_y = frame_y - frame_height * 0.335;
    let stripe_width = frame_width * 0.28;
    let stripe_height = (frame_height * 0.055).clamp(2.8, 6.0);
    pen.rounded(
        stripe_width,
        stripe_height,
        1.2,
        center_x,
        stripe_y,
        0.12,
        theme.warning,
    );
    for index in 0..3 {
        pen.rot(
            stripe_height * 0.9,
            1.3,
            center_x - stripe_width * 0.28 + index as f32 * stripe_width * 0.28,
            stripe_y,
            0.125,
            theme.shadow,
            0.55,
        );
    }
    for (index, color) in [theme.green, theme.amber, theme.red]
        .into_iter()
        .enumerate()
    {
        pen.led(
            center_x + frame_width * 0.37,
            frame_y + frame_height * (0.28 - index as f32 * 0.07),
            0.12,
            color,
            (frame_width * 0.009).clamp(1.0, 1.9),
        );
    }
    for phase in [-1.0_f32, 0.0, 1.0] {
        pen.rounded(
            frame_width * 0.065,
            3.2,
            1.2,
            center_x + phase * spacing,
            bottom + 5.0,
            0.12,
            theme.copper,
        );
    }
}

pub fn apply_gauge_progress(
    camera: &mut Query<&mut Transform>,
    gauge: &GaugeVisual,
    progress: f32,
) {
    if let Ok(mut transform) = camera.get_mut(gauge.entity) {
        let progress = progress.clamp(0.0, 1.0);
        match gauge.direction {
            BarDirection::Horizontal => {
                transform.scale.x = progress.max(0.001);
                transform.translation.x =
                    -gauge.base_size.x * 0.5 + gauge.base_size.x * transform.scale.x * 0.5;
            }
            BarDirection::Vertical => {
                transform.scale.y = progress.max(0.001);
                transform.translation.y =
                    -gauge.base_size.y * 0.5 + gauge.base_size.y * transform.scale.y * 0.5;
            }
        }
    }
}

pub fn apply_color_patch(
    materials: &mut Assets<ColorMaterial>,
    handles: &[Handle<ColorMaterial>],
    color: &HexColor,
) {
    let color = hex_color(color);
    for handle in handles {
        if let Some(mut material) = materials.get_mut(handle) {
            material.color = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hmi_core::{HexColor, Rect, Widget2D};

    fn panel_node(id: &str, x: f32) -> UiNode {
        UiNode {
            id: id.to_string(),
            name: id.to_string(),
            rect: Rect {
                x,
                y: 0.0,
                width: 120.0,
                height: 40.0,
            },
            rotation_deg: 0.0,
            z: 0,
            visible: true,
            locked: false,
            widget: Widget2D::Panel {
                fill: HexColor("#102030".to_string()),
                stroke: HexColor("#40d0ff".to_string()),
                stroke_width: 2.0,
            },
            bindings: Vec::new(),
        }
    }

    fn equipment_node(id: &str, equipment: EquipmentKind) -> UiNode {
        UiNode {
            id: id.to_string(),
            name: id.to_string(),
            rect: Rect {
                x: 0.0,
                y: 0.0,
                width: 220.0,
                height: 180.0,
            },
            rotation_deg: 0.0,
            z: 0,
            visible: true,
            locked: false,
            widget: Widget2D::EquipmentSymbol {
                equipment,
                label: id.to_string(),
            },
            bindings: Vec::new(),
        }
    }

    #[test]
    fn patch_two_d_screen_rebuilds_only_changed_nodes() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<ColorMaterial>::default();
        let font = HmiFont(None);
        let mut index = TwoDVisualIndex::default();

        let first = vec![
            panel_node("a", 0.0),
            panel_node("b", 200.0),
            panel_node("c", 400.0),
        ];
        let created = {
            let mut commands = world.commands();
            patch_two_d_screen(
                &mut commands,
                &mut meshes,
                &mut materials,
                &font,
                &[],
                &first,
                &mut index,
            )
        };
        world.flush();
        assert_eq!(created, 3);
        assert_eq!(index.nodes.len(), 3);
        let root_a = index.nodes["a"].root;
        let root_b = index.nodes["b"].root;
        let root_c = index.nodes["c"].root;
        let entities_after_first = world.entities().count_spawned();

        // b 位移、c 删除、d 新增，a 保持不变。
        let next = vec![
            panel_node("a", 0.0),
            panel_node("b", 260.0),
            panel_node("d", 600.0),
        ];
        let changed = {
            let mut commands = world.commands();
            patch_two_d_screen(
                &mut commands,
                &mut meshes,
                &mut materials,
                &font,
                &first,
                &next,
                &mut index,
            )
        };
        world.flush();

        assert_eq!(changed, 3, "b 重建、c 删除、d 新增");
        assert_eq!(index.nodes.len(), 3);
        assert_eq!(index.nodes["a"].root, root_a, "未变化节点必须复用原实体");
        assert_ne!(index.nodes["b"].root, root_b, "变化节点必须重建");
        assert!(index.nodes.contains_key("d"));
        assert!(!index.nodes.contains_key("c"));
        assert!(world.get_entity(root_b).is_err(), "旧 b 实体必须 despawn");
        assert!(world.get_entity(root_c).is_err(), "被删除节点必须 despawn");
        assert_eq!(
            world.entities().count_spawned(),
            entities_after_first,
            "重建与删除必须连同子实体一起清理，不能残留"
        );
    }

    #[test]
    fn patch_two_d_screen_is_noop_without_changes() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<ColorMaterial>::default();
        let font = HmiFont(None);
        let mut index = TwoDVisualIndex::default();
        let nodes = vec![panel_node("a", 0.0), panel_node("b", 200.0)];

        {
            let mut commands = world.commands();
            patch_two_d_screen(
                &mut commands,
                &mut meshes,
                &mut materials,
                &font,
                &[],
                &nodes,
                &mut index,
            );
        }
        world.flush();
        let root_a = index.nodes["a"].root;

        let changed = {
            let mut commands = world.commands();
            patch_two_d_screen(
                &mut commands,
                &mut meshes,
                &mut materials,
                &font,
                &nodes,
                &nodes,
                &mut index,
            )
        };
        world.flush();

        assert_eq!(changed, 0);
        assert_eq!(index.nodes["a"].root, root_a);
    }

    #[test]
    fn extended_equipment_symbols_spawn_detailed_geometry() {
        let mut world = World::new();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<ColorMaterial>::default();
        let font = HmiFont(None);
        let nodes = [
            equipment_node("AC-01", EquipmentKind::AirCurtain),
            equipment_node("PAC-01", EquipmentKind::PrecisionAc),
            equipment_node("WT-01", EquipmentKind::WaterTank),
            equipment_node("TR-01", EquipmentKind::Transformer),
        ];
        let mut visuals = Vec::new();
        {
            let mut commands = world.commands();
            for node in &nodes {
                visuals.push(spawn_node(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &font,
                    node,
                ));
            }
        }
        world.flush();

        assert_eq!(visuals[0].rotors.len(), 2);
        assert_eq!(visuals[1].rotors.len(), 1);
        assert!(visuals[2].rotors.is_empty());
        assert_eq!(visuals[3].rotors.len(), 2);
        assert!(
            world.entities().count_spawned() > 180,
            "new 2D equipment should use layered vector details"
        );
    }
}
