use super::*;

pub(super) fn spawn_room(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let floor = materials.add(StandardMaterial {
        base_color: Color::srgb(0.028, 0.062, 0.082),
        metallic: 0.22,
        perceptual_roughness: 0.72,
        reflectance: 0.42,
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
        base_color: Color::srgba(0.2, 0.52, 0.62, 0.2),
        emissive: LinearRgba::rgb(0.006, 0.03, 0.04),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let grid_major = materials.add(StandardMaterial {
        base_color: Color::srgba(0.28, 0.78, 0.78, 0.34),
        emissive: LinearRgba::rgb(0.012, 0.055, 0.06),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let inlay = materials.add(StandardMaterial {
        base_color: Color::srgb(0.055, 0.21, 0.25),
        emissive: LinearRgba::rgb(0.045, 0.19, 0.2),
        metallic: 0.5,
        perceptual_roughness: 0.32,
        ..default()
    });
    // 设备安全作业区：可见边界让拖动范围始终可预期，避免把设备拖出平台。
    let safe_edge = materials.add(StandardMaterial {
        base_color: Color::srgba(0.96, 0.7, 0.3, 0.86),
        emissive: LinearRgba::rgb(0.22, 0.11, 0.025),
        metallic: 0.35,
        perceptual_roughness: 0.34,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let safe_corner = materials.add(StandardMaterial {
        base_color: Color::srgba(0.36, 0.9, 0.86, 0.92),
        emissive: LinearRgba::rgb(0.04, 0.2, 0.18),
        metallic: 0.4,
        perceptual_roughness: 0.3,
        alpha_mode: AlphaMode::Blend,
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

    let safe_half = 13.5;
    let safe_span = safe_half * 2.0;
    for (size, translation) in [
        (
            Vec3::new(safe_span, 0.018, 0.06),
            Vec3::new(0.0, -0.002, -safe_half),
        ),
        (
            Vec3::new(safe_span, 0.018, 0.06),
            Vec3::new(0.0, -0.002, safe_half),
        ),
        (
            Vec3::new(0.06, 0.018, safe_span),
            Vec3::new(-safe_half, -0.002, 0.0),
        ),
        (
            Vec3::new(0.06, 0.018, safe_span),
            Vec3::new(safe_half, -0.002, 0.0),
        ),
    ] {
        commands.spawn((
            HmiScreenContent,
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(safe_edge.clone()),
            Transform::from_translation(translation),
            Pickable::IGNORE,
        ));
    }
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            for (size, position) in [
                (
                    Vec3::new(1.5, 0.024, 0.11),
                    Vec3::new(sx * (safe_half - 0.75), 0.002, sz * safe_half),
                ),
                (
                    Vec3::new(0.11, 0.024, 1.5),
                    Vec3::new(sx * safe_half, 0.002, sz * (safe_half - 0.75)),
                ),
            ] {
                commands.spawn((
                    HmiScreenContent,
                    Mesh3d(meshes.add(Cuboid::from_size(size))),
                    MeshMaterial3d(safe_corner.clone()),
                    Transform::from_translation(position),
                    Pickable::IGNORE,
                ));
            }
        }
    }

    // 暖白主光负责体积和阴影，冷青补光勾出金属边缘，两盏点光提供细微环境色。
    commands.spawn((
        HmiScreenContent,
        DirectionalLight {
            color: Color::srgb(0.92, 0.95, 1.0),
            illuminance: 10_200.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-6.0, 11.0, 7.0).looking_at(Vec3::new(0.0, 0.8, 0.0), Vec3::Y),
    ));
    commands.spawn((
        HmiScreenContent,
        DirectionalLight {
            color: Color::srgb(0.42, 0.78, 0.92),
            illuminance: 3_200.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(8.0, 6.0, -5.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        HmiScreenContent,
        PointLight {
            color: Color::srgb(0.26, 0.86, 0.94),
            intensity: 112_000.0,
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
            intensity: 54_000.0,
            range: 16.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(6.0, 3.0, -4.0),
    ));
}
