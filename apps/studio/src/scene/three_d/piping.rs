use super::*;

pub(super) fn spawn_pipe_3d(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    spec: PipeSpec,
    visual: &mut DeviceVisual,
) {
    let PipeSpec {
        length,
        diameter,
        color,
    } = spec;
    let pipe_material = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cylinder::new(diameter * 0.5, length),
        pipe_material.clone(),
        &node.id,
        Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        &mut visual.materials,
    );
    let flange = Color::srgb(0.1, 0.27, 0.3);
    for side in [-1.0_f32, 1.0] {
        let x = side * length * 0.5;
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cylinder::new(diameter * 0.68, 0.08),
            flange,
            Transform::from_xyz(x, 0.0, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        );
        spawn_bolt_ring(
            parent,
            meshes,
            materials,
            &node.id,
            Vec3::new(x, 0.0, 0.0),
            RotorAxis::LocalX,
            diameter * 0.54,
            diameter * 0.045,
            0.05,
            6,
            Color::srgb(0.3, 0.58, 0.6),
        );
    }
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(diameter * 0.62, 0.12),
        Color::srgb(0.12, 0.32, 0.35),
        Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );
    for x in [-length * 0.22, length * 0.22] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Torus::new(diameter * 0.47, diameter * 0.55),
            Color::srgb(0.16, 0.4, 0.43),
            Transform::from_xyz(x, 0.0, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        );
    }
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(diameter * 0.1, 0.1),
        Color::srgb(0.14, 0.34, 0.37),
        Transform::from_xyz(0.0, -diameter * 0.53, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Torus::new(diameter * 0.13, diameter * 0.19),
        Color::srgb(0.32, 0.64, 0.66),
        Transform::from_xyz(0.0, -diameter * 0.6, 0.0),
    );
}

pub(super) fn spawn_duct_3d(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    spec: PipeSpec,
    visual: &mut DeviceVisual,
) {
    let PipeSpec {
        length,
        diameter,
        color,
    } = spec;
    let duct_material = standard_material(materials, hex_color(color));
    let duct_height = diameter * 0.9;
    let duct_depth = diameter * 0.72;
    spawn_part(
        parent,
        meshes,
        Cuboid::new(length, duct_height, duct_depth),
        duct_material,
        &node.id,
        Transform::default(),
        &mut visual.materials,
    );
    let seam = Color::srgb(0.08, 0.2, 0.22);
    for side in [-1.0_f32, 1.0] {
        let x = side * length * 0.5;
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(0.07, diameter * 1.06, diameter * 0.86),
            seam,
            Transform::from_xyz(x, 0.0, 0.0),
        );
        for y in [-diameter * 0.4, diameter * 0.4] {
            for z in [-diameter * 0.3, diameter * 0.3] {
                spawn_detail_part(
                    parent,
                    meshes,
                    materials,
                    &node.id,
                    Cylinder::new(diameter * 0.04, 0.05),
                    Color::srgb(0.3, 0.58, 0.6),
                    Transform::from_xyz(x, y, z)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                );
            }
        }
    }
    for x in [-length * 0.3, 0.0, length * 0.3] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(0.045, diameter * 0.94, diameter * 0.76),
            seam,
            Transform::from_xyz(x, 0.0, 0.0),
        );
    }
    for y in [-duct_height * 0.5, duct_height * 0.5] {
        for z in [-duct_depth * 0.5, duct_depth * 0.5] {
            spawn_detail_part(
                parent,
                meshes,
                materials,
                &node.id,
                Cuboid::new(length * 0.98, 0.035, 0.035),
                Color::srgb(0.12, 0.32, 0.35),
                Transform::from_xyz(0.0, y, z),
            );
        }
    }
}

pub(super) fn spawn_valve(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: f32,
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cylinder::new(size * 0.28, size * 0.8),
        body,
        &node.id,
        Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        &mut visual.materials,
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Torus::new(size * 0.27, size * 0.32),
        Color::srgb(0.18, 0.42, 0.45),
        Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );
    for side in [-1.0_f32, 1.0] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cylinder::new(size * 0.16, size * 0.55),
            Color::srgb(0.16, 0.38, 0.42),
            Transform::from_xyz(side * size * 0.65, 0.0, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        );
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cylinder::new(size * 0.25, size * 0.06),
            Color::srgb(0.32, 0.64, 0.66),
            Transform::from_xyz(side * size * 0.93, 0.0, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        );
        spawn_bolt_ring(
            parent,
            meshes,
            materials,
            &node.id,
            Vec3::new(side * size * 0.97, 0.0, 0.0),
            RotorAxis::LocalX,
            size * 0.18,
            size * 0.025,
            size * 0.035,
            4,
            Color::srgb(0.45, 0.78, 0.79),
        );
    }
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        ConicalFrustum {
            radius_top: size * 0.1,
            radius_bottom: size * 0.18,
            height: size * 0.18,
        },
        Color::srgb(0.16, 0.4, 0.43),
        Transform::from_xyz(0.0, size * 0.37, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(size * 0.045, size * 0.7),
        Color::srgb(0.32, 0.64, 0.66),
        Transform::from_xyz(0.0, size * 0.62, 0.0),
    );

    let wheel_material = standard_material(materials, Color::srgb(0.26, 0.82, 0.79));
    let wheel = parent
        .spawn((
            Transform::from_xyz(0.0, size, 0.0),
            HmiProgressTarget {
                base_rotation: Quat::IDENTITY,
            },
            Visibility::Inherited,
        ))
        .id();
    visual.materials.push(wheel_material.clone());
    parent
        .commands()
        .entity(wheel)
        .with_children(|wheel_parent| {
            wheel_parent.spawn((
                Mesh3d(meshes.add(Torus::new(size * 0.24, size * 0.33))),
                MeshMaterial3d(wheel_material.clone()),
                HmiPickable {
                    node_id: node.id.clone(),
                },
            ));
            let spoke = standard_material(materials, Color::srgb(0.3, 0.7, 0.7));
            for angle in [0.0_f32, 2.094, 4.188] {
                wheel_parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(size * 0.6, size * 0.025, size * 0.035))),
                    MeshMaterial3d(spoke.clone()),
                    Transform::from_rotation(Quat::from_rotation_y(angle)),
                    HmiPickable {
                        node_id: node.id.clone(),
                    },
                ));
            }
            wheel_parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(size * 0.09, size * 0.08))),
                MeshMaterial3d(standard_material(materials, Color::srgb(0.37, 0.84, 0.8))),
                HmiPickable {
                    node_id: node.id.clone(),
                },
            ));
        });
    visual.progress = Some(wheel);
}

pub(super) fn spawn_detail_part(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node_id: &str,
    mesh: impl Into<Mesh>,
    color: Color,
    transform: Transform,
) -> Entity {
    parent
        .spawn((
            Mesh3d(meshes.add(mesh.into())),
            MeshMaterial3d(standard_material(materials, color)),
            transform,
            HmiPickable {
                node_id: node_id.to_string(),
            },
        ))
        .id()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_bolt_ring(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node_id: &str,
    center: Vec3,
    axis: RotorAxis,
    ring_radius: f32,
    bolt_radius: f32,
    bolt_length: f32,
    count: usize,
    color: Color,
) {
    let rotation = match axis {
        RotorAxis::LocalX => Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        RotorAxis::LocalY => Quat::IDENTITY,
        RotorAxis::LocalZ => Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
    };
    for index in 0..count {
        let angle = index as f32 / count as f32 * std::f32::consts::TAU;
        let offset = match axis {
            RotorAxis::LocalX => Vec3::new(0.0, angle.cos(), angle.sin()),
            RotorAxis::LocalY => Vec3::new(angle.cos(), 0.0, angle.sin()),
            RotorAxis::LocalZ => Vec3::new(angle.cos(), angle.sin(), 0.0),
        } * ring_radius;
        spawn_detail_part(
            parent,
            meshes,
            materials,
            node_id,
            Cylinder::new(bolt_radius, bolt_length),
            color,
            Transform::from_translation(center + offset).with_rotation(rotation),
        );
    }
}
