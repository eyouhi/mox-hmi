use super::*;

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

pub(super) fn commands_add_blades(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    rotor: Entity,
    radius: f32,
    node_id: &str,
    axis: RotorAxis,
) {
    parent
        .commands()
        .entity(rotor)
        .insert(HmiRotor { axis })
        .with_children(|rotor_parent| {
            let blade = standard_material(materials, Color::srgb(0.18, 0.61, 0.62));
            for angle in [0.0_f32, 2.094, 4.188] {
                let (mesh, transform) = match axis {
                    RotorAxis::LocalZ => (
                        Cuboid::new(radius * 1.35, 0.1, 0.05),
                        Transform::from_xyz(0.0, 0.0, 0.0)
                            .with_rotation(Quat::from_rotation_z(angle)),
                    ),
                    RotorAxis::LocalY => (
                        Cuboid::new(radius * 1.35, 0.05, 0.1),
                        Transform::from_xyz(0.0, 0.0, 0.0)
                            .with_rotation(Quat::from_rotation_y(angle)),
                    ),
                    RotorAxis::LocalX => (
                        Cuboid::new(0.05, radius * 1.35, 0.1),
                        Transform::from_xyz(0.0, 0.0, 0.0)
                            .with_rotation(Quat::from_rotation_x(angle)),
                    ),
                };
                rotor_parent.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(blade.clone()),
                    transform,
                    HmiPickable {
                        node_id: node_id.to_string(),
                    },
                ));
            }
        });
}
