use super::glb::{commands_add_blades, spawn_rotor_group};
use super::piping::spawn_detail_part;
use super::*;

pub(super) fn spawn_ahu(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: [f32; 3],
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let [width, height, depth] = size;
    let base = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(width, height, depth),
        base,
        &node.id,
        Transform::default(),
        &mut visual.materials,
    );
    let trim = Color::srgb(0.08, 0.19, 0.22);
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 1.04, 0.13, depth * 1.04),
        trim,
        Transform::from_xyz(0.0, height * 0.5 + 0.08, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 1.02, 0.06, depth * 1.02),
        Color::srgb(0.045, 0.11, 0.13),
        Transform::from_xyz(0.0, -height * 0.5 + 0.02, 0.0),
    );
    for z in [-depth * 0.37, depth * 0.37] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(width * 0.94, 0.14, 0.16),
            Color::srgb(0.05, 0.13, 0.15),
            Transform::from_xyz(0.0, -height * 0.5 - 0.06, z),
        );
    }
    for y in [height * 0.18, -height * 0.18] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(width * 0.98, 0.03, 0.035),
            Color::srgb(0.065, 0.16, 0.18),
            Transform::from_xyz(0.0, y, depth * 0.5 + 0.015),
        );
    }
    for x in [-width * 0.38, width * 0.38] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(0.03, height * 0.56, 0.035),
            Color::srgb(0.065, 0.16, 0.18),
            Transform::from_xyz(x, 0.0, depth * 0.5 + 0.015),
        );
    }
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(0.04, height * 0.42, depth * 0.56),
        Color::srgb(0.035, 0.095, 0.11),
        Transform::from_xyz(-width * 0.5 - 0.015, -height * 0.02, 0.0),
    );
    for index in 0..7 {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(0.06, height * 0.012, depth * 0.48),
            Color::srgb(0.2, 0.48, 0.51),
            Transform::from_xyz(
                -width * 0.5 - 0.03,
                -height * 0.17 + index as f32 * height * 0.05,
                0.0,
            ),
        );
    }

    let fan_y = height * 0.12;
    let fan_x = width * 0.22;
    let fan_radius = height * 0.16;
    for x in [-fan_x, fan_x] {
        let housing = standard_material(materials, Color::srgb(0.07, 0.15, 0.17));
        spawn_part(
            parent,
            meshes,
            Cylinder::new(fan_radius, 0.12),
            housing,
            &node.id,
            Transform::from_xyz(x, fan_y, depth * 0.5 + 0.07)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            &mut visual.materials,
        );
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Torus::new(fan_radius * 0.96, fan_radius * 1.14),
            Color::srgb(0.24, 0.56, 0.58),
            Transform::from_xyz(x, fan_y, depth * 0.5 + 0.1)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        );
        let rotor = spawn_rotor_group(parent, x, fan_y, depth * 0.5 + 0.16);
        commands_add_blades(
            parent,
            meshes,
            materials,
            rotor,
            fan_radius * 0.72,
            &node.id,
            RotorAxis::LocalZ,
        );
        visual.rotors.push(rotor);
        for (inner, outer) in [
            (fan_radius * 0.62, fan_radius * 0.7),
            (fan_radius * 0.9, fan_radius * 0.98),
        ] {
            spawn_detail_part(
                parent,
                meshes,
                materials,
                &node.id,
                Torus::new(inner, outer),
                Color::srgb(0.16, 0.4, 0.43),
                Transform::from_xyz(x, fan_y, depth * 0.5 + 0.23)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            );
        }
        for angle in [
            0.0_f32,
            std::f32::consts::FRAC_PI_4,
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::FRAC_PI_4 * 3.0,
        ] {
            spawn_detail_part(
                parent,
                meshes,
                materials,
                &node.id,
                Cuboid::new(fan_radius * 1.94, 0.022, 0.022),
                Color::srgb(0.16, 0.4, 0.43),
                Transform::from_xyz(x, fan_y, depth * 0.5 + 0.235)
                    .with_rotation(Quat::from_rotation_z(angle)),
            );
        }
    }

    let door_y = -height * 0.28;
    let door_width = width * 0.3;
    let door_height = height * 0.24;
    for x in [-width * 0.25, width * 0.25] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(door_width, door_height, 0.045),
            Color::srgb(0.065, 0.16, 0.18),
            Transform::from_xyz(x, door_y, depth * 0.5 + 0.03),
        );
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(door_width * 0.9, door_height * 0.86, 0.02),
            Color::srgb(0.08, 0.2, 0.22),
            Transform::from_xyz(x, door_y, depth * 0.5 + 0.055),
        );
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cylinder::new(0.022, height * 0.09),
            Color::srgb(0.4, 0.75, 0.76),
            Transform::from_xyz(
                x - x.signum() * door_width * 0.3,
                door_y,
                depth * 0.5 + 0.085,
            ),
        );
        for y in [door_y + door_height * 0.32, door_y - door_height * 0.32] {
            spawn_detail_part(
                parent,
                meshes,
                materials,
                &node.id,
                Cylinder::new(0.018, 0.05),
                Color::srgb(0.16, 0.4, 0.43),
                Transform::from_xyz(x + x.signum() * door_width * 0.4, y, depth * 0.5 + 0.065)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            );
        }
    }

    let panel_x = width * 0.4;
    let panel_y = -height * 0.02;
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.12, height * 0.1, 0.04),
        Color::srgb(0.03, 0.085, 0.1),
        Transform::from_xyz(panel_x, panel_y, depth * 0.5 + 0.03),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.08, height * 0.045, 0.02),
        Color::srgb(0.13, 0.43, 0.46),
        Transform::from_xyz(panel_x, panel_y + height * 0.012, depth * 0.5 + 0.055),
    );
    for (index, light) in [
        Color::srgb(0.2, 0.92, 0.8),
        Color::srgb(0.94, 0.7, 0.2),
        Color::srgb(0.26, 0.72, 0.95),
    ]
    .into_iter()
    .enumerate()
    {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cylinder::new(0.016, 0.02),
            light,
            Transform::from_xyz(
                panel_x + (index as f32 - 1.0) * width * 0.025,
                panel_y - height * 0.028,
                depth * 0.5 + 0.06,
            )
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        );
    }

    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(0.095, 0.035),
        Color::srgb(0.72, 0.84, 0.84),
        Transform::from_xyz(-width * 0.4, height * 0.05, depth * 0.5 + 0.03)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(0.012, 0.11, 0.02),
        Color::srgb(0.12, 0.32, 0.35),
        Transform::from_xyz(-width * 0.4 + 0.02, height * 0.07, depth * 0.5 + 0.052)
            .with_rotation(Quat::from_rotation_z(-0.5)),
    );

    for x in [-width * 0.28, width * 0.28] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(width * 0.16, 0.06, depth * 0.2),
            Color::srgb(0.1, 0.27, 0.3),
            Transform::from_xyz(x, height * 0.5 + 0.04, -depth * 0.12),
        );
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Cuboid::new(width * 0.12, 0.025, depth * 0.15),
            Color::srgb(0.03, 0.08, 0.095),
            Transform::from_xyz(x, height * 0.5 + 0.08, -depth * 0.12),
        );
    }
}
