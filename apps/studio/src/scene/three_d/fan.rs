use super::glb::{commands_add_blades, spawn_rotor_group};
use super::piping::{spawn_bolt_ring, spawn_detail_part};
use super::*;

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
    let housing = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(width, height * 0.82, depth),
        housing,
        &node.id,
        Transform::default(),
        &mut visual.materials,
    );
    let trim = Color::srgb(0.07, 0.15, 0.17);
    for x in [-width * 0.49, width * 0.49] {
        for z in [-depth * 0.49, depth * 0.49] {
            spawn_detail_part(
                parent,
                meshes,
                materials,
                &node.id,
                Cuboid::new(0.07, height * 0.84, 0.07),
                trim,
                Transform::from_xyz(x, 0.0, z),
            );
        }
    }
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.46, 0.16, depth * 0.28),
        Color::srgb(0.08, 0.19, 0.22),
        Transform::from_xyz(0.0, height * 0.46, -depth * 0.08),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.54, 0.045, depth * 0.36),
        Color::srgb(0.16, 0.38, 0.42),
        Transform::from_xyz(0.0, height * 0.555, -depth * 0.08),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.38, 0.02, depth * 0.2),
        Color::srgb(0.035, 0.09, 0.105),
        Transform::from_xyz(0.0, height * 0.58, -depth * 0.08),
    );

    let inlet = standard_material(materials, Color::srgb(0.045, 0.11, 0.13));
    spawn_part(
        parent,
        meshes,
        Cylinder::new(height * 0.32, 0.08),
        inlet,
        &node.id,
        Transform::from_xyz(0.0, 0.0, depth * 0.5 + 0.05)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        &mut visual.materials,
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Torus::new(height * 0.3, height * 0.37),
        Color::srgb(0.24, 0.56, 0.58),
        Transform::from_xyz(0.0, 0.0, depth * 0.5 + 0.1)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    );
    spawn_bolt_ring(
        parent,
        meshes,
        materials,
        &node.id,
        Vec3::new(0.0, 0.0, depth * 0.5 + 0.11),
        RotorAxis::LocalZ,
        height * 0.39,
        0.022,
        0.035,
        8,
        Color::srgb(0.34, 0.68, 0.7),
    );
    let rotor = spawn_rotor_group(parent, 0.0, 0.0, depth * 0.5 + 0.14);
    commands_add_blades(
        parent,
        meshes,
        materials,
        rotor,
        height * 0.25,
        &node.id,
        RotorAxis::LocalZ,
    );
    visual.rotors.push(rotor);
    for (inner, outer) in [
        (height * 0.19, height * 0.22),
        (height * 0.27, height * 0.3),
    ] {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Torus::new(inner, outer),
            Color::srgb(0.16, 0.4, 0.43),
            Transform::from_xyz(0.0, 0.0, depth * 0.5 + 0.22)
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
            Cuboid::new(height * 0.62, 0.022, 0.022),
            Color::srgb(0.16, 0.4, 0.43),
            Transform::from_xyz(0.0, 0.0, depth * 0.5 + 0.235)
                .with_rotation(Quat::from_rotation_z(angle)),
        );
    }

    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(height * 0.09, width * 0.16),
        Color::srgb(0.1, 0.27, 0.3),
        Transform::from_xyz(width * 0.56, 0.0, -depth * 0.06)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    );
    for index in 0..3 {
        spawn_detail_part(
            parent,
            meshes,
            materials,
            &node.id,
            Torus::new(height * 0.095, height * 0.118),
            Color::srgb(0.16, 0.38, 0.42),
            Transform::from_xyz(
                width * 0.57 + index as f32 * width * 0.045,
                0.0,
                -depth * 0.06,
            )
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        );
    }
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(width * 0.1, height * 0.07, depth * 0.1),
        Color::srgb(0.05, 0.13, 0.15),
        Transform::from_xyz(width * 0.58, height * 0.11, -depth * 0.06),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cuboid::new(0.035, height * 0.26, depth * 0.4),
        Color::srgb(0.07, 0.17, 0.19),
        Transform::from_xyz(-width * 0.5 - 0.02, -height * 0.02, 0.0),
    );
    spawn_detail_part(
        parent,
        meshes,
        materials,
        &node.id,
        Cylinder::new(0.022, height * 0.1),
        Color::srgb(0.4, 0.75, 0.76),
        Transform::from_xyz(-width * 0.5 - 0.045, -height * 0.02, depth * 0.08),
    );

    let foot = standard_material(materials, Color::srgb(0.07, 0.15, 0.17));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(width * 0.78, 0.12, depth * 0.86),
        foot,
        &node.id,
        Transform::from_xyz(0.0, -height * 0.5, 0.0),
        &mut visual.materials,
    );
    for x in [-width * 0.3, width * 0.3] {
        for z in [-depth * 0.3, depth * 0.3] {
            spawn_detail_part(
                parent,
                meshes,
                materials,
                &node.id,
                Cuboid::new(0.16, height * 0.12, 0.16),
                Color::srgb(0.05, 0.13, 0.15),
                Transform::from_xyz(x, -height * 0.46, z),
            );
            spawn_detail_part(
                parent,
                meshes,
                materials,
                &node.id,
                Cylinder::new(0.032, 0.02),
                Color::srgb(0.34, 0.68, 0.7),
                Transform::from_xyz(x * 1.14, -height * 0.46, z * 1.26),
            );
        }
    }
}
