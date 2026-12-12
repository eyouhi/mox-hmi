use super::kit::{PartKit, axis_rotation, nameplate, part};
use super::*;

/// 吸顶烟感：安装板、线管、探头外壳、迷宫腔、防护网和报警灯。
pub(super) fn spawn_smoke_detector(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: f32,
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let kit = PartKit::new(materials);
    let radius = size * 0.5;

    // 吊顶安装板与上引线管。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(radius * 1.15, size * 0.05),
        &kit.steel,
        Transform::from_xyz(0.0, size * 0.16, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(size * 0.07, size * 0.6),
        &kit.trim,
        Transform::from_xyz(0.0, size * 0.48, 0.0),
    );

    // 探头外壳随状态变色。
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cylinder::new(radius, size * 0.2),
        body,
        &node.id,
        Transform::from_xyz(0.0, size * 0.04, 0.0),
        &mut visual.materials,
    );

    // 迷宫腔、防护网和报警灯。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(radius * 0.78, size * 0.14),
        &kit.dark,
        Transform::from_xyz(0.0, -size * 0.11, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(radius * 0.5, radius * 0.62),
        &kit.accent,
        Transform::from_xyz(0.0, -size * 0.18, 0.0),
    );
    for index in 0..4 {
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(radius * 1.3, size * 0.02, size * 0.03),
            &kit.steel,
            Transform::from_xyz(0.0, -size * 0.185, 0.0).with_rotation(Quat::from_rotation_y(
                index as f32 * std::f32::consts::FRAC_PI_4,
            )),
        );
    }
    part(
        parent,
        meshes,
        &node.id,
        Sphere::new(size * 0.05),
        &kit.led_red,
        Transform::from_xyz(radius * 0.62, -size * 0.02, radius * 0.3),
    );
}

/// 壁挂手动报警按钮：背板、壳体、面板、按压片、标识条、报警灯和上引线管。
pub(super) fn spawn_manual_call_point(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    node: &DeviceNode,
    size: f32,
    color: &HexColor,
    visual: &mut DeviceVisual,
) {
    let kit = PartKit::new(materials);
    let along_z = axis_rotation(RotorAxis::LocalZ);

    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(size * 1.06, size * 1.06, size * 0.08),
        &kit.dark,
        Transform::from_xyz(0.0, 0.0, -size * 0.16),
    );
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(size * 0.94, size * 0.94, size * 0.26),
        body,
        &node.id,
        Transform::default(),
        &mut visual.materials,
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(size * 0.78, size * 0.78, size * 0.03),
        &kit.trim,
        Transform::from_xyz(0.0, 0.0, size * 0.14),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(size * 0.26, size * 0.03),
        &kit.steel,
        Transform::from_xyz(0.0, -size * 0.06, size * 0.165).with_rotation(along_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(size * 0.17, size * 0.05),
        &kit.warning,
        Transform::from_xyz(0.0, -size * 0.06, size * 0.18).with_rotation(along_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(size * 0.4, size * 0.07, size * 0.012),
        &kit.steel,
        Transform::from_xyz(-size * 0.08, size * 0.27, size * 0.16),
    );
    part(
        parent,
        meshes,
        &node.id,
        Sphere::new(size * 0.045),
        &kit.led_red,
        Transform::from_xyz(size * 0.27, size * 0.27, size * 0.165),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(size * 0.05, size * 0.7),
        &kit.trim,
        Transform::from_xyz(0.0, size * 0.85, -size * 0.08),
    );
}

/// 消火栓箱：底座、箱体、门框、玻璃视窗、水带盘、把手、铰链、铭牌和顶部警铃。
pub(super) fn spawn_fire_hydrant(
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
    let front = depth * 0.4;
    let reel_y = height * 0.15;
    let reel_radius = (width * 0.27).min(height * 0.16);
    let hose = standard_material(materials, Color::srgb(0.78, 0.16, 0.13));

    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.98, height * 0.04, depth * 0.9),
        &kit.dark,
        Transform::from_xyz(0.0, -height * 0.48, 0.0),
    );
    let body = standard_material(materials, hex_color(color));
    spawn_part(
        parent,
        meshes,
        Cuboid::new(width * 0.94, height * 0.9, front * 2.0),
        body,
        &node.id,
        Transform::from_xyz(0.0, -height * 0.01, 0.0),
        &mut visual.materials,
    );

    // 门框、玻璃视窗与水带盘。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.8, height * 0.46, 0.02),
        &kit.dark,
        Transform::from_xyz(0.0, reel_y, front + 0.01),
    );
    part(
        parent,
        meshes,
        &node.id,
        Torus::new(reel_radius * 0.5, reel_radius),
        &hose,
        Transform::from_xyz(0.0, reel_y, front + 0.03).with_rotation(along_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(reel_radius * 0.22, 0.03),
        &kit.steel,
        Transform::from_xyz(0.0, reel_y, front + 0.04).with_rotation(along_z),
    );
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.7, height * 0.38, 0.012),
        &kit.glass,
        Transform::from_xyz(0.0, reel_y, front + 0.055),
    );

    // 把手、铰链与铭牌。
    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.05, height * 0.13, 0.03),
        &kit.steel,
        Transform::from_xyz(width * 0.36, -height * 0.2, front + 0.015),
    );
    for y in [-height * 0.34, 0.0, height * 0.34] {
        part(
            parent,
            meshes,
            &node.id,
            Cylinder::new(0.014, height * 0.08),
            &kit.steel,
            Transform::from_xyz(-width * 0.47, y, front),
        );
    }
    nameplate(
        parent,
        meshes,
        &node.id,
        &kit,
        Vec3::new(-width * 0.06, -height * 0.3, front + 0.012),
        width * 0.46,
        height * 0.1,
    );

    // 顶部警铃。
    part(
        parent,
        meshes,
        &node.id,
        Cylinder::new(width * 0.09, height * 0.035),
        &kit.steel,
        Transform::from_xyz(width * 0.28, height * 0.46, 0.0),
    );
    part(
        parent,
        meshes,
        &node.id,
        Sphere::new(width * 0.07),
        &kit.led_red,
        Transform::from_xyz(width * 0.28, height * 0.5, 0.0),
    );
}

/// 检票闸机：两侧机箱、顶盖、读卡屏、方向灯、状态灯带、扇门和地面导向条。
pub(super) fn spawn_turnstile(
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
    let body = standard_material(materials, hex_color(color));
    let side = depth * 0.36;
    let cabinet_depth = depth * 0.24;
    let flap_depth = (side - cabinet_depth * 0.5) * 0.86;

    for sign in [-1.0_f32, 1.0] {
        let z = sign * side;
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width, height * 0.04, cabinet_depth * 1.1),
            &kit.dark,
            Transform::from_xyz(0.0, -height * 0.48, z),
        );
        spawn_part(
            parent,
            meshes,
            Cuboid::new(width * 0.96, height * 0.9, cabinet_depth),
            body.clone(),
            &node.id,
            Transform::from_xyz(0.0, -height * 0.01, z),
            &mut visual.materials,
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.98, height * 0.035, cabinet_depth * 1.06),
            &kit.steel,
            Transform::from_xyz(0.0, height * 0.455, z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.24, 0.02, cabinet_depth * 0.7),
            &kit.screen,
            Transform::from_xyz(-width * 0.3, height * 0.48, z),
        );
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.5, 0.015, 0.03),
            &kit.led_blue,
            Transform::from_xyz(width * 0.12, height * 0.48, z),
        );
        for end in [-1.0_f32, 1.0] {
            part(
                parent,
                meshes,
                &node.id,
                Cuboid::new(0.02, height * 0.16, cabinet_depth * 0.5),
                &kit.led_green,
                Transform::from_xyz(end * width * 0.485, height * 0.14, z),
            );
        }
        // 扇门：自机箱向通道中心伸出，中间留出通行缝。
        part(
            parent,
            meshes,
            &node.id,
            Cuboid::new(width * 0.06, height * 0.42, flap_depth),
            &kit.glass,
            Transform::from_xyz(
                0.0,
                -height * 0.06,
                sign * (side - cabinet_depth * 0.5 - flap_depth * 0.5),
            ),
        );
    }

    part(
        parent,
        meshes,
        &node.id,
        Cuboid::new(width * 0.9, 0.01, 0.06),
        &kit.warning,
        Transform::from_xyz(0.0, -height * 0.49, 0.0),
    );
}
