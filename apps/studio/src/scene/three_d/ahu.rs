use super::glb::{commands_add_blades, spawn_rotor_group};
use super::kit::{PartKit, axis_rotation, bolt_ring, control_panel, gauge, nameplate, part};
use super::*;

const PI: f32 = std::f32::consts::PI;

/// 组合式空调箱：底座、分段面板、滤网段、表冷段、风机段、检修门、控制面板和出风接口。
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
    let kit = PartKit::new(materials);
    let top = height * 0.5;
    let bottom = -height * 0.5;
    let front = depth * 0.5;
    let back = -depth * 0.5;
    let along_x = axis_rotation(RotorAxis::LocalX);
    let along_z = axis_rotation(RotorAxis::LocalZ);

    // 箱体、压顶和底座。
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
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 1.03, 0.1, depth * 1.03),
        &kit.trim,
        Transform::from_xyz(0.0, top + 0.03, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 1.02, 0.14, depth * 1.02),
        &kit.dark,
        Transform::from_xyz(0.0, bottom + 0.05, 0.0),
    );
    for x in [-width * 0.48, width * 0.48] {
        for z in [-depth * 0.48, depth * 0.48] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.1, 0.2, 0.1),
                &kit.steel,
                Transform::from_xyz(x, bottom + 0.08, z),
            );
        }
    }

    // 正面分缝：四条竖缝和两条横缝。
    for x in [-width * 0.34, -width * 0.1, width * 0.1, width * 0.34] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.03, height * 0.94, 0.03),
            &kit.trim,
            Transform::from_xyz(x, 0.0, front + 0.012),
        );
    }
    for y in [height * 0.36, -height * 0.12] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.98, 0.03, 0.03),
            &kit.trim,
            Transform::from_xyz(0.0, y, front + 0.012),
        );
    }

    // 滤网段：凹槽、褶皱滤料和边框。
    let filter_x = -width * 0.42;
    let fan_y = height * 0.12;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.13, height * 0.4, 0.04),
        &kit.dark,
        Transform::from_xyz(filter_x, fan_y, front + 0.02),
    );
    for index in 0..7 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.02, height * 0.34, 0.02),
            &kit.accent,
            Transform::from_xyz(
                filter_x + (index as f32 - 3.0) * width * 0.017,
                fan_y,
                front + 0.045,
            ),
        );
    }
    for y in [fan_y + height * 0.2, fan_y - height * 0.2] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.15, 0.03, 0.05),
            &kit.trim,
            Transform::from_xyz(filter_x, y, front + 0.025),
        );
    }

    // 表冷段：视窗、翅片、铜管和玻璃。
    let window_width = width * 0.14;
    let window_height = height * 0.34;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(window_width, window_height, 0.03),
        &kit.dark,
        Transform::from_xyz(0.0, fan_y, front + 0.015),
    );
    for index in 0..10 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.012, window_height * 0.84, 0.02),
            &kit.steel,
            Transform::from_xyz(
                (index as f32 - 4.5) * window_width * 0.095,
                fan_y + window_height * 0.05,
                front + 0.03,
            ),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.03, window_width * 0.9),
        &kit.copper,
        Transform::from_xyz(0.0, fan_y - window_height * 0.4, front + 0.032).with_rotation(along_x),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(window_width, window_height, 0.008),
        &kit.glass,
        Transform::from_xyz(0.0, fan_y, front + 0.045),
    );
    for y in [fan_y + window_height * 0.5, fan_y - window_height * 0.5] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(window_width + 0.04, 0.03, 0.05),
            &kit.trim,
            Transform::from_xyz(0.0, y, front + 0.025),
        );
    }

    // 风机段：两台送风机，带法兰盘、喇叭口、叶轮和防护网。
    let fan_x = width * 0.22;
    let fan_radius = height * 0.16;
    for x in [-fan_x, fan_x] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(fan_radius * 1.3, 0.05),
            &kit.trim,
            Transform::from_xyz(x, fan_y, front + 0.025).with_rotation(along_z),
        );
        bolt_ring(
            parent,
            meshes,
            &node.id,
            &kit.accent,
            Vec3::new(x, fan_y, front + 0.05),
            RotorAxis::LocalZ,
            fan_radius * 1.18,
            0.02,
            0.04,
            8,
        );
        part(
            parent,
            meshes,
            &node.id,
            ConicalFrustum {
                radius_top: fan_radius * 1.02,
                radius_bottom: fan_radius * 0.9,
                height: 0.1,
            },
            &kit.dark,
            Transform::from_xyz(x, fan_y, front + 0.09).with_rotation(along_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(fan_radius * 0.96, fan_radius * 1.08),
            &kit.steel,
            Transform::from_xyz(x, fan_y, front + 0.14).with_rotation(along_z),
        );
        let rotor = spawn_rotor_group(parent, x, fan_y, front + 0.17);
        commands_add_blades(
            parent,
            meshes,
            rotor,
            &kit,
            fan_radius * 0.84,
            &node.id,
            RotorAxis::LocalZ,
            6,
        );
        visual.rotors.push(rotor);
        for (inner, outer) in [
            (fan_radius * 0.48, fan_radius * 0.53),
            (fan_radius * 0.78, fan_radius * 0.83),
        ] {
            part(
                parent,
                meshes,
                &node.id,
                Torus::new(inner, outer),
                &kit.accent,
                Transform::from_xyz(x, fan_y, front + 0.24).with_rotation(along_z),
            );
        }
        for index in 0..4 {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(fan_radius * 2.1, 0.02, 0.02),
                &kit.accent,
                Transform::from_xyz(x, fan_y, front + 0.255)
                    .with_rotation(Quat::from_rotation_z(index as f32 / 4.0 * PI)),
            );
        }
        part(
            parent,
            meshes,
            &node.id,
            Sphere::new(fan_radius * 0.17),
            &kit.steel,
            Transform::from_xyz(x, fan_y, front + 0.26),
        );
    }

    // 控制面板、压差表和铭牌。
    control_panel(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(width * 0.42, height * 0.2, front + 0.03),
        width * 0.12,
        height * 0.16,
    );
    for x in [-width * 0.045, width * 0.045] {
        gauge(
            parent,
            meshes,
            &node.id,
            &kit,
            Vec3::new(x, fan_y + window_height * 0.5 + 0.13, front + 0.03),
            0.06,
        );
    }
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(width * 0.42, -height * 0.02, front + 0.012),
        width * 0.1,
        height * 0.05,
    );

    // 检修门：门板、观察窗、拉手和铰链。
    let door_y = -height * 0.28;
    let door_width = width * 0.26;
    let door_height = height * 0.24;
    for x in [-fan_x, fan_x] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(door_width, door_height, 0.04),
            &kit.trim,
            Transform::from_xyz(x, door_y, front + 0.02),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(door_width * 0.9, door_height * 0.86, 0.02),
            &kit.dark,
            Transform::from_xyz(x, door_y, front + 0.045),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(height * 0.04, 0.02),
            &kit.glass,
            Transform::from_xyz(x, door_y, front + 0.06).with_rotation(along_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(height * 0.04, height * 0.05),
            &kit.steel,
            Transform::from_xyz(x, door_y, front + 0.062).with_rotation(along_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.02, door_height * 0.4),
            &kit.accent,
            Transform::from_xyz(x - x.signum() * door_width * 0.36, door_y, front + 0.07),
        );
        for y in [door_y + door_height * 0.32, door_y - door_height * 0.32] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(0.018, 0.05),
                &kit.steel,
                Transform::from_xyz(x + x.signum() * door_width * 0.48, y, front + 0.05)
                    .with_rotation(along_z),
            );
        }
    }

    // 左侧新风口：百叶、防雨罩和边框。
    let louver_x = -width * 0.5;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(0.04, height * 0.46, depth * 0.6),
        &kit.dark,
        Transform::from_xyz(louver_x - 0.02, -height * 0.04, 0.0),
    );
    for index in 0..9 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.08, height * 0.014, depth * 0.54),
            &kit.accent,
            Transform::from_xyz(
                louver_x - 0.045,
                -height * 0.24 + index as f32 * height * 0.05,
                0.0,
            )
            .with_rotation(Quat::from_rotation_z(0.5)),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(0.32, 0.03, depth * 0.66),
        &kit.trim,
        Transform::from_xyz(louver_x - 0.16, height * 0.25, 0.0)
            .with_rotation(Quat::from_rotation_z(0.35)),
    );
    for z in [-depth * 0.3, depth * 0.3] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.05, height * 0.5, 0.04),
            &kit.trim,
            Transform::from_xyz(louver_x - 0.03, -height * 0.04, z),
        );
    }

    // 右侧出风接口：法兰、螺栓和风口。
    let outlet_x = width * 0.5;
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(0.06, height * 0.5, depth * 0.62),
        &kit.steel,
        Transform::from_xyz(outlet_x + 0.03, -height * 0.02, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(0.02, height * 0.42, depth * 0.54),
        &kit.dark,
        Transform::from_xyz(outlet_x + 0.065, -height * 0.02, 0.0),
    );
    for y in [-height * 0.25, -height * 0.02, height * 0.21] {
        for z in [-depth * 0.31, depth * 0.31] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(0.02, 0.05).mesh().resolution(6),
                &kit.accent,
                Transform::from_xyz(outlet_x + 0.07, y, z).with_rotation(along_x),
            );
        }
    }

    // 背面：分缝和两扇检修门。
    for x in [-width * 0.34, 0.0, width * 0.34] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.03, height * 0.94, 0.03),
            &kit.trim,
            Transform::from_xyz(x, 0.0, back - 0.012),
        );
    }
    for x in [-width * 0.2, width * 0.2] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.26, height * 0.6, 0.04),
            &kit.trim,
            Transform::from_xyz(x, 0.0, back - 0.03),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.23, height * 0.55, 0.02),
            &kit.dark,
            Transform::from_xyz(x, 0.0, back - 0.05),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.02, height * 0.1),
            &kit.accent,
            Transform::from_xyz(x - x.signum() * width * 0.1, 0.0, back - 0.07),
        );
        for y in [height * 0.22, -height * 0.22] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(0.018, 0.05),
                &kit.steel,
                Transform::from_xyz(x + x.signum() * width * 0.12, y, back - 0.06)
                    .with_rotation(along_z),
            );
        }
    }

    // 顶部：检修盖、吊耳和出风短管。
    for x in [-width * 0.28, width * 0.28] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.16, 0.08, depth * 0.2),
            &kit.trim,
            Transform::from_xyz(x, top + 0.11, -depth * 0.12),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.12, 0.025, depth * 0.15),
            &kit.dark,
            Transform::from_xyz(x, top + 0.16, -depth * 0.12),
        );
    }
    for x in [-width * 0.46, width * 0.46] {
        for z in [-depth * 0.42, depth * 0.42] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.06, 0.1, 0.03),
                &kit.steel,
                Transform::from_xyz(x, top + 0.1, z),
            );
        }
    }
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.2, 0.14, depth * 0.5),
        &kit.steel,
        Transform::from_xyz(width * 0.38, top + 0.14, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.17, 0.02, depth * 0.44),
        &kit.dark,
        Transform::from_xyz(width * 0.38, top + 0.215, 0.0),
    );
}
