use super::glb::{commands_add_blades, spawn_rotor_group};
use super::kit::{
    PartKit, axis_rotation, bolt_ring, control_panel, nameplate, part, spring_isolator,
};
use super::*;

const PI: f32 = std::f32::consts::PI;

/// 箱式轴流风机：框架、喇叭口、叶轮、防护网、电机、出口风阀和减振底座。
pub(super) fn spawn_fan(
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
    let housing_height = height * 0.78;
    let housing_y = height * 0.03;
    let top = housing_y + housing_height * 0.5;
    let bottom = housing_y - housing_height * 0.5;
    let front = depth * 0.46;
    let back = -depth * 0.46;
    let side = width * 0.48;
    let along_x = axis_rotation(RotorAxis::LocalX);
    let along_z = axis_rotation(RotorAxis::LocalZ);

    let housing = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(side * 2.0, housing_height, front * 2.0),
        housing,
        &node.id,
        Transform::from_xyz(0.0, housing_y, 0.0),
        &mut visual.materials,
    );

    // 框架：四角立柱与上下横梁。
    for x in [-side, side] {
        for z in [-front, front] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.07, housing_height + 0.04, 0.07),
                &kit.dark,
                Transform::from_xyz(x, housing_y, z),
            );
        }
    }
    for y in [top, bottom] {
        for z in [-front, front] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(side * 2.0, 0.06, 0.07),
                &kit.dark,
                Transform::from_xyz(0.0, y, z),
            );
        }
        for x in [-side, side] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.07, 0.06, front * 2.0),
                &kit.dark,
                Transform::from_xyz(x, y, 0.0),
            );
        }
    }

    // 顶部接线箱与吊环。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.46, 0.16, depth * 0.28),
        &kit.trim,
        Transform::from_xyz(0.0, top + 0.08, -depth * 0.08),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.54, 0.045, depth * 0.36),
        &kit.accent,
        Transform::from_xyz(0.0, top + 0.18, -depth * 0.08),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.38, 0.02, depth * 0.2),
        &kit.dark,
        Transform::from_xyz(0.0, top + 0.21, -depth * 0.08),
    );
    for x in [-width * 0.4, width * 0.4] {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(0.05, 0.08),
            &kit.steel,
            Transform::from_xyz(x, top + 0.07, 0.0).with_rotation(along_z),
        );
    }

    // 进风喇叭口：法兰盘、螺栓圈、喇叭口和轮缘。
    let inlet_radius = height * 0.3;
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(inlet_radius * 1.42, 0.03),
        &kit.trim,
        Transform::from_xyz(0.0, housing_y, front + 0.015).with_rotation(along_z),
    );
    bolt_ring(
        parent,
        meshes,
        &node.id,
        &kit.accent,
        Vec3::new(0.0, housing_y, front + 0.03),
        RotorAxis::LocalZ,
        inlet_radius * 1.3,
        0.022,
        0.05,
        8,
    );
    part(
        parent,
        meshes,
        &node.id,
        ConicalFrustum {
            radius_top: inlet_radius * 1.18,
            radius_bottom: inlet_radius * 1.02,
            height: 0.14,
        },
        &kit.dark,
        Transform::from_xyz(0.0, housing_y, front + 0.09).with_rotation(along_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(inlet_radius * 1.1, inlet_radius * 1.24),
        &kit.steel,
        Transform::from_xyz(0.0, housing_y, front + 0.16).with_rotation(along_z),
    );

    let rotor = spawn_rotor_group(parent, 0.0, housing_y, front + 0.2);
    commands_add_blades(
        parent,
        meshes,
        rotor,
        &kit,
        inlet_radius * 0.92,
        &node.id,
        RotorAxis::LocalZ,
        6,
    );
    visual.rotors.push(rotor);

    // 防护网：两道同心环、八根辐条和中心罩。
    for (inner, outer) in [
        (inlet_radius * 0.5, inlet_radius * 0.55),
        (inlet_radius * 0.86, inlet_radius * 0.91),
    ] {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(inner, outer),
            &kit.accent,
            Transform::from_xyz(0.0, housing_y, front + 0.27).with_rotation(along_z),
        );
    }
    for index in 0..4 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(inlet_radius * 2.5, 0.022, 0.022),
            &kit.accent,
            Transform::from_xyz(0.0, housing_y, front + 0.285)
                .with_rotation(Quat::from_rotation_z(index as f32 / 4.0 * PI)),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Sphere::new(inlet_radius * 0.2),
        &kit.steel,
        Transform::from_xyz(0.0, housing_y, front + 0.29),
    );

    // 侧面电机：散热筋、端盖、接线盒和支架。
    let motor_x = side + width * 0.1;
    let motor_z = -depth * 0.06;
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.09, width * 0.16),
        &kit.trim,
        Transform::from_xyz(motor_x, housing_y, motor_z).with_rotation(along_x),
    );
    for index in 0..5 {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(height * 0.09, height * 0.112),
            &kit.dark,
            Transform::from_xyz(
                motor_x - width * 0.06 + index as f32 * width * 0.03,
                housing_y,
                motor_z,
            )
            .with_rotation(along_x),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Sphere::new(height * 0.09),
        &kit.steel,
        Transform::from_xyz(motor_x + width * 0.08, housing_y, motor_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.1, height * 0.07, depth * 0.1),
        &kit.dark,
        Transform::from_xyz(motor_x, housing_y + height * 0.11, motor_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.06, height * 0.2, depth * 0.2),
        &kit.trim,
        Transform::from_xyz(side + width * 0.02, housing_y, motor_z),
    );

    // 左侧检修门：门板、拉手和铰链。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(0.035, height * 0.3, depth * 0.42),
        &kit.trim,
        Transform::from_xyz(-side - 0.02, housing_y - height * 0.02, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.02, height * 0.1),
        &kit.accent,
        Transform::from_xyz(-side - 0.05, housing_y - height * 0.02, depth * 0.1),
    );
    for y in [housing_y + height * 0.1, housing_y - height * 0.14] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.018, 0.05),
            &kit.steel,
            Transform::from_xyz(-side - 0.04, y, -depth * 0.18).with_rotation(along_z),
        );
    }

    // 出风口：软接、法兰和风阀叶片。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.84, housing_height * 0.9, 0.04),
        &kit.rubber,
        Transform::from_xyz(0.0, housing_y, back - 0.02),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.8, housing_height * 0.84, 0.05),
        &kit.steel,
        Transform::from_xyz(0.0, housing_y, back - 0.06),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.7, housing_height * 0.72, 0.02),
        &kit.dark,
        Transform::from_xyz(0.0, housing_y, back - 0.09),
    );
    for index in 0..5 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.7, 0.03, 0.09),
            &kit.accent,
            Transform::from_xyz(
                0.0,
                housing_y - housing_height * 0.3 + index as f32 * housing_height * 0.15,
                back - 0.11,
            )
            .with_rotation(Quat::from_rotation_x(0.6)),
        );
    }

    // 底座：底板、滑橇和弹簧减振器。
    let base_y = -height * 0.5;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.84, 0.05, depth * 0.9),
        &kit.trim,
        Transform::from_xyz(0.0, bottom - 0.025, 0.0),
    );
    for z in [-depth * 0.34, depth * 0.34] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.92, 0.08, 0.1),
            &kit.dark,
            Transform::from_xyz(0.0, base_y + 0.04, z),
        );
    }
    let isolator_height = bottom - 0.05 - (base_y + 0.08);
    for x in [-width * 0.32, width * 0.32] {
        for z in [-depth * 0.34, depth * 0.34] {
            spring_isolator(
                parent,
                meshes,
                &node.id,
                &kit,
                Vec3::new(x, base_y + 0.08, z),
                isolator_height,
                0.05,
            );
        }
    }

    // 正面：就地控制箱和铭牌。
    control_panel(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(-side + width * 0.08, top - height * 0.07, front + 0.03),
        width * 0.12,
        height * 0.085,
    );
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(side - width * 0.1, bottom + height * 0.06, front + 0.012),
        width * 0.14,
        height * 0.045,
    );
}
