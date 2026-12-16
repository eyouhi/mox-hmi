use super::kit::{PartKit, axis_rotation};
use super::*;
use bevy::asset::{AssetId, LoadState};
use bevy::gltf::GltfMaterialName;
use bevy::gltf::prelude::GltfAssetLabel;
use std::collections::HashMap;

/// 机身材质名：加载后按节点颜色克隆成每台设备独有的一份，状态色补丁才能逐台生效。
const BODY_MATERIAL: &str = "body";
/// 随阀门开度绕 Y 轴转动的手轮节点。
const PROGRESS_NODE: &str = "progress_y";

const TAU: f32 = std::f32::consts::TAU;

/// 设备根节点与节点快照：内置 GLB 加载成功后据此挂接转动件、状态色和尺寸适配。
#[derive(Clone, Debug)]
pub struct PendingDevice {
    pub root: Entity,
    pub node: DeviceNode,
}

/// 内置 GLB 的尺寸适配。模型按默认尺寸、与程序化模型同一原点建模，运行时按节点尺寸缩放；
/// 默认尺寸下变换是恒等的，管口位置与现有工程一致。
pub(super) struct GlbFit {
    /// 各命名节点的缩放。拉伸轴取 实际/默认，其余两轴取几何平均，圆形零件不会变成椭圆。
    pub scale: Vec3,
    /// 风管/水管沿 X 的长度比例；其余设备为 1。
    pub length_ratio: f32,
    /// 风管/水管当前长度，用于把端部法兰移到两端。
    pub length: f32,
}

/// 每种设备内置的精细模型路径（相对 assets 根目录）。脚本在 `tools/models/`。
pub(super) fn builtin_glb_path(model: &DeviceModel) -> Option<&'static str> {
    Some(match model {
        DeviceModel::Ahu { .. } => "models/ahu.glb",
        DeviceModel::Fan { .. } => "models/fan.glb",
        DeviceModel::Pump { .. } => "models/pump.glb",
        DeviceModel::Duct { .. } => "models/duct.glb",
        DeviceModel::Pipe { .. } => "models/pipe.glb",
        DeviceModel::Valve { .. } => "models/valve.glb",
        DeviceModel::Chiller { .. } => "models/chiller.glb",
        DeviceModel::CoolingTower { .. } => "models/cooling_tower.glb",
        DeviceModel::HeatExchanger { .. } => "models/heat_exchanger.glb",
        DeviceModel::ControlCabinet { .. } => "models/control_cabinet.glb",
        DeviceModel::SmokeDetector { .. } => "models/smoke_detector.glb",
        DeviceModel::ManualCallPoint { .. } => "models/manual_call_point.glb",
        DeviceModel::FireHydrant { .. } => "models/fire_hydrant.glb",
        DeviceModel::Turnstile { .. } => "models/turnstile.glb",
        DeviceModel::AirCurtain { .. }
        | DeviceModel::PrecisionAc { .. }
        | DeviceModel::WaterTank { .. }
        | DeviceModel::Transformer { .. }
        | DeviceModel::Glb { .. } => return None,
    })
}

/// 拉伸轴取 实际/默认；其余两轴取几何平均，避免圆形零件在非默认尺寸下变成椭圆。
fn size_fit(size: [f32; 3], default: [f32; 3], stretch: Option<usize>) -> Vec3 {
    let ratio = [
        size[0] / default[0],
        size[1] / default[1],
        size[2] / default[2],
    ];
    let Some(axis) = stretch else {
        return Vec3::splat((ratio[0] * ratio[1] * ratio[2]).cbrt());
    };
    let uniform = (ratio[(axis + 1) % 3] * ratio[(axis + 2) % 3]).sqrt();
    let mut scale = [uniform; 3];
    scale[axis] = ratio[axis];
    Vec3::from_array(scale)
}

/// 默认尺寸与 3D 设备库一致；改动脚本里的默认尺寸时这里要同步。
pub(super) fn builtin_fit(model: &DeviceModel) -> Option<GlbFit> {
    let (scale, length_ratio, length) = match model {
        DeviceModel::Ahu { size, .. } => (size_fit(*size, [4.0, 2.8, 2.2], Some(0)), 1.0, 0.0),
        DeviceModel::Fan { size, .. } => (size_fit(*size, [1.8, 1.8, 1.8], None), 1.0, 0.0),
        DeviceModel::Pump { size, .. } => (size_fit(*size, [1.4, 1.1, 1.4], Some(0)), 1.0, 0.0),
        DeviceModel::Chiller { size, .. } => (size_fit(*size, [3.2, 2.0, 2.2], Some(0)), 1.0, 0.0),
        DeviceModel::CoolingTower { size, .. } => {
            (size_fit(*size, [2.2, 3.2, 2.2], None), 1.0, 0.0)
        }
        DeviceModel::HeatExchanger { size, .. } => {
            (size_fit(*size, [2.4, 1.6, 1.2], Some(0)), 1.0, 0.0)
        }
        DeviceModel::ControlCabinet { size, .. } => {
            (size_fit(*size, [1.4, 2.0, 0.9], Some(0)), 1.0, 0.0)
        }
        DeviceModel::FireHydrant { size, .. } => {
            (size_fit(*size, [0.8, 1.6, 0.26], None), 1.0, 0.0)
        }
        DeviceModel::Turnstile { size, .. } => {
            (size_fit(*size, [1.6, 1.0, 1.0], Some(0)), 1.0, 0.0)
        }
        DeviceModel::Valve { size, .. } => (Vec3::splat(size / 0.7), 1.0, 0.0),
        DeviceModel::SmokeDetector { size, .. } => (Vec3::splat(size / 0.34), 1.0, 0.0),
        DeviceModel::ManualCallPoint { size, .. } => (Vec3::splat(size / 0.28), 1.0, 0.0),
        DeviceModel::Duct {
            length, diameter, ..
        } => (
            Vec3::new(1.0, diameter / 0.55, diameter / 0.55),
            length / 3.0,
            *length,
        ),
        DeviceModel::Pipe {
            length, diameter, ..
        } => (
            Vec3::new(1.0, diameter / 0.18, diameter / 0.18),
            length / 3.0,
            *length,
        ),
        DeviceModel::AirCurtain { .. }
        | DeviceModel::PrecisionAc { .. }
        | DeviceModel::WaterTank { .. }
        | DeviceModel::Transformer { .. }
        | DeviceModel::Glb { .. } => return None,
    };
    Some(GlbFit {
        scale,
        length_ratio,
        length,
    })
}

fn model_color(model: &DeviceModel) -> Option<&HexColor> {
    Some(match model {
        DeviceModel::Ahu { color, .. }
        | DeviceModel::Fan { color, .. }
        | DeviceModel::Pump { color, .. }
        | DeviceModel::Duct { color, .. }
        | DeviceModel::Pipe { color, .. }
        | DeviceModel::Valve { color, .. }
        | DeviceModel::Chiller { color, .. }
        | DeviceModel::CoolingTower { color, .. }
        | DeviceModel::HeatExchanger { color, .. }
        | DeviceModel::ControlCabinet { color, .. }
        | DeviceModel::SmokeDetector { color, .. }
        | DeviceModel::ManualCallPoint { color, .. }
        | DeviceModel::FireHydrant { color, .. }
        | DeviceModel::Turnstile { color, .. }
        | DeviceModel::AirCurtain { color, .. }
        | DeviceModel::PrecisionAc { color, .. }
        | DeviceModel::WaterTank { color, .. }
        | DeviceModel::Transformer { color, .. } => color,
        DeviceModel::Glb { .. } => return None,
    })
}

/// 内置精细模型：先放尺寸占位盒，异步加载同源 GLB；失败时由 `settle_glb` 回退到程序化模型。
pub(super) fn spawn_builtin_glb(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    node: &DeviceNode,
    root: Entity,
    path: &'static str,
) {
    let (center, half) = super::super::three_d_edit::device_local_bounds(&node.model);
    let placeholder_material = standard_material(materials, Color::srgb(0.12, 0.31, 0.34));
    let placeholder = parent
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(half.x * 2.0, half.y * 2.0, half.z * 2.0))),
            MeshMaterial3d(placeholder_material),
            Transform::from_translation(center),
            HmiPickable {
                node_id: node.id.clone(),
            },
        ))
        .id();
    let handle: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(path.to_string()));
    parent.spawn((
        WorldAssetRoot(handle.clone()),
        HmiGlbPending {
            path: path.to_string(),
            handle,
            placeholder,
            device: Some(PendingDevice {
                root,
                node: node.clone(),
            }),
        },
    ));
}

pub(super) fn spawn_glb(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    node: &DeviceNode,
    path: &str,
) {
    let placeholder_material = standard_material(materials, Color::srgb(0.12, 0.31, 0.34));
    let placeholder = parent
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(1.6, 1.6, 1.6))),
            MeshMaterial3d(placeholder_material),
            Transform::default(),
            HmiPickable {
                node_id: node.id.clone(),
            },
        ))
        .id();
    let handle: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(path.to_string()));
    parent.spawn((
        WorldAssetRoot(handle.clone()),
        HmiGlbPending {
            path: path.to_string(),
            handle,
            placeholder,
            device: None,
        },
    ));
}

pub(super) fn spawn_rotor_group(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    z: f32,
) -> Entity {
    parent
        .spawn((
            Transform::from_xyz(x, y, z),
            HmiRotor {
                axis: RotorAxis::LocalZ,
            },
            HmiSpin::default(),
            Visibility::Inherited,
        ))
        .id()
}

/// 给转子组安装轮毂、导流罩和带扭角的叶片。
#[allow(clippy::too_many_arguments)]
pub(super) fn commands_add_blades(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    rotor: Entity,
    kit: &PartKit,
    radius: f32,
    node_id: &str,
    axis: RotorAxis,
    blade_count: usize,
) {
    let hub_radius = radius * 0.22;
    let blade_length = radius - hub_radius * 0.5;
    let chord = (radius * 0.36).max(0.05);
    let thickness = (radius * 0.04).max(0.012);
    let pitch = 0.5;
    let forward = match axis {
        RotorAxis::LocalX => Vec3::X,
        RotorAxis::LocalY => Vec3::Y,
        RotorAxis::LocalZ => Vec3::Z,
    };
    parent
        .commands()
        .entity(rotor)
        .insert(HmiRotor { axis })
        .with_children(|rotor_parent| {
            rotor_parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(hub_radius, hub_radius * 1.1))),
                MeshMaterial3d(kit.steel.clone()),
                Transform::from_rotation(axis_rotation(axis)),
                HmiPickable {
                    node_id: node_id.to_string(),
                },
            ));
            rotor_parent.spawn((
                Mesh3d(meshes.add(Sphere::new(hub_radius * 0.9))),
                MeshMaterial3d(kit.accent.clone()),
                Transform::from_translation(forward * hub_radius * 0.55),
                HmiPickable {
                    node_id: node_id.to_string(),
                },
            ));
            for index in 0..blade_count {
                let angle = index as f32 / blade_count as f32 * TAU;
                let (mesh, spin, radial, twist) = match axis {
                    RotorAxis::LocalZ => (
                        Cuboid::new(blade_length, chord, thickness),
                        Quat::from_rotation_z(angle),
                        Vec3::X,
                        Quat::from_rotation_x(pitch),
                    ),
                    RotorAxis::LocalY => (
                        Cuboid::new(blade_length, thickness, chord),
                        Quat::from_rotation_y(angle),
                        Vec3::X,
                        Quat::from_rotation_x(pitch),
                    ),
                    RotorAxis::LocalX => (
                        Cuboid::new(thickness, blade_length, chord),
                        Quat::from_rotation_x(angle),
                        Vec3::Y,
                        Quat::from_rotation_y(pitch),
                    ),
                };
                let center = hub_radius * 0.5 + blade_length * 0.5;
                rotor_parent.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(kit.blade.clone()),
                    Transform::from_translation(spin * radial * center).with_rotation(spin * twist),
                    HmiPickable {
                        node_id: node_id.to_string(),
                    },
                ));
            }
        });
}

/// GLB 加载完成或失败后的收尾：内置模型挂接转动件、状态色和尺寸适配，失败时回退到程序化模型。
#[allow(clippy::too_many_arguments)]
pub fn settle_glb(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut index: ResMut<ThreeDVisualIndex>,
    pending: Query<(Entity, &HmiGlbPending)>,
    children: Query<&Children>,
    transforms: Query<&Transform>,
    names: Query<&Name>,
    mesh_materials: Query<&MeshMaterial3d<StandardMaterial>>,
    material_names: Query<&GltfMaterialName>,
) {
    for (entity, glb) in &pending {
        match asset_server.load_state(&glb.handle) {
            LoadState::Loaded => {
                let Some(device) = glb.device.as_ref() else {
                    commands.entity(glb.placeholder).despawn();
                    commands.entity(entity).remove::<HmiGlbPending>();
                    continue;
                };
                // 场景实例可能晚一帧生成，等子实体出现后再处理。
                if children.get(entity).is_err() {
                    continue;
                }
                let Some(fit) = builtin_fit(&device.node.model) else {
                    continue;
                };
                let Some(visual) = index
                    .nodes
                    .get_mut(&device.node.id)
                    .filter(|visual| visual.root == device.root)
                else {
                    commands.entity(glb.placeholder).despawn();
                    commands.entity(entity).remove::<HmiGlbPending>();
                    continue;
                };
                rig_builtin_glb(
                    &mut commands,
                    entity,
                    device,
                    &fit,
                    visual,
                    &mut materials,
                    &children,
                    &transforms,
                    &names,
                    &mesh_materials,
                    &material_names,
                );
                commands.entity(glb.placeholder).despawn();
                commands.entity(entity).remove::<HmiGlbPending>();
            }
            LoadState::Failed(error) => {
                warn!("MOX HMI GLB load failed: {} ({error})", glb.path);
                let Some(device) = glb.device.as_ref() else {
                    commands.entity(entity).remove::<HmiGlbPending>();
                    continue;
                };
                commands.entity(glb.placeholder).despawn();
                commands.entity(entity).despawn();
                if let Some(visual) = index
                    .nodes
                    .get_mut(&device.node.id)
                    .filter(|visual| visual.root == device.root)
                {
                    let node = device.node.clone();
                    commands.entity(device.root).with_children(|parent| {
                        super::spawn_procedural_parts(
                            parent,
                            &mut meshes,
                            &mut materials,
                            &asset_server,
                            &node,
                            visual,
                        );
                    });
                }
            }
            _ => {}
        }
    }
}

/// 收集 GLB 根节点下的命名节点（带相对根节点的累积变换）和使用机身材质的网格。
fn collect_nodes(
    entity: Entity,
    parent: Transform,
    children: &Query<&Children>,
    transforms: &Query<&Transform>,
    names: &Query<&Name>,
    mesh_materials: &Query<&MeshMaterial3d<StandardMaterial>>,
    material_names: &Query<&GltfMaterialName>,
    nodes: &mut Vec<(Entity, String, Transform, Transform)>,
    body_meshes: &mut Vec<Entity>,
) {
    let Ok(kids) = children.get(entity) else {
        return;
    };
    for &child in kids {
        let local = transforms.get(child).copied().unwrap_or_default();
        let relative = parent * local;
        if mesh_materials.get(child).is_ok() {
            if material_names
                .get(child)
                .is_ok_and(|name| name.0 == BODY_MATERIAL)
            {
                body_meshes.push(child);
            }
        } else if let Ok(name) = names.get(child) {
            nodes.push((child, name.as_str().to_string(), relative, parent));
        }
        collect_nodes(
            child,
            relative,
            children,
            transforms,
            names,
            mesh_materials,
            material_names,
            nodes,
            body_meshes,
        );
    }
}

/// 去掉末尾的 `_数字` / `.数字` 后缀，用于区分同类零件（`rotor_y_2`、`stretch_x_2`）。
fn base_name(name: &str) -> &str {
    match name.rfind(['_', '.']) {
        Some(index)
            if index > 0
                && !name[index + 1..].is_empty()
                && name[index + 1..].chars().all(|c| c.is_ascii_digit()) =>
        {
            &name[..index]
        }
        _ => name,
    }
}

/// `rotor_x` / `rotor_y` / `rotor_z`（可带数字后缀）对应绕 Bevy 局部轴转动的节点。
fn rotor_axis(name: &str) -> Option<RotorAxis> {
    Some(match base_name(name) {
        "rotor_x" => RotorAxis::LocalX,
        "rotor_y" => RotorAxis::LocalY,
        "rotor_z" => RotorAxis::LocalZ,
        _ => return None,
    })
}

/// 转动节点在旋转平面内的缩放：平面内两轴不一致时改用均匀缩放，避免转起来变成椭圆。
fn spin_scale(axis: RotorAxis, scale: Vec3) -> Vec3 {
    let (along, first, second) = match axis {
        RotorAxis::LocalX => (scale.x, scale.y, scale.z),
        RotorAxis::LocalY => (scale.y, scale.x, scale.z),
        RotorAxis::LocalZ => (scale.z, scale.x, scale.y),
    };
    if (first - second).abs() <= 1e-6 {
        return scale;
    }
    let uniform = (first * second).sqrt();
    match axis {
        RotorAxis::LocalX => Vec3::new(along, uniform, uniform),
        RotorAxis::LocalY => Vec3::new(uniform, along, uniform),
        RotorAxis::LocalZ => Vec3::new(uniform, uniform, along),
    }
}

/// 命名节点在装配后的角色。
#[derive(Clone, Copy, Debug)]
enum NodeRole {
    Static,
    Rotor(RotorAxis),
    Progress,
}

/// 一个命名节点装配后的目标：写入实体的局部变换和角色。
struct RigPlan {
    entity: Entity,
    role: NodeRole,
    base_rotation: Quat,
    local: Transform,
}

/// 按节点名约定计算每个命名节点的目标变换。纯函数，不依赖场景，便于单独测试。
///
/// 缩放写到每个命名节点上：GLB 根节点保持不变，节点无旋转，逐轴缩放不会产生切变。
fn plan_rig(
    nodes: &[(Entity, String, Transform, Transform)],
    fit: &GlbFit,
    pipe_like: bool,
) -> Vec<RigPlan> {
    nodes
        .iter()
        .map(|(entity, name, relative, parent)| {
            let mut desired = Transform {
                translation: fit.scale * relative.translation,
                rotation: relative.rotation,
                scale: fit.scale * relative.scale,
            };
            let mut role = NodeRole::Static;
            if let Some(axis) = rotor_axis(name) {
                desired.scale = spin_scale(axis, fit.scale) * relative.scale;
                role = NodeRole::Rotor(axis);
            } else if base_name(name) == PROGRESS_NODE {
                desired.scale = spin_scale(RotorAxis::LocalY, fit.scale) * relative.scale;
                role = NodeRole::Progress;
            } else if pipe_like {
                // 风管/水管：管身沿 X 拉伸，端部法兰移到两端，其余附件按长度比例平移。
                desired.scale = Vec3::new(1.0, fit.scale.y, fit.scale.z) * relative.scale;
                match base_name(name) {
                    "stretch_x" => desired.scale.x *= fit.length_ratio,
                    "end_neg_x" => desired.translation.x = -fit.length * 0.5,
                    "end_pos_x" => desired.translation.x = fit.length * 0.5,
                    _ => desired.translation.x *= fit.length_ratio,
                }
            }
            let local = parent.compute_affine().inverse() * desired.compute_affine();
            RigPlan {
                entity: *entity,
                role,
                base_rotation: relative.rotation,
                local: Transform::from_matrix(Mat4::from(local)),
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn rig_builtin_glb(
    commands: &mut Commands,
    entity: Entity,
    device: &PendingDevice,
    fit: &GlbFit,
    visual: &mut DeviceVisual,
    materials: &mut Assets<StandardMaterial>,
    children: &Query<&Children>,
    transforms: &Query<&Transform>,
    names: &Query<&Name>,
    mesh_materials: &Query<&MeshMaterial3d<StandardMaterial>>,
    material_names: &Query<&GltfMaterialName>,
) {
    let mut nodes = Vec::new();
    let mut body_meshes = Vec::new();
    collect_nodes(
        entity,
        Transform::IDENTITY,
        children,
        transforms,
        names,
        mesh_materials,
        material_names,
        &mut nodes,
        &mut body_meshes,
    );
    // 机身材质：每台设备克隆一份并取节点颜色，状态色补丁才能逐台生效。
    if let Some(color) = model_color(&device.node.model) {
        let mut clones: HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>> =
            HashMap::new();
        for mesh in body_meshes {
            let Ok(source) = mesh_materials.get(mesh) else {
                continue;
            };
            let handle = clones
                .entry(source.0.id())
                .or_insert_with(|| {
                    let mut material = materials.get(&source.0).cloned().unwrap_or_default();
                    material.base_color = hex_color(color);
                    material.emissive = LinearRgba::BLACK;
                    materials.add(material)
                })
                .clone();
            commands.entity(mesh).insert(MeshMaterial3d(handle.clone()));
            if !visual.materials.contains(&handle) {
                visual.materials.push(handle);
            }
        }
    }

    let pipe_like = matches!(
        device.node.model,
        DeviceModel::Duct { .. } | DeviceModel::Pipe { .. }
    );
    let plans = plan_rig(&nodes, fit, pipe_like);
    for plan in plans {
        match plan.role {
            NodeRole::Rotor(axis) => {
                commands
                    .entity(plan.entity)
                    .insert((HmiRotor { axis }, HmiSpin::default()));
                visual.rotors.push(plan.entity);
            }
            NodeRole::Progress => {
                commands.entity(plan.entity).insert(HmiProgressTarget {
                    base_rotation: plan.base_rotation,
                });
                visual.progress = Some(plan.entity);
            }
            NodeRole::Static => {}
        }
        commands.entity(plan.entity).insert(plan.local);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).abs().max_element() < 1e-5
    }

    #[test]
    fn default_sizes_need_no_scaling() {
        let defaults = [
            DeviceModel::Ahu {
                size: [4.0, 2.8, 2.2],
                color: HexColor("#23434d".into()),
            },
            DeviceModel::Fan {
                size: [1.8, 1.8, 1.8],
                color: HexColor("#31505a".into()),
            },
            DeviceModel::Pump {
                size: [1.4, 1.1, 1.4],
                color: HexColor("#31505a".into()),
            },
            DeviceModel::Chiller {
                size: [3.2, 2.0, 2.2],
                color: HexColor("#23434d".into()),
            },
            DeviceModel::CoolingTower {
                size: [2.2, 3.2, 2.2],
                color: HexColor("#264850".into()),
            },
            DeviceModel::HeatExchanger {
                size: [2.4, 1.6, 1.2],
                color: HexColor("#31505a".into()),
            },
            DeviceModel::ControlCabinet {
                size: [1.4, 2.0, 0.9],
                color: HexColor("#2b4a54".into()),
            },
            DeviceModel::FireHydrant {
                size: [0.8, 1.6, 0.26],
                color: HexColor("#a8322c".into()),
            },
            DeviceModel::Turnstile {
                size: [1.6, 1.0, 1.0],
                color: HexColor("#3b5a63".into()),
            },
            DeviceModel::Valve {
                size: 0.7,
                color: HexColor("#31505a".into()),
            },
            DeviceModel::SmokeDetector {
                size: 0.34,
                color: HexColor("#c8d2d4".into()),
            },
            DeviceModel::ManualCallPoint {
                size: 0.28,
                color: HexColor("#b8322c".into()),
            },
            DeviceModel::Duct {
                length: 3.0,
                diameter: 0.55,
                color: HexColor("#24434f".into()),
            },
            DeviceModel::Pipe {
                length: 3.0,
                diameter: 0.18,
                color: HexColor("#2d6d77".into()),
            },
        ];
        for model in defaults {
            assert!(builtin_glb_path(&model).is_some());
            let fit = builtin_fit(&model).expect("内置模型必须有适配参数");
            assert!(close(fit.scale, Vec3::ONE), "{model:?} 默认尺寸不应缩放");
            assert!((fit.length_ratio - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn stretch_axis_keeps_cross_section_uniform() {
        let fit = builtin_fit(&DeviceModel::Pump {
            size: [1.2, 1.0, 1.0],
            color: HexColor("#31505a".into()),
        })
        .expect("水泵适配参数");
        assert!((fit.scale.x - 1.2 / 1.4).abs() < 1e-6);
        assert!(
            (fit.scale.y - fit.scale.z).abs() < 1e-6,
            "圆形截面不能变成椭圆"
        );
        // 其余两轴取 Y、Z 比例的几何平均。
        assert!((fit.scale.y - (1.0 / 1.1f32 * 1.0 / 1.4).sqrt()).abs() < 1e-6);
    }

    #[test]
    fn pipe_scales_radial_and_length_separately() {
        let fit = builtin_fit(&DeviceModel::Pipe {
            length: 7.0,
            diameter: 0.28,
            color: HexColor("#2d6d77".into()),
        })
        .expect("水管适配参数");
        assert!(close(fit.scale, Vec3::new(1.0, 0.28 / 0.18, 0.28 / 0.18)));
        assert!((fit.length_ratio - 7.0 / 3.0).abs() < 1e-6);
        assert!((fit.length - 7.0).abs() < 1e-6);
    }

    #[test]
    fn spinning_nodes_stay_round_in_their_plane() {
        let stretched = Vec3::new(0.8, 1.0, 0.6);
        // 旋转平面内本来就均匀时原样返回。
        let even = Vec3::splat(0.8);
        assert!(close(spin_scale(RotorAxis::LocalX, even), even));
        assert!(close(spin_scale(RotorAxis::LocalY, even), even));
        assert!(close(spin_scale(RotorAxis::LocalZ, even), even));
        assert!(close(
            spin_scale(RotorAxis::LocalX, Vec3::new(0.8, 1.0, 1.0)),
            Vec3::new(0.8, 1.0, 1.0)
        ));
        // 平面内不一致时改用几何平均，转起来不会变成椭圆。
        assert!(close(
            spin_scale(RotorAxis::LocalX, stretched),
            Vec3::new(0.8, (0.6f32).sqrt(), (0.6f32).sqrt())
        ));
        assert!(close(
            spin_scale(RotorAxis::LocalY, stretched),
            Vec3::new((0.8f32 * 0.6).sqrt(), 1.0, (0.8f32 * 0.6).sqrt())
        ));
        assert!(close(
            spin_scale(RotorAxis::LocalZ, stretched),
            Vec3::new((0.8f32 * 1.0).sqrt(), (0.8f32 * 1.0).sqrt(), 0.6)
        ));
        assert!(matches!(rotor_axis("rotor_x"), Some(RotorAxis::LocalX)));
        assert!(matches!(rotor_axis("rotor_y"), Some(RotorAxis::LocalY)));
        assert!(matches!(rotor_axis("rotor_z"), Some(RotorAxis::LocalZ)));
        assert!(rotor_axis("body").is_none());
        assert!(rotor_axis("dark_motor").is_none());
    }

    #[test]
    fn numbered_nodes_share_their_base_convention() {
        assert_eq!(base_name("rotor_y_2"), "rotor_y");
        assert_eq!(base_name("rotor_z.3"), "rotor_z");
        assert_eq!(base_name("stretch_x_2"), "stretch_x");
        assert_eq!(base_name("end_neg_x_2"), "end_neg_x");
        assert_eq!(base_name("rotor_x"), "rotor_x");
        assert_eq!(base_name("dark_motor"), "dark_motor");
        assert_eq!(base_name("body2"), "body2");
        assert!(matches!(rotor_axis("rotor_y_2"), Some(RotorAxis::LocalY)));
    }

    #[test]
    fn pipe_nodes_follow_length_diameter_and_ends() {
        let entity = Entity::PLACEHOLDER;
        let nodes = vec![
            (
                entity,
                "stretch_x".to_string(),
                Transform::IDENTITY,
                Transform::IDENTITY,
            ),
            (
                entity,
                "end_pos_x".to_string(),
                Transform::from_xyz(1.5, 0.0, 0.0),
                Transform::IDENTITY,
            ),
            (
                entity,
                "gauge".to_string(),
                Transform::from_xyz(0.72, 0.3, 0.0),
                Transform::IDENTITY,
            ),
            (
                entity,
                "rotor_x".to_string(),
                Transform::from_xyz(0.5, 0.0, 0.0),
                Transform::IDENTITY,
            ),
        ];
        let fit = builtin_fit(&DeviceModel::Pipe {
            length: 7.0,
            diameter: 0.28,
            color: HexColor("#2d6d77".into()),
        })
        .expect("水管适配参数");
        let plans = plan_rig(&nodes, &fit, true);
        let radial = 0.28 / 0.18;

        // 管身：沿 X 拉伸，截面按直径缩放。
        let stretch = &plans[0].local;
        assert!(matches!(plans[0].role, NodeRole::Static));
        assert!(close(stretch.scale, Vec3::new(7.0 / 3.0, radial, radial)));

        // 端部法兰：整体平移到管端，自身不拉伸。
        let flange = &plans[1].local;
        assert!(close(flange.translation, Vec3::new(3.5, 0.0, 0.0)));
        assert!(close(flange.scale, Vec3::new(1.0, radial, radial)));

        // 附件：位置按长度比例平移。
        let gauge = &plans[2].local;
        assert!(close(
            gauge.translation,
            Vec3::new(0.72 * 7.0 / 3.0, 0.3 * radial, 0.0)
        ));

        // 转子：旋转平面内均匀缩放。
        let rotor = &plans[3].local;
        assert!(matches!(plans[3].role, NodeRole::Rotor(RotorAxis::LocalX)));
        assert!((rotor.scale.y - rotor.scale.z).abs() < 1e-6);
    }

    #[test]
    fn handwheel_is_a_progress_node_on_its_stem() {
        let nodes = vec![(
            Entity::PLACEHOLDER,
            "progress_y".to_string(),
            Transform::from_xyz(0.0, 0.7, 0.0),
            Transform::IDENTITY,
        )];
        let fit = builtin_fit(&DeviceModel::Valve {
            size: 1.4,
            color: HexColor("#3b7683".into()),
        })
        .expect("阀门适配参数");
        let plans = plan_rig(&nodes, &fit, false);
        assert!(matches!(plans[0].role, NodeRole::Progress));
        // 阀门均匀缩放：节点原点跟着放大，留在阀杆轴线上。
        assert!(close(plans[0].local.translation, Vec3::new(0.0, 1.4, 0.0)));
        assert!(close(plans[0].local.scale, Vec3::splat(2.0)));
    }
}
