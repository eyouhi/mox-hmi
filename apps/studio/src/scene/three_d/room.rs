use super::*;

pub(super) fn spawn_room(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let floor = materials.add(StandardMaterial {
        base_color: Color::srgb(0.018, 0.045, 0.057),
        metallic: 0.18,
        perceptual_roughness: 0.82,
        reflectance: 0.3,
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
        Transform::from_xyz(0.0, -0.025, 0.0),
        Pickable::IGNORE,
    ));

    // 地面网格与检修环让空机房也有尺度感。它们贴在地面上，不参与拾取，也不遮挡设备。
    let grid_minor = materials.add(StandardMaterial {
        base_color: Color::srgba(0.16, 0.46, 0.52, 0.2),
        emissive: LinearRgba::rgb(0.005, 0.025, 0.032),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let grid_major = materials.add(StandardMaterial {
        base_color: Color::srgba(0.24, 0.72, 0.72, 0.3),
        emissive: LinearRgba::rgb(0.01, 0.045, 0.048),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let inlay = materials.add(StandardMaterial {
        base_color: Color::srgb(0.045, 0.17, 0.19),
        emissive: LinearRgba::rgb(0.035, 0.16, 0.16),
        metallic: 0.45,
        perceptual_roughness: 0.38,
        ..default()
    });

    for index in -14..=14 {
        let position = index as f32 * 1.0;
        let major = index % 5 == 0;
        let material = if major { &grid_major } else { &grid_minor };
        let width = if major { 0.032 } else { 0.014 };
        for horizontal in [true, false] {
            let size = if horizontal {
                Vec3::new(THREE_D_ROOM_SIZE - 0.8, 0.008, width)
            } else {
                Vec3::new(width, 0.008, THREE_D_ROOM_SIZE - 0.8)
            };
            let translation = if horizontal {
                Vec3::new(0.0, -0.014, position)
            } else {
                Vec3::new(position, -0.014, 0.0)
            };
            commands.spawn((
                HmiScreenContent,
                Mesh3d(meshes.add(Cuboid::from_size(size))),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(translation),
                Pickable::IGNORE,
            ));
        }
    }

    // 两个同心检修环和矩形作业区，在默认俯视角度下形成醒目的空间锚点。
    for (inner, outer) in [(2.35, 2.385), (5.15, 5.18)] {
        commands.spawn((
            HmiScreenContent,
            Mesh3d(meshes.add(Torus::new(inner, outer))),
            MeshMaterial3d(inlay.clone()),
            Transform::from_xyz(0.0, -0.008, 0.0),
            Pickable::IGNORE,
        ));
    }
    for (size, translation) in [
        (Vec3::new(11.4, 0.012, 0.045), Vec3::new(0.0, -0.006, -6.0)),
        (Vec3::new(11.4, 0.012, 0.045), Vec3::new(0.0, -0.006, 6.0)),
        (Vec3::new(0.045, 0.012, 12.0), Vec3::new(-5.7, -0.006, 0.0)),
        (Vec3::new(0.045, 0.012, 12.0), Vec3::new(5.7, -0.006, 0.0)),
    ] {
        commands.spawn((
            HmiScreenContent,
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(inlay.clone()),
            Transform::from_translation(translation),
            Pickable::IGNORE,
        ));
    }

    // 暖白主光负责体积和阴影，冷青补光勾出金属边缘，两盏点光提供细微环境色。
    commands.spawn((
        HmiScreenContent,
        DirectionalLight {
            color: Color::srgb(0.92, 0.95, 1.0),
            illuminance: 7_800.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-6.0, 11.0, 7.0).looking_at(Vec3::new(0.0, 0.8, 0.0), Vec3::Y),
    ));
    commands.spawn((
        HmiScreenContent,
        DirectionalLight {
            color: Color::srgb(0.42, 0.78, 0.92),
            illuminance: 2_100.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(8.0, 6.0, -5.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        HmiScreenContent,
        PointLight {
            color: Color::srgb(0.26, 0.86, 0.94),
            intensity: 85_000.0,
            range: 20.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-5.0, 4.0, 4.0),
    ));
    commands.spawn((
        HmiScreenContent,
        PointLight {
            color: Color::srgb(1.0, 0.68, 0.34),
            intensity: 38_000.0,
            range: 16.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(6.0, 3.0, -4.0),
    ));
}
