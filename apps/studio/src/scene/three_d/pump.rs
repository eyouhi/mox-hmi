use super::glb::{commands_add_blades, spawn_rotor_group};
use super::kit::{PartKit, axis_rotation, bolt_ring, flange, gauge, nameplate, part};
use super::*;

/// 卧式端吸离心泵：底座、蜗壳、吸入口、吐出管、轴承箱、联轴器护罩和带风罩的电机。
pub(super) fn spawn_pump(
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
    let base_y = -height * 0.45;
    let along_x = axis_rotation(RotorAxis::LocalX);
    let along_z = axis_rotation(RotorAxis::LocalZ);

    // 底座与地脚螺栓。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.92, 0.12, depth * 0.72),
        &kit.dark,
        Transform::from_xyz(0.0, base_y, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.78, 0.03, depth * 0.58),
        &kit.trim,
        Transform::from_xyz(0.0, base_y + 0.075, 0.0),
    );
    for x in [-width * 0.38, 0.0, width * 0.38] {
        for z in [-depth * 0.28, depth * 0.28] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(0.034, 0.04).mesh().resolution(6),
                &kit.steel,
                Transform::from_xyz(x, base_y + 0.1, z),
            );
        }
    }

    // 蜗壳、轮缘和前盖。
    let body = standard_material(materials, hex_color(color));
    let volute_x = -width * 0.24;
    let volute_y = height * 0.06;
    let volute_radius = height * 0.3;
    let volute_length = width * 0.24;
    spawn_part(
        parent,
        meshes,
        Cylinder::new(volute_radius, volute_length),
        body,
        &node.id,
        Transform::from_xyz(volute_x, volute_y, 0.0).with_rotation(along_x),
        &mut visual.materials,
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(volute_radius * 0.94, volute_radius * 1.06),
        &kit.accent,
        Transform::from_xyz(volute_x, volute_y, 0.0).with_rotation(along_x),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(volute_radius * 0.76, 0.05),
        &kit.trim,
        Transform::from_xyz(volute_x, volute_y, depth * 0.25).with_rotation(along_z),
    );
    bolt_ring(
        parent,
        meshes,
        &node.id,
        &kit.steel,
        Vec3::new(volute_x, volute_y, depth * 0.28),
        RotorAxis::LocalZ,
        volute_radius * 0.62,
        0.02,
        0.04,
        8,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.03, 0.05),
        &kit.steel,
        Transform::from_xyz(volute_x, volute_y - volute_radius - 0.01, 0.0),
    );

    // 吸入口：短管、橡胶软接和法兰。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.13, depth * 0.3),
        &kit.trim,
        Transform::from_xyz(volute_x, volute_y, depth * 0.45).with_rotation(along_z),
    );
    for z in [depth * 0.47, depth * 0.53] {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(height * 0.13, height * 0.165),
            &kit.rubber,
            Transform::from_xyz(volute_x, volute_y, z).with_rotation(along_z),
        );
    }
    flange(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(volute_x, volute_y, depth * 0.62),
        RotorAxis::LocalZ,
        height * 0.2,
        0.05,
        6,
    );

    // 吐出管与法兰。
    let discharge_y = volute_y + volute_radius;
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.11, height * 0.22),
        &kit.trim,
        Transform::from_xyz(volute_x, discharge_y + height * 0.1, 0.0),
    );
    flange(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(volute_x, discharge_y + height * 0.22, 0.0),
        RotorAxis::LocalY,
        height * 0.17,
        0.045,
        6,
    );

    // 泵脚、轴承箱和联轴器护罩。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.22, height * 0.18, depth * 0.26),
        &kit.dark,
        Transform::from_xyz(-width * 0.24, base_y + height * 0.09, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.1, width * 0.14),
        &kit.trim,
        Transform::from_xyz(-width * 0.09, volute_y, 0.0).with_rotation(along_x),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.1, height * 0.3, depth * 0.3),
        &kit.warning,
        Transform::from_xyz(0.0, volute_y, 0.0),
    );
    for index in 0..3 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.07, 0.012, 0.012),
            &kit.dark,
            Transform::from_xyz(
                0.0,
                volute_y - height * 0.08 + index as f32 * height * 0.08,
                depth * 0.152,
            ),
        );
    }

    // 电机：底座、散热筋、接线盒、线缆管和吊环。
    let motor_x = width * 0.22;
    let motor_radius = height * 0.22;
    let motor_length = width * 0.36;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.24, height * 0.24, depth * 0.26),
        &kit.dark,
        Transform::from_xyz(width * 0.22, base_y + height * 0.12, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(motor_radius, motor_length),
        &kit.trim,
        Transform::from_xyz(motor_x, volute_y, 0.0).with_rotation(along_x),
    );
    for index in 0..7 {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(motor_radius * 0.97, motor_radius * 1.1),
            &kit.dark,
            Transform::from_xyz(
                motor_x - motor_length * 0.42 + index as f32 * motor_length * 0.14,
                volute_y,
                0.0,
            )
            .with_rotation(along_x),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.12, height * 0.11, depth * 0.14),
        &kit.dark,
        Transform::from_xyz(motor_x, volute_y + motor_radius + height * 0.04, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.018, height * 0.34),
        &kit.rubber,
        Transform::from_xyz(
            motor_x + width * 0.075,
            volute_y + motor_radius * 0.3,
            depth * 0.08,
        ),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(0.035, 0.055),
        &kit.steel,
        Transform::from_xyz(
            motor_x - motor_length * 0.3,
            volute_y + motor_radius + 0.05,
            0.0,
        )
        .with_rotation(along_z),
    );
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(motor_x, volute_y, motor_radius + 0.012),
        motor_length * 0.4,
        motor_radius * 0.45,
    );

    // 风罩与冷却风扇。
    let cowl_x = motor_x + motor_length * 0.5 + width * 0.03;
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(motor_radius * 0.94, width * 0.06),
        &kit.dark,
        Transform::from_xyz(cowl_x, volute_y, 0.0).with_rotation(along_x),
    );
    let rotor = spawn_rotor_group(parent, cowl_x + width * 0.05, volute_y, 0.0);
    commands_add_blades(
        parent,
        meshes,
        rotor,
        &kit,
        motor_radius * 0.85,
        &node.id,
        RotorAxis::LocalX,
        6,
    );
    visual.rotors.push(rotor);
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(motor_radius * 0.9, motor_radius * 1.0),
        &kit.accent,
        Transform::from_xyz(cowl_x + width * 0.06, volute_y, 0.0).with_rotation(along_x),
    );

    // 压力表与接头。
    let gauge_position = Vec3::new(
        volute_x + height * 0.2,
        volute_y + height * 0.24,
        depth * 0.18,
    );
    gauge(parent, meshes, &node.id, &kit, gauge_position, 0.065);
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.015, 0.1),
        &kit.copper,
        Transform::from_xyz(
            gauge_position.x,
            gauge_position.y - 0.075,
            gauge_position.z - 0.05,
        )
        .with_rotation(along_z),
    );
}
