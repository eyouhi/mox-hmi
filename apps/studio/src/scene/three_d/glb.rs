use super::kit::{PartKit, axis_rotation};
use super::*;

const TAU: f32 = std::f32::consts::TAU;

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
