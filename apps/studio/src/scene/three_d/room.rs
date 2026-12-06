use super::*;

pub(super) fn spawn_room(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let floor = materials.add(StandardMaterial {
        base_color: Color::srgb(0.026, 0.065, 0.077),
        perceptual_roughness: 0.93,
        ..default()
    });
    commands.spawn((
        HmiScreenContent,
        Mesh3d(
            meshes.add(
                Plane3d::default()
                    .mesh()
                    .size(THREE_D_ROOM_SIZE, THREE_D_ROOM_SIZE),
            ),
        ),
        MeshMaterial3d(floor),
        Transform::from_xyz(0.0, -0.01, 0.0),
        Pickable::IGNORE,
    ));

    commands.spawn((
        HmiScreenContent,
        DirectionalLight {
            illuminance: 5_200.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-4.0, 9.0, 6.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        HmiScreenContent,
        PointLight {
            color: Color::srgb(0.42, 0.88, 0.92),
            intensity: 120_000.0,
            range: 18.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(3.0, 5.0, 3.0),
    ));
}
