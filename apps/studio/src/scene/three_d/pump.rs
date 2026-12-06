use super::glb::{commands_add_blades, spawn_rotor_group};
use super::piping::{spawn_bolt_ring, spawn_detail_part};
use super::*;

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
    let base_y = -height * 0.45;
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.92, 0.12, depth * 0.72),
        Color::srgb(0.05, 0.14, 0.16),
        Transform::from_xyz(0.0, base_y, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.78, 0.03, depth * 0.58),
        Color::srgb(0.1, 0.27, 0.3),
        Transform::from_xyz(0.0, base_y + 0.075, 0.0),
    );
    for x in [-width * 0.34, width * 0.34] {
        for z in [-depth * 0.26, depth * 0.26] {
            spawn_detail_part(
                parent,
                meshes,
                materials,
                &node.id,
                Cylinder::new(0.034, 0.025),
                Color::srgb(0.34, 0.68, 0.7),
                Transform::from_xyz(x, base_y + 0.1, z),
            );
        }
    }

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
        Transform::from_xyz(volute_x, volute_y, 0.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        &mut visual.materials,
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Torus::new(volute_radius * 0.94, volute_radius * 1.06),
        Color::srgb(0.18, 0.42, 0.45),
        Transform::from_xyz(volute_x, volute_y, 0.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(volute_radius * 0.76, 0.05),
        Color::srgb(0.09, 0.23, 0.26),
        Transform::from_xyz(volute_x, volute_y, depth * 0.25)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    );
    spawn_bolt_ring(
        parent,
        meshes,
        materials,
        &node.id,
        Vec3::new(volute_x, volute_y, depth * 0.28),
        RotorAxis::LocalZ,
        volute_radius * 0.62,
        0.02,
        0.03,
        6,
        Color::srgb(0.34, 0.68, 0.7),
    );

    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(height * 0.13, depth * 0.3),
        Color::srgb(0.14, 0.34, 0.37),
        Transform::from_xyz(volute_x, volute_y, depth * 0.45)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(height * 0.19, 0.05),
        Color::srgb(0.28, 0.58, 0.6),
        Transform::from_xyz(volute_x, volute_y, depth * 0.61)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    );
    spawn_bolt_ring(
        parent,
        meshes,
        materials,
        &node.id,
        Vec3::new(volute_x, volute_y, depth * 0.64),
        RotorAxis::LocalZ,
        height * 0.14,
        0.018,
        0.03,
        4,
        Color::srgb(0.34, 0.68, 0.7),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(height * 0.11, height * 0.22),
        Color::srgb(0.14, 0.34, 0.37),
        Transform::from_xyz(volute_x, volute_y + volute_radius + height * 0.1, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(height * 0.17, 0.045),
        Color::srgb(0.28, 0.58, 0.6),
        Transform::from_xyz(volute_x, volute_y + volute_radius + height * 0.22, 0.0),
    );

    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.22, height * 0.18, depth * 0.26),
        Color::srgb(0.06, 0.16, 0.18),
        Transform::from_xyz(-width * 0.24, base_y + height * 0.09, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.24, height * 0.24, depth * 0.26),
        Color::srgb(0.06, 0.16, 0.18),
        Transform::from_xyz(width * 0.22, base_y + height * 0.12, 0.0),
    );

    let motor_x = width * 0.22;
    let motor_radius = height * 0.22;
    let motor_length = width * 0.36;
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(motor_radius, motor_length),
        Color::srgb(0.1, 0.27, 0.3),
        Transform::from_xyz(motor_x, volute_y, 0.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );
    for index in 0..5 {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Torus::new(motor_radius * 0.96, motor_radius * 1.12),
            Color::srgb(0.16, 0.38, 0.42),
            Transform::from_xyz(
                motor_x - motor_length * 0.36 + index as f32 * motor_length * 0.18,
                volute_y,
                0.0,
            )
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        );
    }
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.12, height * 0.11, depth * 0.14),
        Color::srgb(0.05, 0.13, 0.15),
        Transform::from_xyz(motor_x, volute_y + motor_radius + height * 0.04, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.14, height * 0.24, depth * 0.24),
        Color::srgb(0.16, 0.38, 0.42),
        Transform::from_xyz(-width * 0.06, volute_y, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(height * 0.055, width * 0.08),
        Color::srgb(0.4, 0.75, 0.76),
        Transform::from_xyz(width * 0.47, volute_y, 0.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );
    let rotor = spawn_rotor_group(parent, width * 0.47, volute_y, 0.0);
    commands_add_blades(
        parent,
        meshes,
        materials,
        rotor,
        height * 0.14,
        &node.id,
        RotorAxis::LocalX,
    );
    visual.rotors.push(rotor);
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Torus::new(height * 0.17, height * 0.2),
        Color::srgb(0.2, 0.48, 0.51),
        Transform::from_xyz(width * 0.49, volute_y, 0.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );

    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(0.065, 0.035),
        Color::srgb(0.72, 0.84, 0.84),
        Transform::from_xyz(
            volute_x + height * 0.2,
            volute_y + height * 0.24,
            depth * 0.18,
        )
        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(0.01, 0.075, 0.02),
        Color::srgb(0.12, 0.32, 0.35),
        Transform::from_xyz(
            volute_x + height * 0.21,
            volute_y + height * 0.255,
            depth * 0.2,
        )
        .with_rotation(Quat::from_rotation_z(-0.55)),
    );
}
