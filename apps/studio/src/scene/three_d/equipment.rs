use super::glb::{commands_add_blades, spawn_rotor_group};
use super::kit::{
    PartKit, axis_rotation, bolt_ring, control_panel, flange, gauge, nameplate, part,
};
use super::*;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;

/// 风冷螺杆冷水机组：底座、机体、两侧冷凝盘管、顶部两台风机、压缩机、储液器和控制面板。
pub(super) fn spawn_chiller(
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
    let base_y = -height * 0.46;
    let body_height = height * 0.56;
    let body_y = base_y + height * 0.04 + body_height * 0.5;
    let body_top = body_y + body_height * 0.5;
    let front = depth * 0.41;

    // 底座：纵梁、横梁和减振垫。
    for z in [-depth * 0.34, depth * 0.34] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.98, height * 0.08, depth * 0.1),
            &kit.dark,
            Transform::from_xyz(0.0, base_y, z),
        );
        for x in [-width * 0.42, 0.0, width * 0.42] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(width * 0.07, 0.03, depth * 0.14),
                &kit.rubber,
                Transform::from_xyz(x, base_y + height * 0.045, z),
            );
        }
    }
    for x in [-width * 0.4, 0.0, width * 0.4] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.06, height * 0.06, depth * 0.68),
            &kit.dark,
            Transform::from_xyz(x, base_y, 0.0),
        );
    }

    // 机体、顶板和角柱。
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(width * 0.9, body_height, front * 2.0),
        body,
        &node.id,
        Transform::from_xyz(0.0, body_y, 0.0),
        &mut visual.materials,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.94, 0.04, front * 2.0 + 0.06),
        &kit.trim,
        Transform::from_xyz(0.0, body_top + 0.02, 0.0),
    );
    for x in [-width * 0.45, width * 0.45] {
        for z in [-front, front] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.05, body_height, 0.05),
                &kit.dark,
                Transform::from_xyz(x, body_y, z),
            );
        }
    }

    // 前后冷凝盘管：凹槽、翅片和上下压条。
    for side in [-1.0_f32, 1.0] {
        let z = side * front;
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.6, body_height * 0.76, 0.03),
            &kit.dark,
            Transform::from_xyz(-width * 0.1, body_y, z + side * 0.012),
        );
        for index in 0..14 {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.012, body_height * 0.7, 0.02),
                &kit.steel,
                Transform::from_xyz(
                    -width * 0.1 + (index as f32 - 6.5) * width * 0.041,
                    body_y,
                    z + side * 0.03,
                ),
            );
        }
        for y in [body_y + body_height * 0.39, body_y - body_height * 0.39] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(width * 0.62, 0.03, 0.04),
                &kit.trim,
                Transform::from_xyz(-width * 0.1, y, z + side * 0.02),
            );
        }
    }

    // 控制面板与铭牌。
    control_panel(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(width * 0.33, body_y + height * 0.04, front + 0.03),
        width * 0.14,
        height * 0.22,
    );
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(width * 0.33, body_y - height * 0.19, front + 0.012),
        width * 0.1,
        height * 0.05,
    );

    // 顶部两台冷凝风机：法兰盘、风筒、叶轮和防护网。
    let deck_y = body_top + 0.04;
    let fan_radius = height * 0.15;
    let fan_z = depth * 0.18;
    for x in [-width * 0.23, width * 0.23] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(fan_radius * 1.3, 0.05),
            &kit.trim,
            Transform::from_xyz(x, deck_y + 0.025, fan_z),
        );
        bolt_ring(
            parent,
            meshes,
            &node.id,
            &kit.accent,
            Vec3::new(x, deck_y + 0.05, fan_z),
            RotorAxis::LocalY,
            fan_radius * 1.18,
            0.018,
            0.04,
            8,
        );
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(fan_radius, 0.1),
            &kit.dark,
            Transform::from_xyz(x, deck_y + 0.1, fan_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(fan_radius * 0.94, fan_radius * 1.08),
            &kit.steel,
            Transform::from_xyz(x, deck_y + 0.15, fan_z),
        );
        let rotor = spawn_rotor_group(parent, x, deck_y + 0.14, fan_z);
        commands_add_blades(
            parent,
            meshes,
            rotor,
            &kit,
            fan_radius * 0.86,
            &node.id,
            RotorAxis::LocalY,
            6,
        );
        visual.rotors.push(rotor);
        for (inner, outer) in [
            (fan_radius * 0.45, fan_radius * 0.5),
            (fan_radius * 0.78, fan_radius * 0.83),
        ] {
            part(
                parent,
                meshes,
                &node.id,
                Torus::new(inner, outer),
                &kit.accent,
                Transform::from_xyz(x, deck_y + 0.2, fan_z),
            );
        }
        for index in 0..4 {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(fan_radius * 2.0, 0.018, 0.018),
                &kit.accent,
                Transform::from_xyz(x, deck_y + 0.21, fan_z)
                    .with_rotation(Quat::from_rotation_y(index as f32 / 4.0 * PI)),
            );
        }
        part(
            parent,
            meshes,
            &node.id,
            Sphere::new(fan_radius * 0.16),
            &kit.steel,
            Transform::from_xyz(x, deck_y + 0.21, fan_z),
        );
    }

    // 两台压缩机：缸体、端盖、散热筋、鞍座和排气管。
    let compressor_radius = height * 0.095;
    let compressor_length = width * 0.28;
    let compressor_y = deck_y + compressor_radius + 0.04;
    let compressor_z = -depth * 0.12;
    for x in [-width * 0.23, width * 0.23] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(compressor_radius, compressor_length),
            &kit.trim,
            Transform::from_xyz(x, compressor_y, compressor_z).with_rotation(along_x),
        );
        for end in [-1.0_f32, 1.0] {
            part(
                parent,
                meshes,
                &node.id,
                Sphere::new(compressor_radius),
                &kit.steel,
                Transform::from_xyz(
                    x + end * compressor_length * 0.5,
                    compressor_y,
                    compressor_z,
                ),
            );
        }
        for offset in [-0.3, 0.0, 0.3] {
            part(
                parent,
                meshes,
                &node.id,
                Torus::new(compressor_radius * 0.98, compressor_radius * 1.12),
                &kit.dark,
                Transform::from_xyz(x + offset * compressor_length, compressor_y, compressor_z)
                    .with_rotation(along_x),
            );
        }
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(compressor_length * 0.5, 0.04, compressor_radius * 1.6),
            &kit.dark,
            Transform::from_xyz(x, deck_y + 0.02, compressor_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.025, height * 0.2),
            &kit.copper,
            Transform::from_xyz(
                x + compressor_length * 0.3,
                compressor_y + compressor_radius + height * 0.08,
                compressor_z,
            ),
        );
    }
    // 储液器与冷媒总管。
    part(
        parent,
        meshes,
        &node.id,
        Capsule3d::new(compressor_radius * 0.7, height * 0.16),
        &kit.accent,
        Transform::from_xyz(
            0.0,
            deck_y + compressor_radius * 0.7 + height * 0.08,
            compressor_z,
        ),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.03, width * 0.46 + compressor_length * 0.6),
        &kit.copper,
        Transform::from_xyz(
            0.0,
            compressor_y + compressor_radius + height * 0.18,
            compressor_z,
        )
        .with_rotation(along_x),
    );

    // 吊耳与两侧水接口。
    for x in [-width * 0.44, width * 0.44] {
        for z in [-front, front] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.05, 0.1, 0.03),
                &kit.steel,
                Transform::from_xyz(x, deck_y + 0.05, z),
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(height * 0.06, width * 0.08),
            &kit.trim,
            Transform::from_xyz(side * width * 0.47, body_y - height * 0.05, 0.0)
                .with_rotation(along_x),
        );
        flange(
            parent,
            meshes,
            &node.id,
            &kit,
            Vec3::new(side * width * 0.51, body_y - height * 0.05, 0.0),
            RotorAxis::LocalX,
            height * 0.1,
            0.04,
            6,
        );
    }
}

/// 逆流式冷却塔：底座、集水盘、塔体、百叶、检修门、风筒、叶轮、护栏和带护笼的爬梯。
pub(super) fn spawn_cooling_tower(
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
    let along_z = axis_rotation(RotorAxis::LocalZ);
    let foot = width.min(depth);
    let shell_height = height * 0.54;
    let bottom_radius = foot * 0.38;
    let top_radius = foot * 0.3;
    let shell_center_y = -height * 0.07;
    let shell_bottom = shell_center_y - shell_height * 0.5;
    let shell_top = shell_center_y + shell_height * 0.5;
    let shell_radius =
        |y: f32| bottom_radius + (top_radius - bottom_radius) * (y - shell_bottom) / shell_height;
    let tilt = (bottom_radius - top_radius).atan2(shell_height);

    // 底座：四根梁、支腿和地脚螺栓。
    let frame_y = -height * 0.44;
    for z in [-depth * 0.42, depth * 0.42] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.92, height * 0.08, depth * 0.1),
            &kit.dark,
            Transform::from_xyz(0.0, frame_y, z),
        );
    }
    for x in [-width * 0.42, width * 0.42] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.1, height * 0.08, depth * 0.84),
            &kit.dark,
            Transform::from_xyz(x, frame_y, 0.0),
        );
    }
    for x in [-width * 0.38, width * 0.38] {
        for z in [-depth * 0.38, depth * 0.38] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(width * 0.07, height * 0.06, depth * 0.07),
                &kit.trim,
                Transform::from_xyz(x, -height * 0.37, z),
            );
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(0.03, 0.03).mesh().resolution(6),
                &kit.steel,
                Transform::from_xyz(x * 1.08, frame_y + height * 0.045, z * 1.08),
            );
        }
    }

    // 集水盘与水面。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(bottom_radius * 1.25, height * 0.06),
        &kit.dark,
        Transform::from_xyz(0.0, shell_bottom - height * 0.03, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(bottom_radius * 1.2, bottom_radius * 1.28),
        &kit.steel,
        Transform::from_xyz(0.0, shell_bottom, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(bottom_radius * 1.2, 0.012),
        &kit.water,
        Transform::from_xyz(0.0, shell_bottom + 0.004, 0.0),
    );

    // 塔体、环箍、百叶和竖缝。
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        ConicalFrustum {
            radius_top: top_radius,
            radius_bottom: bottom_radius,
            height: shell_height,
        },
        body,
        &node.id,
        Transform::from_xyz(0.0, shell_center_y, 0.0),
        &mut visual.materials,
    );
    for fraction in [0.24, 0.5, 0.76, 0.98] {
        let y = shell_bottom + shell_height * fraction;
        let radius = shell_radius(y);
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(radius * 0.985, radius * 1.02),
            &kit.trim,
            Transform::from_xyz(0.0, y, 0.0),
        );
    }
    for fraction in [0.05, 0.09, 0.13, 0.17] {
        let y = shell_bottom + shell_height * fraction;
        let radius = shell_radius(y);
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(radius * 0.99, radius * 1.03),
            &kit.dark,
            Transform::from_xyz(0.0, y, 0.0),
        );
    }
    let seam_radius = shell_radius(shell_center_y) + 0.006;
    for index in 0..8 {
        let angle = index as f32 / 8.0 * TAU;
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.012, shell_height * 0.98, 0.03),
            &kit.trim,
            Transform::from_xyz(
                seam_radius * angle.cos(),
                shell_center_y,
                seam_radius * angle.sin(),
            )
            .with_rotation(Quat::from_rotation_y(-angle) * Quat::from_rotation_z(tilt)),
        );
    }

    // 检修门与铭牌。
    let door_y = -height * 0.02;
    let door_z = shell_radius(door_y);
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(foot * 0.16, height * 0.2, 0.03),
        &kit.trim,
        Transform::from_xyz(0.0, door_y, door_z + 0.012),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(foot * 0.13, height * 0.17, 0.02),
        &kit.dark,
        Transform::from_xyz(0.0, door_y, door_z + 0.028),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.015, height * 0.06),
        &kit.accent,
        Transform::from_xyz(foot * 0.05, door_y, door_z + 0.045),
    );
    for y in [door_y + height * 0.07, door_y - height * 0.07] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.014, 0.05),
            &kit.steel,
            Transform::from_xyz(-foot * 0.075, y, door_z + 0.03).with_rotation(along_z),
        );
    }
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(0.0, height * 0.13, shell_radius(height * 0.13) + 0.012),
        foot * 0.14,
        height * 0.03,
    );

    // 顶部平台、风筒、叶轮和防护网。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(top_radius * 1.14, height * 0.04),
        &kit.trim,
        Transform::from_xyz(0.0, shell_top + height * 0.02, 0.0),
    );
    let stack_bottom = shell_top + height * 0.04;
    let stack_top = stack_bottom + height * 0.1;
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(top_radius * 0.86, height * 0.1),
        &kit.dark,
        Transform::from_xyz(0.0, stack_bottom + height * 0.05, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(top_radius * 0.78, top_radius * 0.9),
        &kit.steel,
        Transform::from_xyz(0.0, stack_top, 0.0),
    );
    let rotor = spawn_rotor_group(parent, 0.0, stack_top + 0.03, 0.0);
    commands_add_blades(
        parent,
        meshes,
        rotor,
        &kit,
        top_radius * 0.7,
        &node.id,
        RotorAxis::LocalY,
        6,
    );
    visual.rotors.push(rotor);
    for (inner, outer) in [
        (top_radius * 0.36, top_radius * 0.4),
        (top_radius * 0.62, top_radius * 0.66),
    ] {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(inner, outer),
            &kit.accent,
            Transform::from_xyz(0.0, stack_top + 0.08, 0.0),
        );
    }
    for index in 0..4 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(top_radius * 1.7, 0.016, 0.016),
            &kit.accent,
            Transform::from_xyz(0.0, stack_top + 0.09, 0.0)
                .with_rotation(Quat::from_rotation_y(index as f32 / 4.0 * PI)),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Sphere::new(top_radius * 0.14),
        &kit.steel,
        Transform::from_xyz(0.0, stack_top + 0.09, 0.0),
    );

    // 护栏：上下两道横杆和八根立柱。
    let rail_radius = top_radius * 1.1;
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(rail_radius - 0.02, rail_radius + 0.02),
        &kit.steel,
        Transform::from_xyz(0.0, height * 0.49, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(rail_radius - 0.012, rail_radius + 0.012),
        &kit.accent,
        Transform::from_xyz(0.0, height * 0.37, 0.0),
    );
    for index in 0..8 {
        let angle = (index as f32 + 0.5) / 8.0 * TAU;
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.015, height * 0.25),
            &kit.steel,
            Transform::from_xyz(
                rail_radius * angle.cos(),
                height * 0.365,
                rail_radius * angle.sin(),
            ),
        );
    }

    // 爬梯与护笼。
    let ladder_x = -width * 0.4;
    let ladder_top = height * 0.3;
    let ladder_height = ladder_top - shell_bottom;
    let ladder_center = (ladder_top + shell_bottom) * 0.5;
    let rail_gap = depth * 0.07;
    for z in [-rail_gap, rail_gap] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.03, ladder_height, depth * 0.03),
            &kit.accent,
            Transform::from_xyz(ladder_x, ladder_center, z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.1, 0.02, 0.02),
            &kit.accent,
            Transform::from_xyz(ladder_x + width * 0.05, stack_bottom, z),
        );
    }
    let rung_count = 9;
    for index in 0..rung_count {
        let y = shell_bottom
            + height * 0.05
            + index as f32 * (ladder_height - height * 0.08) / (rung_count - 1) as f32;
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.025, height * 0.012, rail_gap * 2.0),
            &kit.accent,
            Transform::from_xyz(ladder_x, y, 0.0),
        );
    }
    let hoop_radius = depth * 0.09;
    for fraction in [0.35, 0.6, 0.85] {
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(hoop_radius - 0.01, hoop_radius + 0.01),
            &kit.accent,
            Transform::from_xyz(
                ladder_x - hoop_radius,
                shell_bottom + ladder_height * fraction,
                0.0,
            ),
        );
    }
    for z in [-rail_gap, 0.0, rail_gap] {
        let strap_x = ladder_x - hoop_radius - (hoop_radius * hoop_radius - z * z).max(0.0).sqrt();
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.015, ladder_height * 0.5, 0.015),
            &kit.accent,
            Transform::from_xyz(strap_x, shell_bottom + ladder_height * 0.6, z),
        );
    }

    // 出水口。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.03, width * 0.16),
        &kit.trim,
        Transform::from_xyz(width * 0.46, shell_bottom - height * 0.03, 0.0).with_rotation(along_x),
    );
    flange(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(width * 0.54, shell_bottom - height * 0.03, 0.0),
        RotorAxis::LocalX,
        height * 0.055,
        0.03,
        6,
    );
}

/// 板式换热器：底座、固定压紧板、活动压紧板、板片束、上下导杆、拉紧螺栓、接口和压力表。
pub(super) fn spawn_heat_exchanger(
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
    let along_z = axis_rotation(RotorAxis::LocalZ);
    let base_y = -height * 0.465;
    let frame_height = height * 0.74;
    let frame_y = base_y + height * 0.035 + frame_height * 0.5;
    let frame_top = frame_y + frame_height * 0.5;
    let head_x = width * 0.36;
    let follower_x = -width * 0.3;

    // 底座与地脚螺栓。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.92, height * 0.07, depth * 0.86),
        &kit.dark,
        Transform::from_xyz(0.0, base_y, 0.0),
    );
    for x in [-width * 0.4, width * 0.4] {
        for z in [-depth * 0.36, depth * 0.36] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(0.03, 0.03).mesh().resolution(6),
                &kit.steel,
                Transform::from_xyz(x, base_y + height * 0.045, z),
            );
        }
    }

    // 固定压紧板、活动压紧板和后立柱。
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(width * 0.07, frame_height, depth * 0.8),
        body.clone(),
        &node.id,
        Transform::from_xyz(head_x, frame_y, 0.0),
        &mut visual.materials,
    );
    spawn_part(
        parent,
        meshes,
        Cuboid::new(width * 0.05, frame_height, depth * 0.8),
        body,
        &node.id,
        Transform::from_xyz(follower_x, frame_y, 0.0),
        &mut visual.materials,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.04, frame_height, depth * 0.3),
        &kit.dark,
        Transform::from_xyz(-width * 0.42, frame_y, 0.0),
    );

    // 板片束：不锈钢片与密封垫交替排列。
    let plate_count = 13;
    let plate_start = follower_x + width * 0.04;
    let plate_end = head_x - width * 0.05;
    for index in 0..plate_count {
        let x = plate_start + index as f32 * (plate_end - plate_start) / (plate_count - 1) as f32;
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.022, height * 0.6, depth * 0.66),
            if index % 2 == 0 {
                &kit.steel
            } else {
                &kit.trim
            },
            Transform::from_xyz(x, frame_y, 0.0),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.64, 0.02, depth * 0.74),
        &kit.dark,
        Transform::from_xyz((head_x + follower_x) * 0.5, base_y + height * 0.05, 0.0),
    );

    // 上下导杆与拉紧螺栓。
    for y in [frame_top - height * 0.05, base_y + height * 0.1] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(height * 0.02, width * 0.86),
            &kit.steel,
            Transform::from_xyz(0.0, y, 0.0).with_rotation(along_x),
        );
    }
    for y in [frame_y + height * 0.24, frame_y - height * 0.24] {
        for z in [-depth * 0.37, depth * 0.37] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(height * 0.014, width * 0.74),
                &kit.accent,
                Transform::from_xyz(width * 0.02, y, z).with_rotation(along_x),
            );
            for x in [follower_x - width * 0.05, head_x + width * 0.06] {
                part(
                    parent,
                    meshes,
                    &node.id,
                    Cylinder::new(height * 0.03, 0.04).mesh().resolution(6),
                    &kit.steel,
                    Transform::from_xyz(x, y, z).with_rotation(along_x),
                );
            }
        }
    }

    // 固定板上的四个水接口。
    for y in [frame_y + height * 0.2, frame_y - height * 0.2] {
        for z in [-depth * 0.2, depth * 0.2] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(height * 0.06, height * 0.1),
                &kit.trim,
                Transform::from_xyz(head_x + width * 0.035 + height * 0.05, y, z)
                    .with_rotation(along_x),
            );
            flange(
                parent,
                meshes,
                &node.id,
                &kit,
                Vec3::new(head_x + width * 0.035 + height * 0.1, y, z),
                RotorAxis::LocalX,
                height * 0.09,
                0.03,
                6,
            );
        }
    }

    // 压力表、吊环、铭牌和排污阀。
    for y in [frame_y + height * 0.2, frame_y - height * 0.2] {
        gauge(
            parent,
            meshes,
            &node.id,
            &kit,
            Vec3::new(head_x, y, depth * 0.4 + 0.05),
            0.06,
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(0.04, 0.06),
        &kit.steel,
        Transform::from_xyz(head_x, frame_top + 0.05, 0.0).with_rotation(along_z),
    );
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(follower_x, frame_y, depth * 0.4 + 0.012),
        width * 0.045,
        height * 0.1,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.02, height * 0.1),
        &kit.copper,
        Transform::from_xyz(head_x, base_y + height * 0.02, depth * 0.3),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(0.045, 0.02),
        &kit.led_red,
        Transform::from_xyz(head_x, base_y - height * 0.02, depth * 0.3),
    );
}

/// 控制柜：底座、柜体、双开门、触摸屏、指示灯、急停、散热百叶、警示牌、桥架和顶部信号灯。
pub(super) fn spawn_control_cabinet(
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
    let along_z = axis_rotation(RotorAxis::LocalZ);
    let front = depth * 0.39;
    let side = width * 0.43;
    let body_height = height * 0.84;
    let door_z = front + 0.0125;

    // 底座、柜体、顶盖和角柱。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.9, height * 0.08, depth * 0.84),
        &kit.dark,
        Transform::from_xyz(0.0, -height * 0.46, 0.0),
    );
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(side * 2.0, body_height, front * 2.0),
        body,
        &node.id,
        Transform::default(),
        &mut visual.materials,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.92, height * 0.04, depth * 0.84),
        &kit.trim,
        Transform::from_xyz(0.0, height * 0.44, 0.0),
    );
    for x in [-side, side] {
        for z in [-front, front] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.03, body_height, 0.03),
                &kit.dark,
                Transform::from_xyz(x, 0.0, z),
            );
        }
    }

    // 双开门：门板、拉手、铰链和上下散热百叶。
    let door_width = width * 0.4;
    let door_height = height * 0.78;
    for sign in [-1.0_f32, 1.0] {
        let x = sign * width * 0.205;
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(door_width, door_height, 0.025),
            &kit.trim,
            Transform::from_xyz(x, 0.0, door_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.03, height * 0.12, 0.03),
            &kit.steel,
            Transform::from_xyz(sign * width * 0.05, -height * 0.02, door_z + 0.025),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.018, 0.02),
            &kit.accent,
            Transform::from_xyz(sign * width * 0.05, -height * 0.1, door_z + 0.02)
                .with_rotation(along_z),
        );
        for y in [height * 0.3, 0.0, -height * 0.3] {
            part(
                parent,
                meshes,
                &node.id,
                Cylinder::new(0.015, height * 0.06),
                &kit.steel,
                Transform::from_xyz(sign * (width * 0.205 + door_width * 0.5), y, door_z + 0.01),
            );
        }
        for base_y in [height * 0.36, -height * 0.3] {
            for index in 0..4 {
                part(
                    parent,
                    meshes,
                    &node.id,
                    Cuboid::new(door_width * 0.7, height * 0.012, 0.03),
                    &kit.accent,
                    Transform::from_xyz(x, base_y - index as f32 * height * 0.022, door_z + 0.02)
                        .with_rotation(Quat::from_rotation_x(0.5)),
                );
            }
        }
    }

    // 触摸屏：边框、屏幕和按键。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.3, height * 0.17, 0.03),
        &kit.dark,
        Transform::from_xyz(0.0, height * 0.23, door_z + 0.02),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.24, height * 0.11, 0.012),
        &kit.screen,
        Transform::from_xyz(0.0, height * 0.245, door_z + 0.04),
    );
    for index in 0..4 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.035, height * 0.016, 0.012),
            &kit.steel,
            Transform::from_xyz(
                (index as f32 - 1.5) * width * 0.055,
                height * 0.165,
                door_z + 0.04,
            ),
        );
    }

    // 指示灯、急停和旋钮。
    for (index, led) in [&kit.led_green, &kit.led_amber, &kit.led_blue]
        .into_iter()
        .enumerate()
    {
        let x = (index as f32 - 1.0) * width * 0.1;
        part(
            parent,
            meshes,
            &node.id,
            Torus::new(height * 0.018, height * 0.026),
            &kit.steel,
            Transform::from_xyz(x, height * 0.09, door_z + 0.018).with_rotation(along_z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(height * 0.016, 0.025),
            led,
            Transform::from_xyz(x, height * 0.09, door_z + 0.02).with_rotation(along_z),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.03, 0.015),
        &kit.warning,
        Transform::from_xyz(width * 0.28, height * 0.09, door_z + 0.02).with_rotation(along_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.022, 0.04),
        &kit.led_red,
        Transform::from_xyz(width * 0.28, height * 0.09, door_z + 0.04).with_rotation(along_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.02, 0.03),
        &kit.steel,
        Transform::from_xyz(-width * 0.28, height * 0.09, door_z + 0.025).with_rotation(along_z),
    );

    // 警示牌与铭牌。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.1, height * 0.07, 0.01),
        &kit.warning,
        Transform::from_xyz(width * 0.28, -height * 0.14, door_z + 0.018),
    );
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(-width * 0.28, -height * 0.14, door_z + 0.018),
        width * 0.12,
        height * 0.05,
    );

    // 顶部：信号灯、桥架和线缆。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.028, height * 0.02),
        &kit.steel,
        Transform::from_xyz(width * 0.3, height * 0.47, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.022, height * 0.05),
        &kit.led_amber,
        Transform::from_xyz(width * 0.3, height * 0.505, 0.0),
    );
    for x in [-width * 0.22, -width * 0.02] {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(0.025, 0.05, depth * 0.76),
            &kit.dark,
            Transform::from_xyz(x, height * 0.485, 0.0),
        );
    }
    for index in 0..4 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.2, 0.02, 0.03),
            &kit.dark,
            Transform::from_xyz(
                -width * 0.12,
                height * 0.47,
                (index as f32 - 1.5) * depth * 0.2,
            ),
        );
    }
    for index in 0..3 {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.018, depth * 0.8),
            &kit.rubber,
            Transform::from_xyz(
                -width * 0.17 + index as f32 * width * 0.05,
                height * 0.49,
                0.0,
            )
            .with_rotation(along_z),
        );
    }

    // 背面：线缆管和散热风扇。
    for x in [-width * 0.45, -width * 0.38] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(width * 0.02, height * 0.78),
            &kit.steel,
            Transform::from_xyz(x, -height * 0.02, -depth * 0.18),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(height * 0.08, 0.02),
        &kit.dark,
        Transform::from_xyz(width * 0.12, height * 0.2, -front - 0.01).with_rotation(along_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(height * 0.075, height * 0.095),
        &kit.steel,
        Transform::from_xyz(width * 0.12, height * 0.2, -front - 0.02).with_rotation(along_z),
    );
    for index in 0..2 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(height * 0.18, 0.012, 0.012),
            &kit.accent,
            Transform::from_xyz(width * 0.12, height * 0.2, -front - 0.026)
                .with_rotation(Quat::from_rotation_z(index as f32 * PI * 0.5)),
        );
    }
}
