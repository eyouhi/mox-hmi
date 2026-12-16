use super::assets::{
    glass_material, glow_material, hex_color, matte_material, metal_material, standard_material,
};
use super::input;
use super::two_d::{HmiRotor, HmiScreenContent, HmiSpin, RotorAxis};
use ahu::spawn_ahu;
use bevy::picking::mesh_picking::ray_cast::{MeshRayCast, MeshRayCastSettings, RayCastVisibility};
use bevy::picking::prelude::*;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::world_serialization::prelude::{WorldAsset, WorldAssetRoot};
use equipment::{spawn_chiller, spawn_control_cabinet, spawn_cooling_tower, spawn_heat_exchanger};
use fan::spawn_fan;
use fire_afc::{
    spawn_fire_hydrant, spawn_manual_call_point, spawn_smoke_detector, spawn_turnstile,
};
pub use glb::settle_glb;
use glb::spawn_glb;
use hmi_core::{DeviceModel, DeviceNode, HexColor, Screen};
use piping::{spawn_duct_3d, spawn_pipe_3d, spawn_valve};
use pump::spawn_pump;
use room::spawn_room;
use std::collections::{HashMap, HashSet};
use utility::{spawn_air_curtain, spawn_precision_ac, spawn_transformer, spawn_water_tank};

pub(crate) const THREE_D_ROOM_SIZE: f32 = 32.0;

#[derive(Component, Debug, Clone)]
pub struct HmiPickable {
    pub node_id: String,
}

#[derive(Component, Debug, Clone)]
pub struct DeviceLabel3D {
    pub node_id: String,
    pub title: String,
    pub value: String,
    pub offset: Vec3,
}

#[derive(Component)]
pub struct HmiGlbPending {
    pub path: String,
    pub handle: Handle<WorldAsset>,
    pub placeholder: Entity,
    /// 内置精细模型的设备快照；用户自定义 GLB 为 `None`。
    pub device: Option<glb::PendingDevice>,
}

#[derive(Component)]
pub struct SelectionRing;

#[derive(Component)]
pub struct HmiProgressTarget {
    pub base_rotation: Quat,
}

#[derive(Resource, Default)]
pub struct ThreeDPointerState {
    press_position: Option<Vec2>,
}

#[derive(Resource, Default)]
pub struct HoveredThreeD(pub Option<String>);

#[derive(Debug, Clone)]
pub struct DeviceVisual {
    pub root: Entity,
    pub materials: Vec<Handle<StandardMaterial>>,
    pub progress: Option<Entity>,
    pub rotors: Vec<Entity>,
    pub selection_ring: Entity,
}

struct PipeSpec<'a> {
    length: f32,
    diameter: f32,
    color: &'a HexColor,
}

#[derive(Resource, Default)]
pub struct ThreeDVisualIndex {
    pub nodes: HashMap<String, DeviceVisual>,
}

pub fn spawn_three_d_screen(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    screen: &Screen,
    index: &mut ThreeDVisualIndex,
) {
    let Screen::ThreeD { nodes, .. } = screen else {
        return;
    };
    spawn_room(commands, meshes, materials);
    for node in nodes {
        if let Some(visual) = spawn_device(commands, meshes, materials, asset_server, node) {
            index.nodes.insert(node.id.clone(), visual);
        }
    }
}

mod ahu;
mod equipment;
mod fan;
mod fire_afc;
mod glb;
mod kit;
mod piping;
mod pump;
mod room;
mod utility;

/// 增量同步 3D 机房画面：房间与未变化的设备保持不动，只重建新增或内容变化的设备。
///
/// 返回被重建或删除的设备数，`0` 表示画面内容没有变化。选择环是独立于设备根节点
/// 的顶层实体，删除时需要单独 despawn。
pub fn patch_three_d_screen(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    previous: &[DeviceNode],
    next: &[DeviceNode],
    index: &mut ThreeDVisualIndex,
) -> usize {
    let previous_by_id: HashMap<&str, &DeviceNode> = previous
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let next_ids: HashSet<&str> = next.iter().map(|node| node.id.as_str()).collect();
    let mut changed = 0;

    for node in previous {
        if !next_ids.contains(node.id.as_str())
            && let Some(visual) = index.nodes.remove(&node.id)
        {
            despawn_device(commands, &visual);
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
            despawn_device(commands, &visual);
        }
        if let Some(visual) = spawn_device(commands, meshes, materials, asset_server, node) {
            index.nodes.insert(node.id.clone(), visual);
        }
        changed += 1;
    }
    changed
}

fn despawn_device(commands: &mut Commands, visual: &DeviceVisual) {
    commands.entity(visual.root).despawn();
    if visual.selection_ring != Entity::PLACEHOLDER {
        commands.entity(visual.selection_ring).despawn();
    }
}

pub(crate) fn spawn_device(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    node: &DeviceNode,
) -> Option<DeviceVisual> {
    let rotation = Quat::from_euler(
        EulerRot::XYZ,
        node.rotation_deg[0].to_radians(),
        node.rotation_deg[1].to_radians(),
        node.rotation_deg[2].to_radians(),
    );
    let root = commands
        .spawn((
            HmiScreenContent,
            Transform::from_translation(Vec3::from_array(node.position))
                .with_rotation(rotation)
                .with_scale(Vec3::from_array(node.scale)),
            if node.visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        ))
        .id();
    commands.entity(root).insert(DeviceLabel3D {
        node_id: node.id.clone(),
        title: node.label.clone().unwrap_or_else(|| node.name.clone()),
        value: String::new(),
        offset: Vec3::new(0.0, label_height(&node.model) + 0.45, 0.0),
    });

    let mut visual = DeviceVisual {
        root,
        materials: Vec::new(),
        progress: None,
        rotors: Vec::new(),
        selection_ring: Entity::PLACEHOLDER,
    };

    let builtin = glb::builtin_glb_path(&node.model);
    commands.entity(root).with_children(|parent| {
        if let Some(path) = builtin {
            glb::spawn_builtin_glb(parent, meshes, materials, asset_server, node, root, path);
        } else {
            spawn_procedural_parts(parent, meshes, materials, asset_server, node, &mut visual);
        }
    });

    let ring_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 1.0, 0.91),
        emissive: LinearRgba::rgb(0.08, 0.95, 0.82),
        unlit: true,
        ..default()
    });
    let (_, half) = super::three_d_edit::device_local_bounds(&node.model);
    let ring_radius = (half.x.max(half.z) * 0.82).clamp(0.35, 2.6);
    let ring = commands
        .spawn((
            HmiScreenContent,
            Mesh3d(meshes.add(Torus::new(ring_radius, ring_radius + 0.065))),
            MeshMaterial3d(ring_material),
            Transform::from_xyz(node.position[0], 0.025, node.position[2]),
            Visibility::Hidden,
            SelectionRing,
            HmiPickable {
                node_id: node.id.clone(),
            },
            Pickable::IGNORE,
        ))
        .id();
    visual.selection_ring = ring;
    Some(visual)
}

/// 程序化模型：内置精细模型加载失败时的回退，也是用户自定义 GLB 的入口。
pub(super) fn spawn_procedural_parts(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    node: &DeviceNode,
    visual: &mut DeviceVisual,
) {
    match &node.model {
        DeviceModel::Ahu { size, color } => {
            spawn_ahu(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::Fan { size, color } => {
            spawn_fan(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::Pump { size, color } => {
            spawn_pump(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::Duct {
            length,
            diameter,
            color,
        } => spawn_duct_3d(
            parent,
            meshes,
            materials,
            node,
            PipeSpec {
                length: *length,
                diameter: *diameter,
                color,
            },
            visual,
        ),
        DeviceModel::Pipe {
            length,
            diameter,
            color,
        } => spawn_pipe_3d(
            parent,
            meshes,
            materials,
            node,
            PipeSpec {
                length: *length,
                diameter: *diameter,
                color,
            },
            visual,
        ),
        DeviceModel::Valve { size, color } => {
            spawn_valve(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::Chiller { size, color } => {
            spawn_chiller(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::CoolingTower { size, color } => {
            spawn_cooling_tower(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::HeatExchanger { size, color } => {
            spawn_heat_exchanger(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::ControlCabinet { size, color } => {
            spawn_control_cabinet(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::SmokeDetector { size, color } => {
            spawn_smoke_detector(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::ManualCallPoint { size, color } => {
            spawn_manual_call_point(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::FireHydrant { size, color } => {
            spawn_fire_hydrant(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::Turnstile { size, color } => {
            spawn_turnstile(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::AirCurtain { size, color } => {
            spawn_air_curtain(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::PrecisionAc { size, color } => {
            spawn_precision_ac(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::WaterTank { size, color } => {
            spawn_water_tank(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::Transformer { size, color } => {
            spawn_transformer(parent, meshes, materials, node, *size, color, visual)
        }
        DeviceModel::Glb { path } => spawn_glb(parent, meshes, materials, asset_server, node, path),
    }
}

fn label_height(model: &DeviceModel) -> f32 {
    match model {
        DeviceModel::Ahu { size, .. }
        | DeviceModel::Fan { size, .. }
        | DeviceModel::Pump { size, .. }
        | DeviceModel::Chiller { size, .. }
        | DeviceModel::CoolingTower { size, .. }
        | DeviceModel::HeatExchanger { size, .. }
        | DeviceModel::ControlCabinet { size, .. }
        | DeviceModel::FireHydrant { size, .. }
        | DeviceModel::Turnstile { size, .. }
        | DeviceModel::AirCurtain { size, .. }
        | DeviceModel::PrecisionAc { size, .. }
        | DeviceModel::WaterTank { size, .. }
        | DeviceModel::Transformer { size, .. } => size[1],
        DeviceModel::Duct { diameter, .. } | DeviceModel::Pipe { diameter, .. } => *diameter,
        DeviceModel::Valve { size, .. }
        | DeviceModel::SmokeDetector { size, .. }
        | DeviceModel::ManualCallPoint { size, .. } => *size,
        DeviceModel::Glb { .. } => 2.0,
    }
}

fn spawn_part(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    mesh: impl Into<Mesh>,
    material: Handle<StandardMaterial>,
    node_id: &str,
    transform: Transform,
    material_list: &mut Vec<Handle<StandardMaterial>>,
) -> Entity {
    material_list.push(material.clone());
    parent
        .spawn((
            Mesh3d(meshes.add(mesh.into())),
            MeshMaterial3d(material),
            transform,
            HmiPickable {
                node_id: node_id.to_string(),
            },
        ))
        .id()
}

#[allow(clippy::too_many_arguments)]
pub fn pick_three_d(
    cached: Res<super::plugin::CachedProject>,
    cameras: Res<super::plugin::HmiCameras>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    pickables: Query<&HmiPickable>,
    mut ray_cast: MeshRayCast,
    mut pointer_state: ResMut<ThreeDPointerState>,
    mut hovered: ResMut<HoveredThreeD>,
) {
    if !cached.is_three_d() {
        pointer_state.press_position = None;
        hovered.0 = None;
        return;
    }
    let Ok(window) = window_query.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        hovered.0 = None;
        return;
    };
    let pointer_on_canvas = input::pointer_over_canvas(cursor);
    let hovered_node = if pointer_on_canvas {
        let Ok((camera, camera_transform)) = camera_query.get(cameras.three_d) else {
            hovered.0 = None;
            return;
        };
        let Ok(ray) = camera.viewport_to_world(camera_transform, cursor) else {
            hovered.0 = None;
            return;
        };
        let settings = MeshRayCastSettings {
            visibility: RayCastVisibility::VisibleInView,
            filter: &|entity| pickables.contains(entity),
            early_exit_test: &|_| true,
        };
        let hits = ray_cast.cast_ray(ray, &settings);
        hits.first()
            .and_then(|(entity, _)| pickables.get(*entity).ok())
            .map(|pickable| pickable.node_id.clone())
    } else {
        None
    };
    hovered.0 = hovered_node.clone();
    if pointer_on_canvas && mouse_buttons.just_pressed(MouseButton::Left) {
        pointer_state.press_position = Some(cursor);
    }
    if !mouse_buttons.just_released(MouseButton::Left) {
        return;
    }
    let Some(press_position) = pointer_state.press_position.take() else {
        return;
    };
    if !pointer_on_canvas {
        return;
    }
    if press_position.distance(cursor) > 6.0 {
        return;
    }
    if let Some(node_id) = hovered_node {
        if input::shift_pressed(&keyboard)
            || keyboard.pressed(KeyCode::SuperLeft)
            || keyboard.pressed(KeyCode::SuperRight)
            || keyboard.pressed(KeyCode::ControlLeft)
            || keyboard.pressed(KeyCode::ControlRight)
        {
            crate::bridge::toggle_node_selection(&node_id);
        } else {
            crate::bridge::select_node(Some(node_id));
        }
    } else if !input::shift_pressed(&keyboard)
        && !keyboard.pressed(KeyCode::SuperLeft)
        && !keyboard.pressed(KeyCode::SuperRight)
        && !keyboard.pressed(KeyCode::ControlLeft)
        && !keyboard.pressed(KeyCode::ControlRight)
    {
        crate::bridge::select_node(None);
    }
}

pub fn tag_device_meshes(
    mut commands: Commands,
    roots: Query<(Entity, &DeviceLabel3D)>,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
    pickables: Query<(), With<HmiPickable>>,
) {
    for (root, label) in &roots {
        tag_descendants(
            &mut commands,
            root,
            &label.node_id,
            &children,
            &meshes,
            &pickables,
        );
    }
}

fn tag_descendants(
    commands: &mut Commands,
    entity: Entity,
    node_id: &str,
    children: &Query<&Children>,
    meshes: &Query<(), With<Mesh3d>>,
    pickables: &Query<(), With<HmiPickable>>,
) {
    if meshes.contains(entity) && !pickables.contains(entity) {
        commands.entity(entity).insert(HmiPickable {
            node_id: node_id.to_string(),
        });
    }
    if let Ok(descendants) = children.get(entity) {
        for &child in descendants {
            tag_descendants(commands, child, node_id, children, meshes, pickables);
        }
    }
}

pub fn apply_material_patch(
    materials: &mut Assets<StandardMaterial>,
    handles: &[Handle<StandardMaterial>],
    color: &HexColor,
) {
    let color = hex_color(color);
    let linear = color.to_linear();
    for handle in handles {
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color = color;
            material.emissive =
                LinearRgba::rgb(linear.red * 0.45, linear.green * 0.45, linear.blue * 0.45);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use bevy::tasks::{IoTaskPool, TaskPool};
    use hmi_core::{DeviceModel, DeviceNode, HexColor};

    fn valve_node(id: &str, x: f32) -> DeviceNode {
        DeviceNode {
            id: id.to_string(),
            name: id.to_string(),
            position: [x, 0.0, 0.0],
            rotation_deg: [0.0; 3],
            scale: [1.0; 3],
            visible: true,
            locked: false,
            label: None,
            model: DeviceModel::Valve {
                size: 0.6,
                color: HexColor("#40d0ff".to_string()),
            },
            bindings: Vec::new(),
        }
    }

    fn utility_node(id: &str, model: DeviceModel) -> DeviceNode {
        DeviceNode {
            id: id.to_string(),
            name: id.to_string(),
            position: [0.0, 1.0, 0.0],
            rotation_deg: [0.0; 3],
            scale: [1.0; 3],
            visible: true,
            locked: false,
            label: None,
            model,
            bindings: Vec::new(),
        }
    }

    #[test]
    fn utility_models_spawn_detailed_procedural_geometry() {
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default());
        app.init_asset::<WorldAsset>();
        IoTaskPool::get_or_init(TaskPool::default);
        let asset_server = app.world().resource::<AssetServer>().clone();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut index = ThreeDVisualIndex::default();
        let color = HexColor("#3d6f86".into());
        let nodes = vec![
            utility_node(
                "air",
                DeviceModel::AirCurtain {
                    size: [3.2, 0.42, 0.48],
                    color: color.clone(),
                },
            ),
            utility_node(
                "precision",
                DeviceModel::PrecisionAc {
                    size: [1.4, 2.4, 0.85],
                    color: color.clone(),
                },
            ),
            utility_node(
                "tank",
                DeviceModel::WaterTank {
                    size: [3.0, 1.8, 1.5],
                    color: color.clone(),
                },
            ),
            utility_node(
                "transformer",
                DeviceModel::Transformer {
                    size: [2.6, 2.2, 1.6],
                    color,
                },
            ),
        ];
        {
            let world = app.world_mut();
            let mut commands = world.commands();
            for node in &nodes {
                let visual = spawn_device(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &asset_server,
                    node,
                )
                .expect("utility model must use procedural geometry");
                assert!(
                    !visual.materials.is_empty(),
                    "{} must expose a recolorable body material",
                    node.id
                );
                index.nodes.insert(node.id.clone(), visual);
            }
        }
        app.world_mut().flush();

        assert_eq!(index.nodes.len(), 4);
        assert_eq!(index.nodes["air"].rotors.len(), 2);
        assert_eq!(index.nodes["precision"].rotors.len(), 1);
        assert!(index.nodes["tank"].rotors.is_empty());
        assert_eq!(index.nodes["transformer"].rotors.len(), 2);
        assert!(
            app.world().entities().count_spawned() > 120,
            "new equipment models should contain multi-part geometry"
        );
    }

    #[test]
    fn patch_three_d_screen_rebuilds_only_changed_devices() {
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default());
        app.init_asset::<WorldAsset>();
        // `asset_server.load` 会在 IO 线程池上派发加载任务。
        IoTaskPool::get_or_init(TaskPool::default);
        let asset_server = app.world().resource::<AssetServer>().clone();
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut index = ThreeDVisualIndex::default();

        let first = vec![
            valve_node("a", 0.0),
            valve_node("b", 2.0),
            valve_node("c", 4.0),
        ];
        let created = {
            let world = app.world_mut();
            let mut commands = world.commands();
            patch_three_d_screen(
                &mut commands,
                &mut meshes,
                &mut materials,
                &asset_server,
                &[],
                &first,
                &mut index,
            )
        };
        app.world_mut().flush();
        assert_eq!(created, 3);
        assert_eq!(index.nodes.len(), 3);
        let root_a = index.nodes["a"].root;
        let root_b = index.nodes["b"].root;
        let root_c = index.nodes["c"].root;
        let ring_c = index.nodes["c"].selection_ring;
        let entities_after_first = app.world().entities().count_spawned();

        // b 位移、c 删除、d 新增，a 保持不变。
        let next = vec![
            valve_node("a", 0.0),
            valve_node("b", 3.0),
            valve_node("d", 6.0),
        ];
        let changed = {
            let world = app.world_mut();
            let mut commands = world.commands();
            patch_three_d_screen(
                &mut commands,
                &mut meshes,
                &mut materials,
                &asset_server,
                &first,
                &next,
                &mut index,
            )
        };
        app.world_mut().flush();

        assert_eq!(changed, 3, "b 重建、c 删除、d 新增");
        assert_eq!(index.nodes.len(), 3);
        assert_eq!(index.nodes["a"].root, root_a, "未变化设备必须复用原实体");
        assert_ne!(index.nodes["b"].root, root_b, "变化设备必须重建");
        assert!(index.nodes.contains_key("d"));
        assert!(!index.nodes.contains_key("c"));
        assert!(
            app.world().get_entity(root_b).is_err(),
            "旧 b 实体必须 despawn"
        );
        assert!(
            app.world().get_entity(root_c).is_err(),
            "被删除设备必须 despawn"
        );
        assert!(
            app.world().get_entity(ring_c).is_err(),
            "被删除设备的选择环必须一起 despawn"
        );
        assert_eq!(
            app.world().entities().count_spawned(),
            entities_after_first,
            "重建与删除必须连同子实体一起清理，不能残留"
        );
    }
}
