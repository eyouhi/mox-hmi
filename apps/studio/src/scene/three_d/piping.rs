use super::kit::{PartKit, axis_rotation, flange, gauge, nameplate, part};
use super::*;

const FRAC_PI_2: f32 = std::f32::consts::FRAC_PI_2;
const TAU: f32 = std::f32::consts::TAU;

/// 沿 X 轴的水管：两端法兰、保温段、焊缝、流向箭头、压力表和排污阀。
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
    let kit = PartKit::new(materials);
    let radius = diameter * 0.5;
    let along_x = Quat::from_rotation_z(FRAC_PI_2);
    let pipe_material = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cylinder::new(radius, length),
        pipe_material,
        &node.id,
        Transform::from_rotation(along_x),
        &mut visual.materials,
    );

    for side in [-1.0_f32, 1.0] {
        flange(
            parent,
            meshes,
            &node.id,
            &kit,
            Vec3::new(side * length * 0.5, 0.0, 0.0),
            RotorAxis::LocalX,
            diameter * 0.74,
            0.07,
            8,
        );
    }

    // 保温段与两端的钢带。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(diameter * 0.64, length * 0.26),
        &kit.rubber,
        Transform::from_rotation(along_x),
    );
    for side in [-1.0_f32, 1.0] {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(diameter * 0.6, diameter * 0.68),
            &kit.steel,
            Transform::from_xyz(side * length * 0.13, 0.0, 0.0).with_rotation(along_x),
        );
    }

    // 焊缝。
    for x in [-length * 0.34, length * 0.34] {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(diameter * 0.48, diameter * 0.53),
            &kit.trim,
            Transform::from_xyz(x, 0.0, 0.0).with_rotation(along_x),
        );
    }

    // 流向箭头。
    let arrow_x = length * 0.24;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(length * 0.1, 0.012, diameter * 0.22),
        &kit.accent,
        Transform::from_xyz(arrow_x, radius + 0.004, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cone::new(diameter * 0.16, diameter * 0.3),
        &kit.accent,
        Transform::from_xyz(
            arrow_x + length * 0.05 + diameter * 0.15,
            radius + 0.004,
            0.0,
        )
        .with_rotation(Quat::from_rotation_z(-FRAC_PI_2)),
    );

    // 压力表与排污阀。
    let gauge_radius = (diameter * 0.3).max(0.05);
    gauge(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(-length * 0.24, radius + gauge_radius * 1.1, 0.0),
        gauge_radius,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(diameter * 0.1, 0.1),
        &kit.trim,
        Transform::from_xyz(0.0, -diameter * 0.55, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(diameter * 0.07, 0.06),
        &kit.steel,
        Transform::from_xyz(0.0, -diameter * 0.63, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(diameter * 0.5, diameter * 0.05, diameter * 0.08),
        &kit.led_red,
        Transform::from_xyz(0.0, -diameter * 0.68, 0.0),
    );
}

/// 沿 X 轴的矩形风管：法兰、加强筋、检修口、气流箭头和风量调节手柄。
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
    let kit = PartKit::new(materials);
    let duct_height = diameter * 0.9;
    let duct_depth = diameter * 0.72;
    let top = duct_height * 0.5;
    let front = duct_depth * 0.5;
    let duct_material = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(length, duct_height, duct_depth),
        duct_material,
        &node.id,
        Transform::default(),
        &mut visual.materials,
    );

    let along_x = axis_rotation(RotorAxis::LocalX);
    for side in [-1.0_f32, 1.0] {
        let x = side * length * 0.5;
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.06, duct_height + 0.1, duct_depth + 0.1),
            &kit.steel,
            Transform::from_xyz(x, 0.0, 0.0),
        );
        for y in [-top, 0.0, top] {
            for z in [-front, front] {
                part(
                    parent,
                    meshes,
                    &node.id,
                    Cylinder::new(diameter * 0.03, 0.11).mesh().resolution(6),
                    &kit.accent,
                    Transform::from_xyz(x, y, z).with_rotation(along_x),
                );
            }
        }
        for z in [-front * 0.34, front * 0.34] {
            for y in [-top, top] {
                part(
                    parent,
                    meshes,
                    &node.id,
                    Cylinder::new(diameter * 0.03, 0.11).mesh().resolution(6),
                    &kit.accent,
                    Transform::from_xyz(x, y, z).with_rotation(along_x),
                );
            }
        }
    }

    for x in [-length * 0.25, length * 0.25] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.04, duct_height + 0.04, duct_depth + 0.04),
            &kit.trim,
            Transform::from_xyz(x, 0.0, 0.0),
        );
    }
    for y in [-top, top] {
        for z in [-front, front] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(length * 0.98, 0.03, 0.03),
                &kit.accent,
                Transform::from_xyz(0.0, y, z),
            );
        }
    }

    // 检修口：门板、锁扣和拉手。
    let hatch_x = -length * 0.14;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(length * 0.16, duct_height * 0.52, 0.02),
        &kit.trim,
        Transform::from_xyz(hatch_x, 0.0, front + 0.01),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(length * 0.14, duct_height * 0.42, 0.012),
        &kit.dark,
        Transform::from_xyz(hatch_x, 0.0, front + 0.022),
    );
    for side in [-1.0_f32, 1.0] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.02, duct_height * 0.12, 0.02),
            &kit.steel,
            Transform::from_xyz(hatch_x + side * length * 0.07, 0.0, front + 0.032),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.012, duct_height * 0.2),
        &kit.accent,
        Transform::from_xyz(hatch_x, 0.0, front + 0.045),
    );

    // 气流方向：两道指向 +X 的人字箭头。
    for x in [length * 0.14, length * 0.24] {
        for sign in [-1.0_f32, 1.0] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(duct_height * 0.22, 0.03, 0.012),
                &kit.accent,
                Transform::from_xyz(x, sign * duct_height * 0.071, front + 0.008)
                    .with_rotation(Quat::from_rotation_z(-sign * 0.7)),
            );
        }
    }

    // 风量调节手柄：刻度盘、扳手和胶球。
    let lever_x = length * 0.34;
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(diameter * 0.12, 0.02),
        &kit.steel,
        Transform::from_xyz(lever_x, top + 0.012, 0.0)
            .with_rotation(axis_rotation(RotorAxis::LocalZ)),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(diameter * 0.3, 0.02, 0.03),
        &kit.warning,
        Transform::from_xyz(lever_x + diameter * 0.1, top + 0.03, -diameter * 0.05)
            .with_rotation(Quat::from_rotation_y(0.5)),
    );
    part(
        parent,
        meshes,
        &node.id,
        Sphere::new(diameter * 0.045),
        &kit.rubber,
        Transform::from_xyz(lever_x + diameter * 0.23, top + 0.03, -diameter * 0.12),
    );
}

/// 手轮闸阀：阀体、阀盖、支架、阀杆和随开度转动的手轮。
pub(super) fn spawn_valve(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: f32,
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let kit = PartKit::new(materials);
    let along_x = axis_rotation(RotorAxis::LocalX);
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cylinder::new(size * 0.26, size * 0.72),
        body.clone(),
        &node.id,
        Transform::from_rotation(along_x),
        &mut visual.materials,
    );
    spawn_part(
        parent,
        meshes,
        Sphere::new(size * 0.33),
        body,
        &node.id,
        Transform::default(),
        &mut visual.materials,
    );
    for side in [-1.0_f32, 1.0] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(size * 0.16, size * 0.5),
            &kit.trim,
            Transform::from_xyz(side * size * 0.6, 0.0, 0.0).with_rotation(along_x),
        );
        flange(
            parent,
            meshes,
            &node.id,
            &kit,
            Vec3::new(side * size * 0.9, 0.0, 0.0),
            RotorAxis::LocalX,
            size * 0.28,
            size * 0.07,
            6,
        );
    }

    // 阀盖与螺栓圈。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(size * 0.24, size * 0.045),
        &kit.steel,
        Transform::from_xyz(0.0, size * 0.27, 0.0),
    );
    super::kit::bolt_ring(
        parent,
        meshes,
        &node.id,
        &kit.accent,
        Vec3::new(0.0, size * 0.27, 0.0),
        RotorAxis::LocalY,
        size * 0.2,
        size * 0.022,
        size * 0.07,
        6,
    );
    part(
        parent,
        meshes,
        &node.id,
        ConicalFrustum {
            radius_top: size * 0.11,
            radius_bottom: size * 0.2,
            height: size * 0.2,
        },
        &kit.trim,
        Transform::from_xyz(0.0, size * 0.39, 0.0),
    );

    // 支架、阀杆和开度标尺。
    for x in [-size * 0.09, size * 0.09] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(size * 0.025, size * 0.3),
            &kit.steel,
            Transform::from_xyz(x, size * 0.62, 0.0),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(size * 0.26, size * 0.045, size * 0.11),
        &kit.steel,
        Transform::from_xyz(0.0, size * 0.78, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(size * 0.035, size * 0.56),
        &kit.accent,
        Transform::from_xyz(0.0, size * 0.72, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(size * 0.05, size * 0.2, 0.01),
        &kit.steel,
        Transform::from_xyz(size * 0.09, size * 0.62, size * 0.03),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(size * 0.07, size * 0.02, 0.012),
        &kit.led_red,
        Transform::from_xyz(size * 0.09, size * 0.66, size * 0.04),
    );

    // 铭牌与底部排污口。
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(0.0, -size * 0.02, size * 0.335),
        size * 0.24,
        size * 0.1,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(size * 0.05, size * 0.14),
        &kit.copper,
        Transform::from_xyz(0.0, -size * 0.38, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(size * 0.09, size * 0.03),
        &kit.accent,
        Transform::from_xyz(0.0, -size * 0.46, 0.0),
    );

    // 手轮：随阀门开度绕 Y 轴转动。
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
            let rim = standard_material(materials, Color::srgb(0.3, 0.7, 0.7));
            wheel_parent.spawn((
                Mesh3d(meshes.add(Torus::new(size * 0.25, size * 0.33))),
                MeshMaterial3d(wheel_material.clone()),
                HmiPickable {
                    node_id: node.id.clone(),
                },
            ));
            wheel_parent.spawn((
                Mesh3d(meshes.add(Torus::new(size * 0.12, size * 0.15))),
                MeshMaterial3d(wheel_material.clone()),
                HmiPickable {
                    node_id: node.id.clone(),
                },
            ));
            for index in 0..5 {
                let angle = index as f32 / 5.0 * TAU;
                wheel_parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(size * 0.6, size * 0.025, size * 0.035))),
                    MeshMaterial3d(rim.clone()),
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
            wheel_parent.spawn((
                Mesh3d(
                    meshes.add(
                        Cylinder::new(size * 0.045, size * 0.05)
                            .mesh()
                            .resolution(6),
                    ),
                ),
                MeshMaterial3d(kit.steel.clone()),
                Transform::from_xyz(0.0, size * 0.06, 0.0),
                HmiPickable {
                    node_id: node.id.clone(),
                },
            ));
        });
    visual.progress = Some(wheel);
}
