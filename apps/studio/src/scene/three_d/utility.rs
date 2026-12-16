use super::glb::{commands_add_blades, spawn_rotor_group};
use super::kit::{PartKit, axis_rotation, nameplate, part};
use super::*;

/// 风幕机：金属机壳、贯流风轮、出风栅格与状态灯带。
pub(super) fn spawn_air_curtain(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: [f32; 3],
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let [width, height, depth] = size;
    let kit = PartKit::new(materials);
    let along_x = axis_rotation(RotorAxis::LocalX);
    let facing_z = axis_rotation(RotorAxis::LocalZ);
    let body = standard_material(materials, hex_color(color));

    spawn_part(
        parent,
        meshes,
        Cuboid::new(width * 0.94, height * 0.82, depth * 0.86),
        body,
        &node.id,
        Transform::default(),
        &mut visual.materials,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 1.02, height * 0.12, depth * 1.02),
        &kit.steel,
        Transform::from_xyz(0.0, height * 0.43, 0.0),
    );
    for side in [-1.0_f32, 1.0] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(height * 0.31, 0.045),
            &kit.steel,
            Transform::from_xyz(side * width * 0.485, 0.0, 0.0).with_rotation(along_x),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.085, height * 0.18, depth * 0.72),
            &kit.dark,
            Transform::from_xyz(side * width * 0.32, height * 0.6, 0.0),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.018, height * 0.28),
            &kit.accent,
            Transform::from_xyz(side * width * 0.32, height * 0.66, 0.0),
        );
    }

    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.88, height * 0.11, depth * 0.64),
        &kit.dark,
        Transform::from_xyz(0.0, -height * 0.44, 0.0),
    );
    for index in 0..13 {
        let x = (index as f32 - 6.0) * width * 0.064;
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.012, height * 0.04, depth * 0.55),
            &kit.steel,
            Transform::from_xyz(x, -height * 0.49, 0.0).with_rotation(Quat::from_rotation_x(0.24)),
        );
    }

    for side in [-1.0_f32, 1.0] {
        let x = side * width * 0.3;
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(height * 0.28, 0.028),
            &kit.dark,
            Transform::from_xyz(x, 0.0, depth * 0.445).with_rotation(facing_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(height * 0.25, height * 0.31),
            &kit.accent,
            Transform::from_xyz(x, 0.0, depth * 0.47).with_rotation(facing_z),
        );
        let rotor = spawn_rotor_group(parent, x, 0.0, depth * 0.475);
        commands_add_blades(
            parent,
            meshes,
            rotor,
            &kit,
            height * 0.24,
            &node.id,
            RotorAxis::LocalZ,
            7,
        );
        visual.rotors.push(rotor);
    }

    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.82, height * 0.055, 0.018),
        &kit.screen,
        Transform::from_xyz(0.0, -height * 0.24, depth * 0.45),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.24, height * 0.23, 0.025),
        &kit.trim,
        Transform::from_xyz(width * 0.25, height * 0.16, depth * 0.445),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.15, height * 0.1, 0.018),
        &kit.screen,
        Transform::from_xyz(width * 0.25, height * 0.19, depth * 0.465),
    );
    for (index, led) in [&kit.led_green, &kit.led_amber, &kit.led_blue]
        .into_iter()
        .enumerate()
    {
        part(
            parent,
            meshes,
            &node.id,
            Sphere::new(height * 0.025),
            led,
            Transform::from_xyz(
                width * 0.19 + index as f32 * width * 0.055,
                height * 0.11,
                depth * 0.47,
            ),
        );
    }
}

/// 机房精密空调：落地机柜、顶部风机、正面回风格栅和显示屏。
pub(super) fn spawn_precision_ac(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: [f32; 3],
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let [width, height, depth] = size;
    let kit = PartKit::new(materials);
    let front = depth * 0.44;
    let along_z = axis_rotation(RotorAxis::LocalZ);
    let body = standard_material(materials, hex_color(color));

    for x in [-width * 0.34, width * 0.34] {
        for z in [-depth * 0.31, depth * 0.31] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(width * 0.055, height * 0.055),
                &kit.rubber,
                Transform::from_xyz(x, -height * 0.47, z),
            );
        }
    }
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.94, height * 0.07, depth * 0.9),
        &kit.dark,
        Transform::from_xyz(0.0, -height * 0.43, 0.0),
    );
    spawn_part(
        parent,
        meshes,
        Cuboid::new(width * 0.9, height * 0.78, depth * 0.84),
        body,
        &node.id,
        Transform::from_xyz(0.0, -height * 0.02, 0.0),
        &mut visual.materials,
    );

    // 正面检修门、屏幕、状态灯和回风格栅。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.76, height * 0.62, 0.028),
        &kit.trim,
        Transform::from_xyz(0.0, -height * 0.04, front + 0.012),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.36, height * 0.095, 0.022),
        &kit.dark,
        Transform::from_xyz(-width * 0.08, height * 0.21, front + 0.03),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.28, height * 0.062, 0.012),
        &kit.screen,
        Transform::from_xyz(-width * 0.08, height * 0.21, front + 0.045),
    );
    for (index, led) in [&kit.led_green, &kit.led_blue, &kit.led_amber]
        .into_iter()
        .enumerate()
    {
        part(
            parent,
            meshes,
            &node.id,
            Sphere::new(width * 0.024),
            led,
            Transform::from_xyz(
                width * 0.18 + index as f32 * width * 0.065,
                height * 0.21,
                front + 0.042,
            ),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.64, height * 0.27, 0.022),
        &kit.dark,
        Transform::from_xyz(0.0, -height * 0.22, front + 0.03),
    );
    for index in 0..9 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.59, height * 0.018, 0.03),
            &kit.steel,
            Transform::from_xyz(
                0.0,
                -height * 0.305 + index as f32 * height * 0.022,
                front + 0.048,
            ),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.032, height * 0.24, 0.036),
        &kit.steel,
        Transform::from_xyz(width * 0.31, -height * 0.03, front + 0.04),
    );
    for side in [-1.0_f32, 1.0] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.028, height * 0.58, depth * 0.12),
            &kit.dark,
            Transform::from_xyz(side * width * 0.43, -height * 0.06, depth * 0.18),
        );
        for index in 0..4 {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.018, height * 0.10, depth * 0.12),
                &kit.steel,
                Transform::from_xyz(
                    side * width * 0.452,
                    -height * 0.23 + index as f32 * height * 0.11,
                    depth * 0.18,
                ),
            );
        }
    }

    // 顶部冷凝风机与保护网。
    let fan_y = height * 0.43;
    let fan_radius = width * 0.29;
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(fan_radius * 1.12, 0.055),
        &kit.trim,
        Transform::from_xyz(0.0, fan_y, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(fan_radius * 0.92, 0.045),
        &kit.dark,
        Transform::from_xyz(0.0, fan_y + 0.04, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(fan_radius * 0.88, fan_radius * 1.06),
        &kit.steel,
        Transform::from_xyz(0.0, fan_y + 0.08, 0.0),
    );
    let rotor = spawn_rotor_group(parent, 0.0, fan_y + 0.08, 0.0);
    commands_add_blades(
        parent,
        meshes,
        rotor,
        &kit,
        fan_radius * 0.82,
        &node.id,
        RotorAxis::LocalY,
        7,
    );
    visual.rotors.push(rotor);
    for index in 0..4 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(fan_radius * 1.82, 0.016, 0.016),
            &kit.accent,
            Transform::from_xyz(0.0, fan_y + 0.12, 0.0).with_rotation(Quat::from_rotation_y(
                index as f32 * std::f32::consts::FRAC_PI_4,
            )),
        );
    }

    // 背侧冷媒/冷凝水接口。
    for (index, material) in [&kit.copper, &kit.trim].into_iter().enumerate() {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(width * 0.05, depth * 0.13),
            material,
            Transform::from_xyz(
                -width * 0.22 + index as f32 * width * 0.44,
                height * 0.08,
                -depth * 0.47,
            )
            .with_rotation(along_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(width * 0.065, width * 0.085),
            material,
            Transform::from_xyz(
                -width * 0.22 + index as f32 * width * 0.44,
                height * 0.08,
                -depth * 0.52,
            )
            .with_rotation(along_z),
        );
    }
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(width * 0.27, height * 0.34, front + 0.025),
        width * 0.16,
        height * 0.035,
    );
}

/// 卧式不锈钢水箱：胶囊筒体、加强箍、鞍座、爬梯、人孔和液位计。
pub(super) fn spawn_water_tank(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: [f32; 3],
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let [width, height, depth] = size;
    let kit = PartKit::new(materials);
    let along_x = axis_rotation(RotorAxis::LocalX);
    let radius = (height * 0.4).min(depth * 0.34);
    let tank_length = width * 0.52;
    let tank_y = height * 0.07;
    let body = metal_material(materials, hex_color(color));

    spawn_part(
        parent,
        meshes,
        Capsule3d::new(radius, tank_length),
        body,
        &node.id,
        Transform::from_xyz(0.0, tank_y, 0.0).with_rotation(along_x),
        &mut visual.materials,
    );
    for x in [-width * 0.26, 0.0, width * 0.26] {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(radius * 0.98, radius * 1.025),
            &kit.steel,
            Transform::from_xyz(x, tank_y, 0.0).with_rotation(along_x),
        );
    }

    // 鞍座与撬装底梁。
    for x in [-width * 0.25, width * 0.25] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.12, height * 0.25, depth * 0.72),
            &kit.trim,
            Transform::from_xyz(x, -height * 0.29, 0.0),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.17, height * 0.045, depth * 0.82),
            &kit.dark,
            Transform::from_xyz(x, -height * 0.445, 0.0),
        );
    }
    for z in [-depth * 0.32, depth * 0.32] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.84, height * 0.075, depth * 0.10),
            &kit.dark,
            Transform::from_xyz(0.0, -height * 0.455, z),
        );
    }

    // 顶部人孔与通气帽。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(radius * 0.42, height * 0.055),
        &kit.trim,
        Transform::from_xyz(width * 0.06, tank_y + radius * 0.98, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(radius * 0.33, radius * 0.44),
        &kit.steel,
        Transform::from_xyz(width * 0.06, tank_y + radius * 1.04, 0.0),
    );
    for index in 0..8 {
        let angle = index as f32 / 8.0 * std::f32::consts::TAU;
        part(
            parent,
            meshes,
            &node.id,
            Sphere::new(radius * 0.035),
            &kit.accent,
            Transform::from_xyz(
                width * 0.06 + angle.cos() * radius * 0.39,
                tank_y + radius * 1.055,
                angle.sin() * radius * 0.39,
            ),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(radius * 0.105, height * 0.18),
        &kit.steel,
        Transform::from_xyz(-width * 0.26, tank_y + radius * 1.08, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cone::new(radius * 0.18, height * 0.07),
        &kit.accent,
        Transform::from_xyz(-width * 0.26, tank_y + radius * 1.18, 0.0),
    );

    // 两端进出水口。
    for side in [-1.0_f32, 1.0] {
        let x = side * width * 0.46;
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(radius * 0.27, width * 0.10),
            &kit.trim,
            Transform::from_xyz(x, tank_y, 0.0).with_rotation(along_x),
        );
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(radius * 0.27, radius * 0.36),
            &kit.steel,
            Transform::from_xyz(side * width * 0.495, tank_y, 0.0).with_rotation(along_x),
        );
    }

    // 正面玻璃管液位计。
    let gauge_x = -width * 0.31;
    let gauge_z = depth * 0.4;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.035, height * 0.34, 0.03),
        &kit.dark,
        Transform::from_xyz(gauge_x, tank_y, gauge_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(width * 0.012, height * 0.31),
        &kit.glass,
        Transform::from_xyz(gauge_x, tank_y, gauge_z + 0.026),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(width * 0.012, height * 0.21),
        &kit.led_blue,
        Transform::from_xyz(gauge_x, tank_y - height * 0.04, gauge_z + 0.03),
    );
    for index in 0..5 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.028, 0.018, 0.018),
            &kit.steel,
            Transform::from_xyz(
                gauge_x + width * 0.026,
                tank_y - height * 0.14 + index as f32 * height * 0.07,
                gauge_z + 0.032,
            ),
        );
    }

    // 前侧爬梯。
    let ladder_x = width * 0.29;
    let ladder_z = depth * 0.44;
    for side in [-1.0_f32, 1.0] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(width * 0.012, height * 0.68),
            &kit.steel,
            Transform::from_xyz(ladder_x + side * width * 0.075, -height * 0.08, ladder_z),
        );
    }
    for index in 0..6 {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(width * 0.010, width * 0.15),
            &kit.steel,
            Transform::from_xyz(
                ladder_x,
                -height * 0.37 + index as f32 * height * 0.115,
                ladder_z,
            )
            .with_rotation(along_x),
        );
    }

    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(width * 0.08, tank_y - height * 0.08, depth * 0.34),
        width * 0.16,
        height * 0.055,
    );
}

/// 干式变压器：三相绕组、上下铁轭、拉杆、冷却风机与高压绝缘子。
pub(super) fn spawn_transformer(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: [f32; 3],
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let [width, height, depth] = size;
    let kit = PartKit::new(materials);
    let facing_z = axis_rotation(RotorAxis::LocalZ);
    let body = standard_material(materials, hex_color(color));
    let ceramic = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.89, 0.91),
        metallic: 0.08,
        perceptual_roughness: 0.2,
        ..default()
    });

    // 底座与防振垫。
    for z in [-depth * 0.33, depth * 0.33] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.9, height * 0.075, depth * 0.11),
            &kit.dark,
            Transform::from_xyz(0.0, -height * 0.44, z),
        );
    }
    for x in [-width * 0.34, width * 0.34] {
        for z in [-depth * 0.3, depth * 0.3] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(width * 0.045, height * 0.05),
                &kit.rubber,
                Transform::from_xyz(x, -height * 0.47, z),
            );
        }
    }

    // 上下铁轭与四角夹件。
    for y in [-height * 0.31, height * 0.31] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.8, height * 0.09, depth * 0.44),
            &kit.steel,
            Transform::from_xyz(0.0, y, 0.0),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.84, height * 0.035, depth * 0.15),
            &kit.trim,
            Transform::from_xyz(0.0, y, depth * 0.3),
        );
    }
    for x in [-width * 0.43, width * 0.43] {
        for z in [-depth * 0.28, depth * 0.28] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(width * 0.013, height * 0.78),
                &kit.steel,
                Transform::from_xyz(x, 0.0, z),
            );
            for y in [-height * 0.36, height * 0.36] {
                part(
                    parent,
                    meshes,
                    &node.id,
                    Cylinder::new(width * 0.03, height * 0.025),
                    &kit.accent,
                    Transform::from_xyz(x, y, z),
                );
            }
        }
    }

    // 三相绕组与层间散热环。
    for x in [-width * 0.25, 0.0, width * 0.25] {
        let coil_radius = width * 0.105;
        spawn_part(
            parent,
            meshes,
            Cylinder::new(coil_radius, height * 0.52),
            body.clone(),
            &node.id,
            Transform::from_xyz(x, 0.0, 0.0),
            &mut visual.materials,
        );
        for y in [-height * 0.26, height * 0.26] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(coil_radius * 1.17, height * 0.045),
                &kit.trim,
                Transform::from_xyz(x, y, 0.0),
            );
        }
        for index in 0..7 {
            part(
                parent,
                meshes,
                &node.id,
                Torus::new(coil_radius * 0.99, coil_radius * 1.12),
                &kit.copper,
                Transform::from_xyz(x, -height * 0.2 + index as f32 * height * 0.067, 0.0),
            );
        }
        for angle_index in 0..4 {
            let angle =
                angle_index as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(width * 0.015, height * 0.48, depth * 0.04),
                &kit.trim,
                Transform::from_xyz(
                    x + angle.cos() * coil_radius * 0.88,
                    0.0,
                    angle.sin() * coil_radius * 0.88,
                )
                .with_rotation(Quat::from_rotation_y(-angle)),
            );
        }
    }

    // 顶部高压绝缘子与铜排。
    for x in [-width * 0.25, 0.0, width * 0.25] {
        for z in [-depth * 0.11, depth * 0.11] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(width * 0.038, height * 0.14),
                &ceramic,
                Transform::from_xyz(x, height * 0.415, z),
            );
            for y in [height * 0.38, height * 0.42, height * 0.46] {
                part(
                    parent,
                    meshes,
                    &node.id,
                    Torus::new(width * 0.032, width * 0.05),
                    &ceramic,
                    Transform::from_xyz(x, y, z),
                );
            }
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(width * 0.012, height * 0.12),
                &kit.copper,
                Transform::from_xyz(x, height * 0.49, z),
            );
        }
    }

    // 正面两台横流冷却风机与防护网。
    for x in [-width * 0.2, width * 0.2] {
        let fan_radius = width * 0.12;
        let fan_z = depth * 0.3;
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(fan_radius * 0.94, 0.035),
            &kit.dark,
            Transform::from_xyz(x, -height * 0.07, fan_z - 0.025).with_rotation(facing_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(fan_radius * 0.86, fan_radius * 1.03),
            &kit.steel,
            Transform::from_xyz(x, -height * 0.07, fan_z + 0.015).with_rotation(facing_z),
        );
        let rotor = spawn_rotor_group(parent, x, -height * 0.07, fan_z + 0.025);
        commands_add_blades(
            parent,
            meshes,
            rotor,
            &kit,
            fan_radius * 0.8,
            &node.id,
            RotorAxis::LocalZ,
            6,
        );
        visual.rotors.push(rotor);
        for angle in [0.0_f32, std::f32::consts::FRAC_PI_2] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(fan_radius * 1.75, 0.014, 0.014),
                &kit.accent,
                Transform::from_xyz(x, -height * 0.07, fan_z + 0.05)
                    .with_rotation(Quat::from_rotation_z(angle)),
            );
        }
    }

    // 正面警示条、状态灯与铭牌。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.22, height * 0.035, 0.026),
        &kit.warning,
        Transform::from_xyz(-width * 0.25, height * 0.13, depth * 0.345),
    );
    for (index, led) in [&kit.led_green, &kit.led_amber, &kit.led_red]
        .into_iter()
        .enumerate()
    {
        part(
            parent,
            meshes,
            &node.id,
            Sphere::new(width * 0.018),
            led,
            Transform::from_xyz(
                width * 0.31 + index as f32 * width * 0.05,
                height * 0.13,
                depth * 0.35,
            ),
        );
    }
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(width * 0.25, -height * 0.25, depth * 0.35),
        width * 0.16,
        height * 0.045,
    );

    // 底部接线母排。
    for x in [-width * 0.25, 0.0, width * 0.25] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.06, height * 0.05, depth * 0.34),
            &kit.copper,
            Transform::from_xyz(x, -height * 0.37, 0.0),
        );
    }
}
